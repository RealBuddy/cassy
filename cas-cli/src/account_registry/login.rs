//! One login observation per account folder for every request in this process
//! (GH #2590). Each spawn used to run its own `auth status` probe for every
//! account, so two overlapping spawns contended for the same provider CLI and
//! one of them timed out into `Unknown` while the other saw `LoggedIn`.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};

use super::LoginState;
use crate::accounts::Provider;

/// A definite answer is reused for this long, so requests a few seconds apart
/// report the same state and age. Inconclusive answers are never reused.
const REUSE: Duration = Duration::from_secs(30);

/// A login state and when the provider CLI answered.
#[derive(Clone, Copy, Debug)]
pub(super) struct LoginObservation {
    pub(super) state: LoginState,
    pub(super) at: DateTime<Utc>,
}

#[derive(Default)]
struct Slot {
    latest: Option<(LoginObservation, Instant)>,
    probing: bool,
}

type Entry = Arc<(Mutex<Slot>, Condvar)>;

fn ledger() -> &'static Mutex<HashMap<(&'static str, PathBuf), Entry>> {
    static LEDGER: OnceLock<Mutex<HashMap<(&'static str, PathBuf), Entry>>> = OnceLock::new();
    LEDGER.get_or_init(Default::default)
}

/// Observe one account's login. A request that arrives while a probe for the
/// same folder is running waits for it and shares its answer, whatever it is.
/// Folder aliases resolve to one entry.
pub(super) fn observe(
    provider: Provider,
    folder: &Path,
    probe: impl FnOnce() -> LoginState,
) -> LoginObservation {
    let key = (provider.name(), folder.canonicalize().unwrap_or_else(|_| folder.to_owned()));
    let entry = ledger().lock().unwrap_or_else(PoisonError::into_inner).entry(key).or_default().clone();
    let (slot, finished) = &*entry;
    let mut guard = slot.lock().unwrap_or_else(PoisonError::into_inner);
    let mut waited = false;
    while guard.probing {
        waited = true;
        guard = finished.wait(guard).unwrap_or_else(PoisonError::into_inner);
    }
    if let Some((seen, taken)) = guard.latest
        && (waited || (seen.state != LoginState::Unknown && taken.elapsed() < REUSE))
    {
        return seen;
    }
    guard.probing = true;
    drop(guard);
    // A panicking probe must not leave the folder marked as probing forever.
    let state = std::panic::catch_unwind(std::panic::AssertUnwindSafe(probe)).unwrap_or(LoginState::Unknown);
    let seen = LoginObservation { state, at: Utc::now() };
    let mut guard = slot.lock().unwrap_or_else(PoisonError::into_inner);
    guard.latest = Some((seen, Instant::now()));
    guard.probing = false;
    finished.notify_all();
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;

    /// GH #2590: a second spawn arrived while the first was probing, and its own
    /// probe timed out. Both must report the first answer, once, with one age.
    #[test]
    fn overlapping_requests_on_one_account_share_one_observation() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join(".claude-pippenz");
        std::fs::create_dir(&folder).unwrap();
        let probes = Arc::new(AtomicUsize::new(0));
        let (started, running) = mpsc::channel();
        let (release, held) = mpsc::channel::<()>();
        let first = {
            let (folder, probes) = (folder.clone(), probes.clone());
            std::thread::spawn(move || observe(Provider::Claude, &folder, || {
                probes.fetch_add(1, Ordering::SeqCst);
                started.send(()).unwrap();
                held.recv().unwrap();
                LoginState::LoggedIn
            }))
        };
        running.recv().unwrap();
        let second = {
            let (folder, probes) = (folder.clone(), probes.clone());
            std::thread::spawn(move || observe(Provider::Claude, &folder, || {
                probes.fetch_add(1, Ordering::SeqCst);
                LoginState::Unknown
            }))
        };
        release.send(()).unwrap();
        let (first, second) = (first.join().unwrap(), second.join().unwrap());
        assert_eq!((first.state, second.state), (LoginState::LoggedIn, LoginState::LoggedIn));
        assert_eq!(first.at, second.at);
        assert_eq!(probes.load(Ordering::SeqCst), 1);

        // A later request inside the reuse window still sees that answer.
        let later = observe(Provider::Claude, &folder, || LoginState::Unknown);
        assert_eq!((later.state, later.at), (LoginState::LoggedIn, first.at));
    }

    #[test]
    fn an_inconclusive_answer_is_not_reused() {
        let home = tempfile::tempdir().unwrap();
        let folder = home.path().join(".claude-daniel");
        std::fs::create_dir(&folder).unwrap();
        assert_eq!(observe(Provider::Claude, &folder, || LoginState::Unknown).state, LoginState::Unknown);
        assert_eq!(observe(Provider::Claude, &folder, || LoginState::LoggedIn).state, LoginState::LoggedIn);
    }
}
