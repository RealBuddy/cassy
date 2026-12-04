//! Project crown (cas-4139): one supervisor leads a project at a time.
//!
//! The crown is a Cloud task claim on a project-scoped opaque key, renewed by
//! its holder's heartbeat. Cloud grants it to one claimant at a time and
//! frees it when the holder stops renewing for [`CROWN_SECS`], so the next
//! supervisor online takes it and a returning holder finds it taken.

use std::path::Path;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::CloudConfig;
use super::coordinator::{CloudCoordinator, lock_info_to_lease};
use crate::error::CasError;
use crate::types::{AgentRole, ClaimResult, TaskLease};

pub const CROWN_SECS: u32 = 900;
const CROWN_KEY: &str = "crown";
const CACHE_FILE: &str = "crown.json";
const CLOUD_TIMEOUT: Duration = Duration::from_secs(5);
const SILENT_AFTER_SECS: i64 = 240;

/// The supervisor holding the crown, as Cloud's lock records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holder {
    pub agent_id: String,
    pub name: String,
    pub machine: String,
    pub renewed_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub epoch: u64,
    pub renewal_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Held(Holder),
    Other(Holder),
}

impl Standing {
    pub fn holder(&self) -> &Holder {
        match self {
            Self::Held(holder) | Self::Other(holder) => holder,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Me {
    pub id: String,
    pub name: String,
    pub machine: String,
    pub project: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Supervisor {
    pub agent_id: String,
    pub name: String,
    pub machine: String,
}

#[derive(Serialize, Deserialize)]
struct Reason {
    v: u8,
    kind: String,
    name: String,
    machine: String,
    project: String,
}

impl Reason {
    fn json(name: &str, machine: &str, project: &str) -> String {
        let reason = Self {
            v: 1,
            kind: CROWN_KEY.to_string(),
            name: name.to_string(),
            machine: machine.to_string(),
            project: project.to_string(),
        };
        serde_json::to_string(&reason).unwrap_or_default()
    }
}

/// The Cloud calls the crown makes; the fake in the tests keeps its own clock.
pub trait CrownCloud {
    fn claim(&self, agent: &str, reason: &str) -> Result<ClaimResult, CasError>;
    fn renew(&self, agent: &str) -> Result<TaskLease, CasError>;
    fn lock(&self, reader: &str) -> Result<Option<TaskLease>, CasError>;
    fn release_expecting(&self, agent: &str, epoch: u64, renewal_count: u32) -> Result<bool, CasError>;
    fn live_supervisors(&self) -> Result<Vec<Supervisor>, CasError>;
}

fn holder_of(lease: &TaskLease) -> Holder {
    let reason: Option<Reason> =
        lease.claim_reason.as_deref().and_then(|reason| serde_json::from_str(reason).ok());
    Holder {
        agent_id: lease.agent_id.clone(),
        name: reason.as_ref().map_or_else(|| lease.agent_id.clone(), |reason| reason.name.clone()),
        machine: reason.map_or_else(|| "unknown".to_string(), |reason| reason.machine),
        renewed_at: lease.renewed_at,
        expires_at: lease.expires_at,
        epoch: lease.epoch,
        renewal_count: lease.renewal_count,
    }
}

fn held(cloud: &dyn CrownCloud, agent: &str) -> Result<Standing, CasError> {
    cloud.renew(agent).map(|lease| Standing::Held(holder_of(&lease)))
}

/// Claim the crown if it is free, renew it if it is mine, else name its holder.
/// A holder of my own name on my own machine under an older agent id is my
/// previous session: it hands the crown to me.
pub fn tick(cloud: &dyn CrownCloud, me: &Me) -> Result<Standing, CasError> {
    let reason = Reason::json(&me.name, &me.machine, &me.project);
    for _ in 0..3 {
        match cloud.claim(&me.id, &reason)? {
            ClaimResult::Success(_) => return held(cloud, &me.id),
            ClaimResult::AlreadyClaimed { held_by, .. } if held_by == me.id => {
                return held(cloud, &me.id);
            }
            ClaimResult::AlreadyClaimed { .. } => {
                let Some(lease) = cloud.lock(&me.id)? else { continue };
                let holder = holder_of(&lease);
                if holder.agent_id == me.id {
                    return held(cloud, &me.id);
                }
                let previous_session = holder.name == me.name && holder.machine == me.machine;
                if previous_session
                    && cloud.release_expecting(&holder.agent_id, holder.epoch, holder.renewal_count)?
                {
                    continue;
                }
                return Ok(Standing::Other(holder));
            }
            other => return Err(CasError::Other(format!("crown claim not granted: {other:?}"))),
        }
    }
    Err(CasError::Other("crown changed hands during the check".to_string()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bestowed {
    Moved(Holder),
    Unchanged(Holder),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BestowError {
    Offline { name: String },
    Lost,
    Unavailable(String),
}

impl std::fmt::Display for BestowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Offline { name } => write!(f, "{name} is not online, so the crown cannot go to it"),
            Self::Lost => write!(f, "the crown changed hands while moving it; try again"),
            Self::Unavailable(cause) => write!(f, "the crown could not be moved: {cause}"),
        }
    }
}

impl From<CasError> for BestowError {
    fn from(error: CasError) -> Self {
        Self::Unavailable(error.to_string())
    }
}

/// Move the crown to the live supervisor `target_id`. The holder's lock is
/// released only at the epoch and renewal count read here, so a renewal or
/// takeover in between leaves the crown where it is.
pub fn bestow(
    cloud: &dyn CrownCloud,
    project: &str,
    target_id: &str,
    target_name: &str,
) -> Result<Bestowed, BestowError> {
    let target = cloud
        .live_supervisors()?
        .into_iter()
        .find(|supervisor| supervisor.agent_id == target_id)
        .ok_or_else(|| BestowError::Offline { name: target_name.to_string() })?;
    let reason = Reason::json(&target.name, &target.machine, project);
    let current = cloud.lock(target_id)?.filter(|lease| !lease.is_expired());
    if let Some(lease) = &current {
        let holder = holder_of(lease);
        if holder.agent_id == target_id {
            return Ok(Bestowed::Unchanged(holder));
        }
        if !cloud.release_expecting(&holder.agent_id, holder.epoch, holder.renewal_count)? {
            return Err(BestowError::Lost);
        }
    }
    match cloud.claim(target_id, &reason)? {
        ClaimResult::Success(_) => Ok(Bestowed::Moved(held(cloud, target_id)?.holder().clone())),
        _ => {
            if let Some(lease) = current {
                let former = holder_of(&lease);
                let restore = lease.claim_reason.unwrap_or_default();
                let _ = cloud.claim(&former.agent_id, &restore);
            }
            Err(BestowError::Lost)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snapshot {
    pub v: u8,
    pub project: String,
    pub observed_at: DateTime<Utc>,
    pub holder: Holder,
}

pub fn snapshot(cas_root: &Path) -> Option<Snapshot> {
    serde_json::from_slice(&std::fs::read(cas_root.join(CACHE_FILE)).ok()?).ok()
}

pub(crate) fn record(cas_root: &Path, project: &str, holder: &Holder, now: DateTime<Utc>) -> std::io::Result<()> {
    use std::io::Write;
    let snapshot = Snapshot { v: 1, project: project.to_string(), observed_at: now, holder: holder.clone() };
    let mut staging = tempfile::NamedTempFile::new_in(cas_root)?;
    staging.write_all(&serde_json::to_vec_pretty(&snapshot)?)?;
    staging.persist(cas_root.join(CACHE_FILE)).map(|_| ()).map_err(|error| error.error)
}

/// The crown line for `worker_status`, from the last observation; never the network.
pub fn render_line(cas_root: &Path, self_id: Option<&str>, now: DateTime<Utc>) -> Option<String> {
    let snapshot = snapshot(cas_root)?;
    let holder = &snapshot.holder;
    let who = if Some(holder.agent_id.as_str()) == self_id {
        "you hold it".to_string()
    } else {
        format!("{} on {}", holder.name, holder.machine)
    };
    let mut line = format!("Crown: {who}");
    if (now - holder.renewed_at).num_seconds() > SILENT_AFTER_SECS {
        let passes_in = ((holder.expires_at - now).num_seconds().max(0) + 59) / 60;
        line.push_str(&format!(
            " (silent {} min; passes in {passes_in} min)",
            (now - holder.renewed_at).num_minutes()
        ));
    }
    Some(line)
}

pub struct HttpCrown {
    config: CloudConfig,
    project: String,
    aliases: Vec<String>,
}

impl HttpCrown {
    fn coordinator(&self, agent: &str) -> Result<CloudCoordinator, CasError> {
        Ok(CloudCoordinator::new(self.config.clone())?
            .with_timeout(CLOUD_TIMEOUT)
            .with_agent_id(agent)
            .with_canonical_id(Some(self.project.clone())))
    }

    fn key(&self) -> String {
        super::peer_claims::claim_key(&self.project, CROWN_KEY)
    }
}

impl CrownCloud for HttpCrown {
    fn claim(&self, agent: &str, reason: &str) -> Result<ClaimResult, CasError> {
        self.coordinator(agent)?.claim(&self.key(), CROWN_SECS, Some(reason))
    }

    fn renew(&self, agent: &str) -> Result<TaskLease, CasError> {
        self.coordinator(agent)?.renew(&self.key(), CROWN_SECS)
    }

    fn lock(&self, reader: &str) -> Result<Option<TaskLease>, CasError> {
        Ok(self
            .coordinator(reader)?
            .get_visible_lock(&self.key())?
            .map(|(info, _foreign)| lock_info_to_lease(&info)))
    }

    fn release_expecting(&self, agent: &str, epoch: u64, renewal_count: u32) -> Result<bool, CasError> {
        self.coordinator(agent)?.release_expecting(&self.key(), epoch, renewal_count)
    }

    fn live_supervisors(&self) -> Result<Vec<Supervisor>, CasError> {
        let agents = self.coordinator("crown")?.list_agent_infos()?;
        Ok(super::peers::repo_peers(&agents, &self.project, &self.aliases, None, Utc::now())
            .into_iter()
            .filter(|peer| peer.live)
            .map(|peer| Supervisor { agent_id: peer.agent_id, name: peer.name, machine: peer.machine })
            .collect())
    }
}

fn http(cas_root: &Path) -> Option<HttpCrown> {
    let config = CloudConfig::load_from_cas_dir(cas_root).ok()?;
    if !config.is_logged_in() {
        return None;
    }
    let project = super::resolve_canonical_id(cas_root)?;
    let aliases = super::project_aliases_from_config_toml(cas_root)
        .into_iter()
        .chain(std::iter::once(project.clone()))
        .collect();
    Some(HttpCrown { config, project, aliases })
}

fn local_supervisor(cas_root: &Path, agent_id: &str) -> Option<Me> {
    let agent = crate::store::open_agent_store(cas_root).ok()?.get(agent_id).ok()?;
    (agent.role == AgentRole::Supervisor).then(|| Me {
        id: agent.id,
        name: agent.name,
        machine: super::peers::machine_label_for(cas_root),
        project: super::resolve_canonical_id(cas_root).unwrap_or_default(),
    })
}

/// One daemon heartbeat for a registered supervisor: take or renew the crown
/// and record what Cloud says. `None` when this is not a supervisor of a
/// project that reaches Cloud, or Cloud cannot be reached.
pub fn observe(cas_root: &Path, agent_id: &str) -> Option<Standing> {
    let me = local_supervisor(cas_root, agent_id)?;
    let cloud = http(cas_root)?;
    match tick(&cloud, &me) {
        Ok(standing) => {
            if let Err(error) = record(cas_root, &me.project, standing.holder(), Utc::now()) {
                tracing::warn!(%error, "crown observation could not be recorded");
            }
            Some(standing)
        }
        Err(error) => {
            tracing::warn!(%error, "crown check failed");
            None
        }
    }
}

pub fn refusal_text(holder: &Holder, action: &str) -> String {
    // gate[G-177 crown]: Lead-only action refused for a supervisor that does not hold the project crown
    crate::gates::tag(
        "G-177",
        format!(
            "{action} is lead-only and {} on {} holds the project crown. Ask them to do it, \
             or have the operator bestow the crown to you from Commander.",
            holder.name, holder.machine
        ),
    )
}

/// The refusal a lead-only `action` earns `agent_id`, or `None` when it may go
/// ahead: it holds the crown (a free crown is taken here), it is not a
/// supervisor, or Cloud is unreachable (advisory infrastructure, fail open).
pub fn refusal(cas_root: &Path, agent_id: Option<&str>, action: &str) -> Option<String> {
    refusal_for(&observe(cas_root, agent_id?)?, action)
}

pub(crate) fn refusal_for(standing: &Standing, action: &str) -> Option<String> {
    match standing {
        Standing::Held(_) => None,
        Standing::Other(holder) => Some(refusal_text(holder, action)),
    }
}

/// Move the crown to the local supervisor `target_id` on behalf of the operator.
pub fn bestow_local(cas_root: &Path, target_id: &str) -> Result<Bestowed, BestowError> {
    let target = local_supervisor(cas_root, target_id)
        .ok_or_else(|| BestowError::Offline { name: target_id.to_string() })?;
    let cloud = http(cas_root).ok_or_else(|| BestowError::Unavailable("not logged in to Cassy Cloud".into()))?;
    let bestowed = bestow(&cloud, &target.project, &target.id, &target.name)?;
    let (Bestowed::Moved(holder) | Bestowed::Unchanged(holder)) = &bestowed;
    if let Err(error) = record(cas_root, &target.project, holder, Utc::now()) {
        tracing::warn!(%error, "crown observation could not be recorded");
    }
    Ok(bestowed)
}
