//! cas-a047 (GH #2834): two consecutive failed gate runs on one shared branch
//! with the same failure signature (failing test files and first error line)
//! are a deterministic red, not a flake. Cassy wakes the supervisor once,
//! opens a diagnose task and holds factory merges, pushes and reruns into that
//! branch until a delivery that touches a failing file (or the diagnose task's
//! own delivery) lands, the branch goes green, or a live supervisor overrides
//! with a reason. Detection reads the completed runs the CI watcher already
//! lists; it adds no rerun, poll or lap.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use cas_store::NotificationPriority;
use serde::{Deserialize, Serialize};

use crate::ui::factory::daemon::runtime::ci_watch::{self, CiRun, CiTransport};

const STATE_FILE: &str = "ci-deterministic.json";
const LOCK_FILE: &str = "ci-deterministic.lock";
/// Decision-note marker on the diagnose task that lifts the hold.
pub(crate) const OVERRIDE_MARKER: &str = "CI HOLD OVERRIDE:";
const ERROR_CAP: usize = 300;

/// What a failed run failed on: the failing test files (jest/vitest `FAIL
/// <file>`) or Rust test names, and the first error line. The default, with no
/// files, stands for a red whose log names no failing test; it matches nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Signature {
    pub files: Vec<String>,
    pub first_error: Option<String>,
}

impl Signature {
    /// `None` when the log names no failing test: a bare exit code or a
    /// runner error is not evidence of the same failure twice.
    pub(crate) fn from_log(log: &str) -> Option<Self> {
        let lines: Vec<String> = log.lines().map(ci_watch::log_text).collect();
        let mut files: BTreeSet<String> = ci_watch::failing_tests(log).collect();
        for line in &lines {
            if let Some(rest) = line.trim().strip_prefix("FAIL ")
                && let Some(file) = rest.split_whitespace().next()
                && !file.starts_with('[')
            {
                files.insert(file.to_string());
            }
        }
        if files.is_empty() {
            return None;
        }
        Some(Self { files: files.into_iter().collect(), first_error: first_error(&lines) })
    }

    fn describe(&self) -> String {
        format!(
            "{} failing ({}); first error: {}",
            self.files.len(),
            self.files.join(", "),
            self.first_error.as_deref().unwrap_or("not found in the log"),
        )
    }
}

