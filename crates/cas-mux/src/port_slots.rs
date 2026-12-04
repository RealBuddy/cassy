//! Per-worker port ranges (cas-1163).
//!
//! A worktree isolates files, not ports: parallel workers on one web app all
//! reach for the same dev-server port. Each worker is instead given a slot at
//! spawn, a fixed block of [`RANGE_SIZE`] ports starting at
//! `RANGE_START + index * RANGE_SIZE`, exported as `CAS_PORT_BASE` and
//! `CAS_PORT_COUNT`. Slots are one file each under `<cas_root>/port-slots/`,
//! claimed atomically, so two workers never share a range.
//!
//! A slot stays with its worker across recycles (same name, same range) and is
//! released at shutdown. A slot whose worktree no longer exists belongs to a
//! worker that is gone without a release (a crash), so it is reclaimed on the
//! next claim and never counts as an owner.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

/// First port of slot zero.
pub const RANGE_START: u16 = 24_000;
/// Ports per worker.
pub const RANGE_SIZE: u16 = 20;
/// Ranges handed out before a claim fails: ports `24000..=28999`.
pub const SLOT_COUNT: u16 = 250;
/// Worker environment variable: first port of the worker's range.
pub const BASE_ENV: &str = "CAS_PORT_BASE";
/// Worker environment variable: how many ports the range holds.
pub const COUNT_ENV: &str = "CAS_PORT_COUNT";

/// One worker's range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortSlot {
    pub index: u16,
    pub worker: String,
    /// The worker's checkout; a slot is stale once it is gone.
    pub worktree: Option<PathBuf>,
}

impl PortSlot {
    pub fn base(&self) -> u16 {
        RANGE_START + self.index * RANGE_SIZE
    }

    pub fn last(&self) -> u16 {
        self.base() + RANGE_SIZE - 1
    }

    pub fn contains(&self, port: u16) -> bool {
        (self.base()..=self.last()).contains(&port)
    }

    fn is_live(&self) -> bool {
        self.worktree.as_deref().is_none_or(Path::exists)
    }
}

#[derive(Serialize, Deserialize)]
struct SlotFile {
    worker: String,
    #[serde(default)]
    worktree: Option<PathBuf>,
}

fn slots_dir(cas_root: &Path) -> PathBuf {
    cas_root.join("port-slots")
}

fn slot_path(cas_root: &Path, index: u16) -> PathBuf {
    slots_dir(cas_root).join(format!("{index}.json"))
}

/// Every readable slot file, live or stale.
fn read_slots(cas_root: &Path) -> Vec<PortSlot> {
    (0..SLOT_COUNT)
        .filter_map(|index| {
            let file: SlotFile =
                serde_json::from_str(&std::fs::read_to_string(slot_path(cas_root, index)).ok()?).ok()?;
            Some(PortSlot { index, worker: file.worker, worktree: file.worktree })
        })
        .collect()
}

/// The worker's slot, claiming the lowest free one on first call. Idempotent:
/// a worker that already holds a slot gets the same one back.
pub fn claim(cas_root: &Path, worker: &str, worktree: Option<&Path>) -> io::Result<PortSlot> {
    static NEXT_TMP: AtomicU64 = AtomicU64::new(0);
    let held = read_slots(cas_root);
    if let Some(mine) = held.iter().find(|slot| slot.worker == worker) {
        return Ok(mine.clone());
    }
    let dir = slots_dir(cas_root);
    std::fs::create_dir_all(&dir)?;
    let body = serde_json::to_vec(&SlotFile { worker: worker.to_string(), worktree: worktree.map(Path::to_path_buf) })
        .map_err(io::Error::other)?;
    // Written whole, then linked into place: the link fails if the slot exists,
    // so a claim is atomic and never leaves a half-written file.
    let staged = dir.join(format!(".claim-{}-{}.tmp", std::process::id(), NEXT_TMP.fetch_add(1, Ordering::Relaxed)));
    std::fs::write(&staged, body)?;
    let claimed = (0..SLOT_COUNT).find_map(|index| {
        let path = slot_path(cas_root, index);
        match held.iter().find(|slot| slot.index == index) {
            Some(slot) if slot.is_live() => return None,
            Some(_) => {
                let _ = std::fs::remove_file(&path);
            }
            None if path.exists() => return None,
            None => {}
        }
        std::fs::hard_link(&staged, &path).ok().map(|()| index)
    });
    let _ = std::fs::remove_file(&staged);
    claimed
        .map(|index| PortSlot { index, worker: worker.to_string(), worktree: worktree.map(Path::to_path_buf) })
        .ok_or_else(|| io::Error::other(format!("all {SLOT_COUNT} worker port ranges are claimed")))
}

/// Free the worker's range at shutdown.
pub fn release(cas_root: &Path, worker: &str) {
    for slot in read_slots(cas_root).into_iter().filter(|slot| slot.worker == worker) {
        let _ = std::fs::remove_file(slot_path(cas_root, slot.index));
    }
}

/// The worker's live slot.
pub fn slot_of(cas_root: &Path, worker: &str) -> Option<PortSlot> {
    read_slots(cas_root).into_iter().find(|slot| slot.worker == worker && slot.is_live())
}

/// The live slot whose range holds `port`.
pub fn owner_of(cas_root: &Path, port: u16) -> Option<PortSlot> {
    read_slots(cas_root).into_iter().find(|slot| slot.contains(port) && slot.is_live())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    #[test]
    fn two_workers_get_disjoint_ranges_and_a_worker_keeps_its_own() {
        let dir = root();
        let (a, b) = (dir.path().join("a"), dir.path().join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let first = claim(dir.path(), "worker-a", Some(&a)).unwrap();
        let second = claim(dir.path(), "worker-b", Some(&b)).unwrap();
        assert!(first.last() < second.base() || second.last() < first.base(), "{first:?} overlaps {second:?}");
        assert_eq!(claim(dir.path(), "worker-a", Some(&a)).unwrap(), first, "a recycle keeps the range");
        assert_eq!(owner_of(dir.path(), second.base() + 3).unwrap().worker, "worker-b");
        assert_eq!(owner_of(dir.path(), RANGE_START - 1), None);
    }

    #[test]
    fn a_released_or_orphaned_range_is_free_to_claim_again() {
        let dir = root();
        let (a, b) = (dir.path().join("a"), dir.path().join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let first = claim(dir.path(), "worker-a", Some(&a)).unwrap();
        release(dir.path(), "worker-a");
        assert_eq!(owner_of(dir.path(), first.base()), None);
        assert_eq!(claim(dir.path(), "worker-b", Some(&b)).unwrap().base(), first.base());

        // A crashed worker never released; its worktree is gone, so it owns nothing.
        std::fs::remove_dir_all(&b).unwrap();
        assert_eq!(owner_of(dir.path(), first.base()), None);
        assert_eq!(claim(dir.path(), "worker-c", Some(dir.path())).unwrap().base(), first.base());
    }
}
