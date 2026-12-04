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
use crate::types::{AgentRole, AgentStatus, ClaimResult, TaskLease};

pub const CROWN_SECS: u32 = 900;
const BESTOW_SECS: u32 = 300;
const CROWN_KEY: &str = "crown";
const BESTOW_KEY: &str = "crown-bestow";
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
    fn bestowal(&self, reader: &str) -> Result<Option<TaskLease>, CasError>;
    fn claim_bestowal(&self, agent: &str, reason: &str) -> Result<bool, CasError>;
    fn clear_bestowal(&self, agent: &str) -> Result<(), CasError>;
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
/// previous session: it hands the crown to me. While the operator's bestowal
/// names another supervisor, I hand the crown over if I hold it and take
/// nothing if I do not.
pub fn tick(cloud: &dyn CrownCloud, me: &Me) -> Result<Standing, CasError> {
    let intent = cloud.bestowal(&me.id)?;
    if let Some(target) = intent.as_ref().filter(|lease| lease.agent_id != me.id) {
        return yield_crown(cloud, me, holder_of(target));
    }
    let standing = claim_or_renew(cloud, me)?;
    if intent.is_some() && matches!(standing, Standing::Held(_)) {
        let _ = cloud.clear_bestowal(&me.id);
    }
    Ok(standing)
}

fn yield_crown(cloud: &dyn CrownCloud, me: &Me, target: Holder) -> Result<Standing, CasError> {
    match cloud.lock(&me.id)? {
        Some(lease) if lease.agent_id == me.id => {
            let mine = holder_of(&lease);
            if cloud.release_expecting(&me.id, mine.epoch, mine.renewal_count)? {
                Ok(Standing::Other(target))
            } else {
                Ok(Standing::Held(mine))
            }
        }
        Some(lease) => Ok(Standing::Other(holder_of(&lease))),
        None => Ok(Standing::Other(target)),
    }
}

