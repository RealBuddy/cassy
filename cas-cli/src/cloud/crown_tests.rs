use std::sync::{Arc, Mutex};

use chrono::{DateTime, Duration, TimeZone, Utc};

use super::crown::*;
use crate::error::CasError;
use crate::types::{ClaimResult, LeaseStatus, TaskLease};

struct Lock {
    agent: String,
    reason: String,
    epoch: u64,
    renewal_count: u32,
    renewed_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
}

struct World {
    now: DateTime<Utc>,
    lock: Option<Lock>,
    epochs: u64,
    online: Vec<Supervisor>,
}

#[derive(Clone)]
struct FakeCloud(Arc<Mutex<World>>);

impl FakeCloud {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(World {
            now: Utc.with_ymd_and_hms(2026, 12, 4, 18, 0, 0).unwrap(),
            lock: None,
            epochs: 0,
            online: Vec::new(),
        })))
    }

    fn pass(&self, minutes: i64) {
        self.0.lock().unwrap().now += Duration::minutes(minutes);
    }

    fn online(&self, id: &str, name: &str) {
        self.0.lock().unwrap().online.push(Supervisor {
            agent_id: id.to_string(),
            name: name.to_string(),
            machine: "box".to_string(),
        });
    }
}

fn lease(lock: &Lock) -> TaskLease {
    TaskLease {
        task_id: "crown".to_string(),
        agent_id: lock.agent.clone(),
        status: LeaseStatus::Active,
        acquired_at: lock.renewed_at,
        expires_at: lock.expires_at,
        renewed_at: lock.renewed_at,
        renewal_count: lock.renewal_count,
        epoch: lock.epoch,
        claim_reason: Some(lock.reason.clone()),
    }
}

impl CrownCloud for FakeCloud {
    fn claim(&self, agent: &str, reason: &str) -> Result<ClaimResult, CasError> {
        let mut world = self.0.lock().unwrap();
        let now = world.now;
        if let Some(lock) = world.lock.as_ref().filter(|lock| lock.expires_at > now) {
            return Ok(if lock.agent == agent {
                ClaimResult::Success(lease(lock))
            } else {
                ClaimResult::AlreadyClaimed {
                    task_id: "crown".to_string(),
                    held_by: lock.agent.clone(),
                    user_id: None,
                    expires_at: lock.expires_at,
                }
            });
        }
        world.epochs += 1;
        let lock = Lock {
            agent: agent.to_string(),
            reason: reason.to_string(),
            epoch: world.epochs,
            renewal_count: 0,
            renewed_at: now,
            expires_at: now + Duration::seconds(CROWN_SECS.into()),
        };
        let granted = lease(&lock);
        world.lock = Some(lock);
        Ok(ClaimResult::Success(granted))
    }

    fn renew(&self, agent: &str) -> Result<TaskLease, CasError> {
        let mut world = self.0.lock().unwrap();
        let now = world.now;
        match world.lock.as_mut().filter(|lock| lock.agent == agent && lock.expires_at > now) {
            Some(lock) => {
                lock.renewed_at = now;
                lock.expires_at = now + Duration::seconds(CROWN_SECS.into());
                lock.renewal_count += 1;
                Ok(lease(lock))
            }
            None => Err(CasError::Other("not the holder".to_string())),
        }
    }

    fn lock(&self, _reader: &str) -> Result<Option<TaskLease>, CasError> {
        let world = self.0.lock().unwrap();
        Ok(world.lock.as_ref().filter(|lock| lock.expires_at > world.now).map(lease))
    }