/// The first line under the first non-console jest `●` block, else the first
/// error or panic line; GitHub's closing `##[error]Process completed` names no
/// cause and is skipped.
fn first_error(lines: &[String]) -> Option<String> {
    let after_block = lines
        .iter()
        .position(|line| line.trim().starts_with('●') && line.trim() != "● Console")
        .and_then(|block| lines[block + 1..].iter().map(|line| line.trim()).find(|line| !line.is_empty()));
    let marker = || {
        lines.iter().map(|line| line.trim()).find(|line| {
            !line.starts_with("##[error]Process completed")
                && (line.contains("error:") || line.contains("Error:") || line.contains("error[") || line.contains("panicked at"))
        })
    };
    after_block.or_else(marker).map(|line| line.chars().take(ERROR_CAP).collect())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FailedRun {
    run_id: u64,
    attempt: u64,
    sha: String,
    url: String,
    signature: Signature,
}

/// A held branch. `run_ids` are the identical red runs reruns may not repeat;
/// `fixes` are the source commits admitted as its fix, whose merge releases it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Hold {
    pub branch: String,
    pub signature: Signature,
    pub run_ids: Vec<u64>,
    pub diagnose_task: String,
    #[serde(default)]
    pub fixes: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Entry {
    branch: String,
    workflow: String,
    last_failed: Option<FailedRun>,
    hold: Option<Hold>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct State {
    entries: Vec<Entry>,
}

fn read_state(cas_dir: &Path) -> State {
    std::fs::read(cas_dir.join(STATE_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Read-modify-write under an exclusive lock: the daemon records runs while
/// an MCP merge may release a hold.
fn update_state<T>(cas_dir: &Path, change: impl FnOnce(&mut State) -> T) -> std::io::Result<T> {
    let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(cas_dir.join(LOCK_FILE))?;
    fs2::FileExt::lock_exclusive(&lock)?;
    let mut state = read_state(cas_dir);
    let out = change(&mut state);
    let tmp = cas_dir.join(format!("{STATE_FILE}.tmp"));
    std::fs::write(&tmp, serde_json::to_vec_pretty(&state).map_err(std::io::Error::other)?)?;
    std::fs::rename(&tmp, cas_dir.join(STATE_FILE))?;
    Ok(out)
}

fn normalize(branch: &str) -> &str {
    let branch = branch.strip_prefix("refs/heads/").unwrap_or(branch);
    branch.strip_prefix("origin/").unwrap_or(branch)
}

/// Record the poll's completed runs on shared branches: the repository's
/// default branch, the configured integration branch and `epic/` branches. A
/// worker's own `factory/` lane is excluded: its pushes are its owner's fix
/// attempts and the red-lane relay already routes them.
pub(crate) fn observe(cas_dir: &Path, session_name: &str, transport: &dyn CiTransport, runs: &[CiRun]) {
    use crate::mcp::tools::core::task::repo_context::{integration_branch, resolve_default_branch};
    let shared: Vec<String> = [integration_branch(cas_dir).map(|(_, branch)| branch), resolve_default_branch(cas_dir).ok()]
        .into_iter()
        .flatten()
        .collect();
    let mut runs: Vec<&CiRun> = runs
        .iter()
        .filter(|run| run.head_branch.starts_with("epic/") || shared.contains(&run.head_branch))
        .filter(|run| matches!(run.conclusion.as_deref(), Some("success" | "failure")))
        .collect();
    runs.sort_by_key(|run| (run.id, run.run_attempt));
    let decisive = |run: &CiRun| {
        let later: Vec<&&CiRun> = runs.iter()
            .filter(|other| other.head_branch == run.head_branch && other.name == run.name
                && (other.id, other.run_attempt) > (run.id, run.run_attempt))
            .collect();
        later.len() < 2 && !later.iter().any(|other| other.conclusion.as_deref() == Some("success"))
    };
    for run in runs.iter().copied().filter(|&run| decisive(run) && !seen(cas_dir, run)) {
        match run.conclusion.as_deref() {
            Some("success") => {
                let cleared = update_state(cas_dir, |state| {
                    state.entries.retain(|entry| !(entry.branch == run.head_branch && entry.workflow == run.name));
                });
                if let Err(error) = cleared {
                    tracing::warn!(%error, branch = %run.head_branch, "deterministic-red state not cleared");
                }
            }
            Some("failure") => {
                let log = match transport.failed_log(run.id) {
                    Ok(log) => log,
                    Err(error) => {
                        tracing::debug!(run = run.id, %error, "failed log unavailable for deterministic-red check");
                        continue;
                    }
                };
                let signature = log.as_deref().and_then(Signature::from_log).unwrap_or_default();
                if let Err(error) = record_failure(cas_dir, session_name, run, signature) {
                    tracing::warn!(%error, run = run.id, "deterministic-red state not recorded");
                }
            }
            _ => {}
        }
    }
}

/// The state already reflects a run no newer than its branch's last recorded
/// failure, and a green run when there is no failure to clear.
fn seen(cas_dir: &Path, run: &CiRun) -> bool {
    let state = read_state(cas_dir);
    let entry = state.entries.iter().find(|entry| entry.branch == run.head_branch && entry.workflow == run.name);
    match entry.and_then(|entry| entry.last_failed.as_ref()) {
        Some(last) => (run.id, run.run_attempt) <= (last.run_id, last.attempt),
        None => run.conclusion.as_deref() == Some("success"),
    }
}

/// Compare with the previous failed run of this branch and workflow; on a
/// match, hold the branch once, open its diagnose task and wake the supervisor.
fn record_failure(cas_dir: &Path, session_name: &str, run: &CiRun, signature: Signature) -> std::io::Result<()> {
    let failed = FailedRun {
        run_id: run.id,
        attempt: run.run_attempt,
        sha: run.head_sha.clone(),
        url: run.html_url.clone(),
        signature: signature.clone(),
    };
    let new_hold = update_state(cas_dir, |state| {
        let index = match state.entries.iter().position(|e| e.branch == run.head_branch && e.workflow == run.name) {
            Some(index) => index,
            None => {
                state.entries.push(Entry { branch: run.head_branch.clone(), workflow: run.name.clone(), ..Entry::default() });
                state.entries.len() - 1
            }
        };
        let entry = &mut state.entries[index];
        let previous = entry.last_failed.replace(failed.clone());
        // A different failure is a new problem, not this one again.
        let Some(previous) = previous.filter(|previous| !signature.files.is_empty() && previous.signature == signature) else {
            entry.hold = None;
            return None;
        };
        if let Some(hold) = entry.hold.as_mut().filter(|hold| hold.signature == signature) {
            hold.run_ids.push(run.id);
            return None;
        }
        let hold = Hold {
            branch: run.head_branch.clone(),
            signature: signature.clone(),
            run_ids: vec![previous.run_id, run.id],
            diagnose_task: String::new(),
            fixes: Vec::new(),
        };
        entry.hold = Some(hold.clone());
        Some((hold, previous))
    })?;
    let Some((mut hold, previous)) = new_hold else { return Ok(()) };
    hold.diagnose_task = open_diagnose_task(cas_dir, &hold, &previous, &failed).unwrap_or_default();
    let diagnose_task = hold.diagnose_task.clone();
    update_state(cas_dir, |state| {
        if let Some(stored) = state.entries.iter_mut().filter_map(|entry| entry.hold.as_mut())
            .find(|stored| stored.branch == hold.branch && stored.run_ids.contains(&run.id))
        {
            stored.diagnose_task = diagnose_task;
        }
    })?;
    wake_supervisor(cas_dir, session_name, &hold, &previous, &failed);
    Ok(())
}

fn hold_terms(hold: &Hold) -> String {
    format!(
        "Factory merges, pushes and reruns into {branch} are held until a delivery that touches a failing file \
         or this diagnose task's delivery lands, or {branch} goes green. Supervisor override with a reason: \
         task action=notes id={task} note_type=decision notes=\"{OVERRIDE_MARKER} <reason>\".",
        branch = hold.branch,
        task = hold.diagnose_task,
    )
}

fn open_diagnose_task(cas_dir: &Path, hold: &Hold, previous: &FailedRun, current: &FailedRun) -> Option<String> {
    use cas_types::{Priority, Task, TaskType};
    let store = crate::store::open_task_store(cas_dir).ok()?;
    let id = store.generate_id().ok()?;
    let error = hold.signature.first_error.as_deref().unwrap_or("same failing tests");
    let mut task = Task::new(id, format!("Diagnose deterministic CI failure on {}: {}", hold.branch, error.chars().take(120).collect::<String>()));
    task.task_type = TaskType::Bug;
    task.priority = Priority::HIGH;
    task.origin_project = store.project_id().map(str::to_owned);
    task.external_ref = Some(format!("ci-deterministic:{}:{}", hold.branch, current.run_id));
    let mut held = hold.clone();
    held.diagnose_task = task.id.clone();
    task.description = format!(
        "Two consecutive failed runs on {} failed identically, so this is deterministic, not a flake. Rerunning or \
         merging more work will not change it; find the cause.\n\nSignature: {}\n\nRuns: {} at {} and {} at {}\n\n{}",
        hold.branch,
        hold.signature.describe(),
        previous.url, &previous.sha[..previous.sha.len().min(12)],
        current.url, &current.sha[..current.sha.len().min(12)],
        hold_terms(&held),
    );
    match store.create_atomic(&task, &[], None, Some("ci-deterministic")) {
        Ok(()) => Some(task.id),
        Err(error) => {
            tracing::warn!(%error, branch = %hold.branch, "deterministic-red diagnose task not filed");
            None
        }
    }
}

fn wake_supervisor(cas_dir: &Path, session_name: &str, hold: &Hold, previous: &FailedRun, current: &FailedRun) {
    let Ok(queue) = crate::store::open_prompt_queue_store(cas_dir) else { return };
    let key = format!("ci-deterministic:{}:{}", hold.branch, current.run_id);
    let body = format!(
        "DETERMINISTIC RED on {}: runs {} and {} failed with the same signature.\n{}\nDiagnose task: {}\n{}",
        hold.branch, previous.url, current.url, hold.signature.describe(), hold.diagnose_task, hold_terms(hold),
    );
    let summary = format!("DETERMINISTIC RED: {}", hold.branch);
    if let Err(error) = queue.enqueue_idempotent(
        &format!("lifecycle-wake:{key}"), "supervisor", &body, Some(session_name), Some(&summary),
        Some(NotificationPriority::High), &key, Some(&cas_store::QueueOrigin::Daemon),
    ) {
        tracing::warn!(%error, branch = %hold.branch, "deterministic-red wake not queued");
    }
}

/// The branch's hold while its diagnose task is open and carries no override.
/// No readable diagnose task means no way out, so the hold fails open. Only a
/// decision note the notes tool stamped as a live supervisor's overrides; the
/// note text itself anyone can write.
pub(crate) fn active_hold(cas_dir: &Path, branch: &str) -> Option<Hold> {
    let branch = normalize(branch);
    let hold = read_state(cas_dir).entries.into_iter().filter_map(|entry| entry.hold).find(|hold| hold.branch == branch)?;
    let task = crate::store::open_task_store(cas_dir).ok()?.get(&hold.diagnose_task).ok()?;
    let overridden = || {
        crate::mcp::tools::core::task::lifecycle::close_ops::ac_checklist::supervisor_decisions(cas_dir, &task.id)
            .iter()
            .flat_map(|note| note.lines())
            .any(|line| line.split_once(OVERRIDE_MARKER).is_some_and(|(_, reason)| !reason.trim().is_empty()))
    };
    let lifted = matches!(task.status, cas_types::TaskStatus::Closed | cas_types::TaskStatus::Cancelled) || overridden();
    (!lifted).then_some(hold)
}

/// Lift every hold that admitted `source_sha` as its fix, once that commit's
/// merge is published or its PR is seen merged.
pub(crate) fn release_fix(cas_dir: &Path, source_sha: &str) {
    let fixed = |hold: &Hold| hold.fixes.iter().any(|fix| fix == source_sha);
    if !read_state(cas_dir).entries.iter().filter_map(|entry| entry.hold.as_ref()).any(fixed) {
        return;
    }
    if let Err(error) = update_state(cas_dir, |state| {
        for entry in state.entries.iter_mut().filter(|entry| entry.hold.as_ref().is_some_and(fixed)) {
            entry.hold = None;
        }
    }) {
        tracing::warn!(%error, source_sha, "deterministic-red hold not released");
    }
}

/// G-179 for a factory merge of `source` into `target`. A delivery of the
/// diagnose task, or one whose diff touches a failing file, is the fix: its
/// source commit is admitted and returned, and lifts the hold only through
/// [`release_fix`] once its merge lands. CI or a later gate may still refuse it.
pub(crate) fn merge_admission(
    cas_dir: &Path,
    repo: &Path,
    target: &str,
    source: &str,
    task_id: Option<&str>,
) -> Result<Option<String>, String> {
    let Some(hold) = active_hold(cas_dir, target) else { return Ok(None) };
    let changed = git_output(repo, &["diff", "--name-only", &format!("{target}...{source}")]).unwrap_or_default();
    let touches = changed.lines().any(|path| {
        hold.signature.files.iter().any(|file| path == file || path.ends_with(&format!("/{file}")))
    });
    if touches || task_id.is_some_and(|id| !hold.diagnose_task.is_empty() && id == hold.diagnose_task) {
        let Some(sha) = git_output(repo, &["rev-parse", "--verify", "--quiet", &format!("{source}^{{commit}}")]) else {
            return Ok(None);
        };
        let recorded = update_state(cas_dir, |state| {
            if let Some(held) = state.entries.iter_mut().filter_map(|entry| entry.hold.as_mut()).find(|held| held.branch == hold.branch)
                && !held.fixes.contains(&sha)
            {
                held.fixes.push(sha.clone());
            }
        });
        if let Err(error) = recorded {
            tracing::warn!(%error, branch = %hold.branch, "deterministic-red fix not recorded; the hold lifts when the branch goes green");
        }
        return Ok(Some(sha));
    }
    // gate[G-179 merge-admission integrity]: Deterministic red holds merges, pushes and reruns into its branch
    Err(crate::gates::tag("G-179", format!(
        "DETERMINISTIC RED HOLD: {} failed the same way on consecutive runs {} ({}). This delivery touches no \
         failing file, so merging it cannot turn the branch green.\n{}",
        hold.branch, hold.run_ids.iter().map(u64::to_string).collect::<Vec<_>>().join(", "),
        hold.signature.describe(), hold_terms(&hold),
    )))
}

/// Git's trimmed output in `dir`, `None` when it fails or prints nothing.
fn git_output(dir: &Path, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new("git").current_dir(dir).args(args).output().ok()?;
    let out = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (output.status.success() && !out.is_empty()).then_some(out)
}

/// What a `git push` run from `cwd` writes, resolved as Git resolves it
/// (builtin/push.c): each refspec's destination (`HEAD` is the current branch,
/// `:` every branch, a typed branch name mapped through the remote's `push`
/// refspecs); `--tags` alone selects no branch; with none, the remote's
/// `mirror` or `push` configuration, else `push.default`; every local branch
/// for `--all`/`--mirror`. A pattern destination such as `refs/heads/*` is
/// kept whole for [`writes`]. `None` when `args` are not a push; a destination
/// Git cannot resolve is left out.
fn push_destinations(cwd: &Path, args: &[&str]) -> Option<Vec<String>> {
    // Git's own options come before its subcommand; some take a value.
    let mut index = 0;
    while let Some(word) = args.get(index).filter(|word| word.starts_with('-')) {
        index += if matches!(*word, "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace" | "--config-env") { 2 } else { 1 };
    }
    if args.get(index) != Some(&"push") {
        return None;
    }
    let git = |query: &[&str]| git_output(cwd, &[&args[..index], query].concat());
    let config = |key: &str| git(&["config", "--get", key]);
    let current = || git(&["symbolic-ref", "--short", "HEAD"]);
    let branches = || -> Vec<String> {
        let refs = git(&["for-each-ref", "--format=%(refname)", "refs/heads"]).unwrap_or_default();
        refs.lines().map(|branch| normalize(branch).to_string()).collect()
    };
    let mut positional = Vec::new();
    let mut repo = None;
    let mut tags = false;
    let mut words = args[index + 1..].iter().copied();
    while let Some(word) = words.next() {
        match word {
            "--all" | "--branches" | "--mirror" => return Some(branches()),
            "--repo" => repo = words.next(),
            "--tags" => tags = true,
            "-o" | "--push-option" | "--receive-pack" | "--exec" => { words.next(); }
            "--" => positional.extend(words.by_ref()),
            _ if word.starts_with("--repo=") => repo = word.strip_prefix("--repo="),
            _ if word.starts_with('-') => {}
            _ => positional.push(word),
        }
    }
    // Git takes the first positional word as the repository even after
    // `--repo`, so only the rest are refspecs.
    let remote = positional.first().copied().or(repo).map(str::to_string).or_else(|| {
        let branch = current();
        let key = |name: &str| branch.as_ref().map(|branch| format!("branch.{branch}.{name}"));
        [key("pushRemote"), Some("remote.pushDefault".to_string()), key("remote")]
            .iter()
            .flatten()
            .find_map(|key| config(key.as_str()))
    }).unwrap_or_else(|| "origin".to_string());
    if git(&["config", "--type=bool", "--get", format!("remote.{remote}.mirror").as_str()]).as_deref() == Some("true") {
        return Some(branches());
    }
    let push_config = git(&["config", "--get-all", format!("remote.{remote}.push").as_str()]).unwrap_or_default();
    let configured: Vec<&str> = push_config.lines().collect();
    let push_default = config("push.default").unwrap_or_default();
    let upstream = |branch: &str| {
        matches!(push_default.as_str(), "upstream" | "tracking")
            .then(|| config(format!("branch.{branch}.merge").as_str()))
            .flatten()
    };
    let typed = positional.get(1..).unwrap_or_default();
    let refspecs: Vec<String> = if !typed.is_empty() {
        typed.iter().map(|spec| {
            let branch = spec.trim_start_matches('+');
            let branch = branch.strip_prefix("refs/heads/").unwrap_or(branch);
            let full = format!("refs/heads/{branch}");
            if spec.contains(':') || git(&["rev-parse", "--verify", "--quiet", full.as_str()]).is_none() {
                return spec.to_string();
            }
            let mapped = configured.iter().find_map(|refspec| map_ref(refspec, &full)).or_else(|| upstream(branch));
            mapped.map_or_else(|| spec.to_string(), |destination| format!("{spec}:{destination}"))
        }).collect()
    } else if tags {
        Vec::new()
    } else if !configured.is_empty() {
        configured.iter().map(|spec| spec.to_string()).collect()
    } else {
        match push_default.as_str() {
            "nothing" => Vec::new(),
            "matching" => vec![":".to_string()],
            _ => current().map(|branch| upstream(&branch).unwrap_or(branch)).into_iter().collect(),
        }
    };
    Some(refspecs.iter().flat_map(|spec| {
        let spec = spec.trim_start_matches('+');
        let (source, destination) = spec.rsplit_once(':').unwrap_or((spec, ""));
        let destination = if destination.is_empty() { source } else { destination };
        match destination {
            "" => branches(),
            "HEAD" | "@" => current().into_iter().collect(),
            pattern if pattern.contains('*') => vec![pattern.to_string()],
            branch => vec![normalize(branch).to_string()],
        }
    }).collect())
}

/// Where a configured push refspec sends the local ref `full`
/// (remote.c query_refspecs): an exact source, or a pattern source.
fn map_ref(refspec: &str, full: &str) -> Option<String> {
    let (source, destination) = refspec.trim_start_matches('+').split_once(':')?;
    match source.split_once('*') {
        Some((prefix, suffix)) => Some(destination.replacen('*', full.strip_prefix(prefix)?.strip_suffix(suffix)?, 1)),
        None => (source == full).then(|| destination.to_string()),
    }
}

/// Whether a pushed destination writes `branch`: the branch itself, or a
/// pattern that covers its full ref name.
fn writes(destination: &str, branch: &str) -> bool {
    let Some((prefix, suffix)) = destination.split_once('*') else { return destination == branch };
    let full = format!("refs/heads/{branch}");
    full.len() >= prefix.len() + suffix.len() && full.starts_with(prefix) && full.ends_with(suffix)
}

/// G-179 for a shell `git push` into a held branch or `gh run rerun` of a held
/// run. `cwd` is the shell's directory; a `cd <dir>` before the push moves it.
pub(crate) fn shell_refusal(cas_dir: &Path, cwd: &Path, invocations: &[(String, Vec<String>)]) -> Option<String> {
    let state = read_state(cas_dir);
    let holds: Vec<&Hold> = state.entries.iter().filter_map(|entry| entry.hold.as_ref()).collect();
    if holds.is_empty() {
        return None;
    }
    let mut cwd = PathBuf::from(cwd);
    for (name, args) in invocations {
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        if let ("cd", [dir]) = (name.as_str(), words.as_slice()) {
            cwd = cwd.join(dir);
            continue;
        }
        let pushed = if name == "git" { push_destinations(&cwd, &words) } else { None };
        let hit = holds.iter().find(|hold| match (name.as_str(), words.as_slice()) {
            ("git", _) => pushed.iter().flatten().any(|destination| writes(destination, &hold.branch)),
            ("gh", ["run", "rerun", rest @ ..]) => {
                rest.iter().any(|word| word.parse::<u64>().is_ok_and(|id| hold.run_ids.contains(&id)))
            }
            _ => false,
        });
        if let Some(hold) = hit
            && let Some(active) = active_hold(cas_dir, &hold.branch)
        {
            return Some(crate::gates::tag("G-179", format!(
                "DETERMINISTIC RED HOLD: {} failed the same way on consecutive runs ({}). Another push or rerun \
                 will fail the same way.\n{}",
                active.branch, active.signature.describe(), hold_terms(&active),
            )));
        }
    }
    None
}

#[cfg(test)]
#[path = "deterministic_red_tests.rs"]
mod tests;