fn claim_or_renew(cloud: &dyn CrownCloud, me: &Me) -> Result<Standing, CasError> {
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
    Requested { holder: Holder, target: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BestowError {
    Offline { name: String },
    Lost,
    Pending,
    Unavailable(String),
}

impl std::fmt::Display for BestowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Offline { name } => write!(f, "{name} is not online, so the crown cannot go to it"),
            Self::Lost => write!(f, "the crown changed hands while moving it; try again"),
            Self::Pending => write!(f, "another bestowal is already waiting for the holder to hand over; try again shortly"),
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
/// takeover in between leaves the crown where it is. A lock Cloud will not
/// release for this account stays with its owner, who is asked to hand it
/// over at its next heartbeat.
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
    let current = cloud.lock(target_id)?;
    if let Some(lease) = &current {
        let holder = holder_of(lease);
        if holder.agent_id == target_id {
            return Ok(Bestowed::Unchanged(holder));
        }
        match cloud.release_expecting(&holder.agent_id, holder.epoch, holder.renewal_count) {
            Ok(true) => {}
            Ok(false) => return Err(BestowError::Lost),
            Err(_) => {
                if !cloud.claim_bestowal(target_id, &reason)? {
                    return Err(BestowError::Pending);
                }
                return Ok(Bestowed::Requested { holder, target: target.name });
            }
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

/// The crown as the last observation recorded it, from one viewer's side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub holder: Holder,
    pub mine: bool,
}

impl View {
    pub fn silent_for(&self, now: DateTime<Utc>) -> Option<chrono::Duration> {
        let silent = now - self.holder.renewed_at;
        (silent.num_seconds() > SILENT_AFTER_SECS).then_some(silent)
    }

    pub fn passes_in_minutes(&self, now: DateTime<Utc>) -> Option<i64> {
        self.silent_for(now)
            .map(|_| ((self.holder.expires_at - now).num_seconds().max(0) + 59) / 60)
    }
}

fn view_of(snapshot: Snapshot, viewer: Option<&str>) -> View {
    View { mine: viewer == Some(snapshot.holder.agent_id.as_str()), holder: snapshot.holder }
}

/// The crown for `viewer`, from the last observation; never the network.
pub fn view(cas_root: &Path, viewer: Option<&str>) -> Option<View> {
    snapshot(cas_root).map(|snapshot| view_of(snapshot, viewer))
}

/// The crown from the side of the supervisor of `factory_session`.
pub fn session_view(cas_root: &Path, factory_session: &str) -> Option<View> {
    let snapshot = snapshot(cas_root)?;
    let supervisor = session_supervisor(cas_root, factory_session);
    Some(view_of(snapshot, supervisor.as_deref()))
}

pub(crate) fn session_supervisor(cas_root: &Path, factory_session: &str) -> Option<String> {
    crate::store::open_agent_store(cas_root)
        .ok()?
        .list(None)
        .ok()?
        .into_iter()
        .filter(|agent| {
            agent.role == AgentRole::Supervisor
                && agent.factory_session.as_deref() == Some(factory_session)
                && agent.status != AgentStatus::Shutdown
        })
        .max_by_key(|agent| agent.last_heartbeat)
        .map(|agent| agent.id)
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

    fn key(&self, name: &str) -> String {
        super::peer_claims::claim_key(&self.project, name)
    }

    fn live_lock(&self, reader: &str, name: &str) -> Result<Option<TaskLease>, CasError> {
        Ok(self
            .coordinator(reader)?
            .get_visible_lock(&self.key(name))?
            .map(|(info, _foreign)| lock_info_to_lease(&info))
            .filter(|lease| !lease.is_expired()))
    }
}

impl CrownCloud for HttpCrown {
    fn claim(&self, agent: &str, reason: &str) -> Result<ClaimResult, CasError> {
        self.coordinator(agent)?.claim(&self.key(CROWN_KEY), CROWN_SECS, Some(reason))
    }

    fn renew(&self, agent: &str) -> Result<TaskLease, CasError> {
        self.coordinator(agent)?.renew(&self.key(CROWN_KEY), CROWN_SECS)
    }

    fn lock(&self, reader: &str) -> Result<Option<TaskLease>, CasError> {
        self.live_lock(reader, CROWN_KEY)
    }

    fn release_expecting(&self, agent: &str, epoch: u64, renewal_count: u32) -> Result<bool, CasError> {
        self.coordinator(agent)?.release_expecting(&self.key(CROWN_KEY), epoch, renewal_count)
    }

    fn live_supervisors(&self) -> Result<Vec<Supervisor>, CasError> {
        let agents = self.coordinator("crown")?.list_agent_infos()?;
        Ok(super::peers::repo_peers(&agents, &self.project, &self.aliases, None, Utc::now())
            .into_iter()
            .filter(|peer| peer.live)
            .map(|peer| Supervisor { agent_id: peer.agent_id, name: peer.name, machine: peer.machine })
            .collect())
    }

    fn bestowal(&self, reader: &str) -> Result<Option<TaskLease>, CasError> {
        self.live_lock(reader, BESTOW_KEY)
    }

    fn claim_bestowal(&self, agent: &str, reason: &str) -> Result<bool, CasError> {
        Ok(match self.coordinator(agent)?.claim(&self.key(BESTOW_KEY), BESTOW_SECS, Some(reason))? {
            ClaimResult::Success(_) => true,
            ClaimResult::AlreadyClaimed { held_by, .. } => held_by == agent,
            _ => false,
        })
    }

    fn clear_bestowal(&self, agent: &str) -> Result<(), CasError> {
        self.coordinator(agent)?.release(&self.key(BESTOW_KEY))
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

fn check(cas_root: &Path, agent_id: &str) -> Option<Result<Standing, CasError>> {
    let me = local_supervisor(cas_root, agent_id)?;
    let cloud = http(cas_root)?;
    let outcome = tick(&cloud, &me);
    if let Ok(standing) = &outcome
        && let Err(error) = record(cas_root, &me.project, standing.holder(), Utc::now())
    {
        tracing::warn!(%error, "crown observation could not be recorded");
    }
    Some(outcome)
}

/// One daemon heartbeat: take or renew the crown for a registered supervisor.
pub fn observe(cas_root: &Path, agent_id: &str) -> Option<Standing> {
    match check(cas_root, agent_id)? {
        Ok(standing) => Some(standing),
        Err(error) => {
            tracing::warn!(%error, "crown check failed");
            None
        }
    }
}

fn refusal_text(action: &str, cause: String) -> String {
    // gate[G-177 crown]: Lead-only action refused for a supervisor that does not hold the project crown
    crate::gates::tag("G-177", format!("{action} is lead-only and {cause}"))
}

fn holder_cause(holder: &Holder) -> String {
    format!(
        "{} on {} holds the project crown. Ask them to do it, or have the operator bestow the crown to you from Commander.",
        holder.name, holder.machine
    )
}

/// The refusal a lead-only `action` earns `agent_id`, or `None` when it may go
/// ahead: the agent holds the crown (a free crown is taken here) or no crown
/// applies to it (not a supervisor, or a project that does not reach Cloud).
pub fn refusal(cas_root: &Path, agent_id: Option<&str>, action: &str) -> Option<String> {
    let agent_id = agent_id?;
    let outcome = check(cas_root, agent_id)?;
    refusal_from(outcome, snapshot(cas_root), agent_id, action, Utc::now())
}

pub(crate) fn refusal_from(
    outcome: Result<Standing, CasError>,
    last_observed: Option<Snapshot>,
    agent_id: &str,
    action: &str,
    now: DateTime<Utc>,
) -> Option<String> {
    match outcome {
        Ok(Standing::Held(_)) => None,
        Ok(Standing::Other(holder)) => Some(refusal_text(action, holder_cause(&holder))),
        Err(error) => match last_observed.filter(|snapshot| snapshot.holder.expires_at > now) {
            Some(snapshot) if snapshot.holder.agent_id == agent_id => None,
            Some(snapshot) => Some(refusal_text(action, holder_cause(&snapshot.holder))),
            None => Some(refusal_text(
                action,
                format!("the project crown could not be checked ({error}). Retry when Cloud is reachable."),
            )),
        },
    }
}

/// Move the crown to the local supervisor `target_id` on behalf of the operator.
pub fn bestow_local(cas_root: &Path, target_id: &str) -> Result<Bestowed, BestowError> {
    let target = local_supervisor(cas_root, target_id)
        .ok_or_else(|| BestowError::Offline { name: target_id.to_string() })?;
    let cloud = http(cas_root).ok_or_else(|| BestowError::Unavailable("not logged in to Cassy Cloud".into()))?;
    let bestowed = bestow(&cloud, &target.project, &target.id, &target.name)?;
    if let Bestowed::Moved(holder) | Bestowed::Unchanged(holder) = &bestowed
        && let Err(error) = record(cas_root, &target.project, holder, Utc::now())
    {
        tracing::warn!(%error, "crown observation could not be recorded");
    }
    Ok(bestowed)
}