    fn release_expecting(&self, agent: &str, epoch: u64, renewal_count: u32) -> Result<bool, CasError> {
        let mut world = self.0.lock().unwrap();
        match &world.lock {
            Some(lock) if lock.agent == agent && lock.epoch == epoch && lock.renewal_count == renewal_count => {
                world.lock = None;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn live_supervisors(&self) -> Result<Vec<Supervisor>, CasError> {
        Ok(self.0.lock().unwrap().online.clone())
    }
}

fn me(id: &str, name: &str) -> Me {
    Me { id: id.to_string(), name: name.to_string(), machine: "box".to_string(), project: "github.com/o/r".to_string() }
}

fn holder_name(standing: &Standing) -> &str {
    &standing.holder().name
}

#[test]
fn first_supervisor_holds_and_a_silent_holder_loses_it_after_fifteen_minutes() {
    let cloud = FakeCloud::new();
    let (soundwave, prowl) = (me("a1", "soundwave"), me("b1", "prowl"));

    assert!(matches!(tick(&cloud, &soundwave).unwrap(), Standing::Held(_)));
    let second = tick(&cloud, &prowl).unwrap();
    assert!(matches!(second, Standing::Other(_)));
    assert_eq!(holder_name(&second), "soundwave");

    cloud.pass(14);
    assert!(matches!(tick(&cloud, &prowl).unwrap(), Standing::Other(_)));

    cloud.pass(1);
    assert!(matches!(tick(&cloud, &prowl).unwrap(), Standing::Held(_)));
    let returned = tick(&cloud, &soundwave).unwrap();
    assert!(matches!(returned, Standing::Other(_)));
    assert_eq!(holder_name(&returned), "prowl");
}

#[test]
fn a_renewing_holder_keeps_the_crown_past_fifteen_minutes() {
    let cloud = FakeCloud::new();
    let (soundwave, prowl) = (me("a1", "soundwave"), me("b1", "prowl"));
    tick(&cloud, &soundwave).unwrap();
    for _ in 0..4 {
        cloud.pass(5);
        assert!(matches!(tick(&cloud, &soundwave).unwrap(), Standing::Held(_)));
    }
    assert!(matches!(tick(&cloud, &prowl).unwrap(), Standing::Other(_)));
}

#[test]
fn two_supervisors_starting_together_yield_one_holder() {
    for _ in 0..20 {
        let cloud = FakeCloud::new();
        let standings: Vec<Standing> = [me("a1", "soundwave"), me("b1", "prowl")]
            .into_iter()
            .map(|me| {
                let cloud = cloud.clone();
                std::thread::spawn(move || tick(&cloud, &me).unwrap())
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|handle| handle.join().unwrap())
            .collect();
        assert_eq!(standings.iter().filter(|standing| matches!(standing, Standing::Held(_))).count(), 1);
        assert_eq!(standings[0].holder().agent_id, standings[1].holder().agent_id);
    }
}

#[test]
fn only_the_non_holder_is_refused_and_the_refusal_names_the_holder() {
    let cloud = FakeCloud::new();
    let held = tick(&cloud, &me("a1", "soundwave")).unwrap();
    let other = tick(&cloud, &me("b1", "prowl")).unwrap();

    assert_eq!(refusal_for(&held, "worktree_merge"), None);
    let refused = refusal_for(&other, "worktree_merge").unwrap();
    assert_eq!(crate::gates::codes_in(&refused), ["G-177"]);
    assert!(refused.contains("soundwave"));
}

#[test]
fn a_restarted_supervisor_takes_back_its_own_crown_under_a_new_agent_id() {
    let cloud = FakeCloud::new();
    tick(&cloud, &me("a1", "soundwave")).unwrap();
    let restarted = tick(&cloud, &me("a2", "soundwave")).unwrap();
    assert!(matches!(&restarted, Standing::Held(holder) if holder.agent_id == "a2"));
    assert!(matches!(tick(&cloud, &me("b1", "prowl")).unwrap(), Standing::Other(_)));
}

#[test]
fn bestow_moves_the_crown_to_an_online_supervisor_and_refuses_an_offline_one() {
    let cloud = FakeCloud::new();
    cloud.online("a1", "soundwave");
    cloud.online("b1", "prowl");
    tick(&cloud, &me("a1", "soundwave")).unwrap();

    assert_eq!(
        bestow(&cloud, "github.com/o/r", "c1", "gone").unwrap_err(),
        BestowError::Offline { name: "gone".to_string() }
    );
    assert!(matches!(tick(&cloud, &me("b1", "prowl")).unwrap(), Standing::Other(_)));

    let moved = bestow(&cloud, "github.com/o/r", "b1", "prowl").unwrap();
    assert!(matches!(&moved, Bestowed::Moved(holder) if holder.agent_id == "b1"));
    assert!(matches!(tick(&cloud, &me("a1", "soundwave")).unwrap(), Standing::Other(_)));
    assert!(matches!(tick(&cloud, &me("b1", "prowl")).unwrap(), Standing::Held(_)));
    assert!(matches!(
        bestow(&cloud, "github.com/o/r", "b1", "prowl").unwrap(),
        Bestowed::Unchanged(_)
    ));
}

#[test]
fn worker_status_line_names_the_holder_and_when_a_silent_crown_passes() {
    let cloud = FakeCloud::new();
    cloud.online("a1", "soundwave");
    let held = tick(&cloud, &me("a1", "soundwave")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let observed = cloud.0.lock().unwrap().now;
    record(dir.path(), "github.com/o/r", held.holder(), observed).unwrap();

    let line = render_line(dir.path(), Some("b1"), observed).unwrap();
    assert!(line.contains("soundwave"));
    assert!(!line.contains("passes"));
    assert!(render_line(dir.path(), Some("a1"), observed).unwrap().contains("you hold it"));

    let silent = render_line(dir.path(), Some("b1"), observed + Duration::minutes(6)).unwrap();
    assert!(silent.contains("passes in 9 min"));
}
