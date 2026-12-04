//! cas-a047: replays the pulse-card incident's PR-gate logs (runs 47416508714
//! and 47428859503, trimmed) through the daemon's observation, the merge
//! admission check and the shell guard.
use super::*;
use crate::ui::factory::daemon::runtime::ci_watch::{CiWatchError, DeliveryPullRequest, MergeQueuePullRequest};
use std::collections::HashMap;
use std::path::PathBuf;

const FIRST: &str = include_str!("../tests/fixtures/ci_deterministic/pr-gate-47416508714.log");
const LATER: &str = include_str!("../tests/fixtures/ci_deterministic/pr-gate-47428859503.log");
const BRANCH: &str = "epic/epic-agency-mode-roster-opportunities-brief-assess-cas-e1da";

struct Logs(HashMap<u64, String>);

impl CiTransport for Logs {
    fn completed_runs(&self) -> Result<Vec<CiRun>, CiWatchError> {
        Ok(Vec::new())
    }
    fn failing_job(&self, _run_id: u64) -> Result<Option<String>, CiWatchError> {
        Ok(None)
    }
    fn failed_log(&self, run_id: u64) -> Result<Option<String>, CiWatchError> {
        Ok(self.0.get(&run_id).cloned())
    }
    fn merge_queue_pull_requests(&self) -> Result<Vec<MergeQueuePullRequest>, CiWatchError> {
        Ok(Vec::new())
    }
    fn delivery_pull_requests(&self, _branch: &str) -> Result<Vec<DeliveryPullRequest>, CiWatchError> {
        Ok(Vec::new())
    }
}

fn red(id: u64) -> CiRun {
    serde_json::from_value(serde_json::json!({
        "id": id, "name": "PR gate", "head_branch": BRANCH, "head_sha": format!("{id:0>40}"),
        "html_url": format!("https://github.test/runs/{id}"), "status": "completed",
        "conclusion": "failure", "event": "pull_request",
    }))
    .unwrap()
}

fn project() -> (tempfile::TempDir, PathBuf) {
    let project = tempfile::tempdir().unwrap();
    let root = crate::store::init_cas_dir(project.path()).unwrap();
    crate::store::open_task_store(&root).unwrap().init().unwrap();
    (project, root)
}

/// Observe each run as one poll's `ci_completed` wake would deliver it.
fn observe_runs(root: &Path, logs: &[(u64, &str)]) {
    let transport = Logs(logs.iter().map(|(id, log)| (*id, log.to_string())).collect());
    for (id, _) in logs {
        observe(root, "factory-session", &transport, [&red(*id)]);
    }
}

fn diagnose_tasks(root: &Path) -> Vec<cas_types::Task> {
    let tasks = crate::store::open_task_store(root).unwrap().list(None).unwrap();
    tasks.into_iter().filter(|task| task.external_ref.as_deref().is_some_and(|r| r.starts_with("ci-deterministic:"))).collect()
}

fn supervisor_wakes(root: &Path) -> usize {
    let rows = crate::store::open_prompt_queue_store(root).unwrap().peek_all(50).unwrap();
    rows.iter().filter(|row| row.target == "supervisor" && row.source.starts_with("lifecycle-wake:ci-deterministic:")).count()
}

/// The hook's parsed shell invocations: the command name, then its words.
fn invocations(command: &str) -> Vec<(String, Vec<String>)> {
    let mut words = command.split_whitespace().map(str::to_string);
    vec![(words.next().unwrap(), words.collect())]
}

fn git(repo: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .current_dir(repo)
        .args(["-c", "user.name=cas", "-c", "user.email=cas@test.invalid", "-c", "commit.gpgsign=false"])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "{args:?}");
}

/// A delivery branch off the held branch that changes one file.
fn delivery(repo: &Path, name: &str, path: &str) {
    git(repo, &["checkout", "-q", "-b", name, BRANCH]);
    let file = repo.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, name).unwrap();
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-qm", name]);
    git(repo, &["checkout", "-q", BRANCH]);
}

#[test]
fn identical_consecutive_red_runs_hold_the_branch_until_a_touching_fix_lands() {
    let (_project, root) = project();
    // A repo of its own: `git add -A` in the project dir would commit `.cas`,
    // and checking the held branch back out would delete the store.
    let checkout = tempfile::tempdir().unwrap();
    let repo = checkout.path();
    git(repo, &["init", "-q", "-b", BRANCH]);
    git(repo, &["commit", "-q", "--allow-empty", "-m", "base"]);
    delivery(repo, "unrelated", "apps/backend/src/agency/agency.service.ts");
    delivery(repo, "fix", "apps/backend/src/ax/ax.integration.spec.ts");

    observe_runs(&root, &[(47416508714, FIRST)]);
    assert!(active_hold(&root, BRANCH).is_none());

    // The same run seen again, then two more identical reds: one task, one wake.
    observe_runs(&root, &[(47425740975, LATER), (47425740975, LATER), (47428859503, LATER)]);
    let hold = active_hold(&root, BRANCH).unwrap();
    assert_eq!(hold.signature, Signature {
        files: vec![
            "src/ask-pulse/adapt/ask-pulse-adapt.integration.spec.ts".into(),
            "src/ask-pulse/brand-ask.integration.spec.ts".into(),
            "src/ax/ax.integration.spec.ts".into(),
        ],
        first_error: Some(ci_watch::log_text(FIRST.lines().nth(7).unwrap()).trim().to_string()),
    });
    assert_eq!(hold.run_ids, [47416508714, 47425740975, 47428859503]);
    let tasks = diagnose_tasks(&root);
    assert_eq!(tasks.iter().map(|task| task.id.as_str()).collect::<Vec<_>>(), [hold.diagnose_task.as_str()]);
    assert_eq!(supervisor_wakes(&root), 1);

    let codes = |refusal: Option<String>| refusal.map(|text| crate::gates::codes_in(&text)).unwrap_or_default();
    let push = format!("git push -q origin HEAD:{BRANCH}");
    assert_eq!(codes(shell_refusal(&root, &invocations(&push))), ["G-179"]);
    assert_eq!(codes(shell_refusal(&root, &invocations("gh run rerun 47428859503 --failed"))), ["G-179"]);
    assert_eq!(shell_refusal(&root, &invocations("git push origin factory/quiet-heron-97")), None);
    assert_eq!(codes(merge_refusal(&root, repo, BRANCH, "unrelated", Some("cas-other"))), ["G-179"]);

    assert_eq!(merge_refusal(&root, repo, BRANCH, "fix", Some("cas-other")), None);
    assert!(active_hold(&root, BRANCH).is_none());
    assert_eq!(merge_refusal(&root, repo, BRANCH, "unrelated", Some("cas-other")), None);
}

#[test]
fn consecutive_red_runs_with_different_failures_do_not_hold() {
    let (_project, root) = project();
    let different = LATER.replace("already exists", "does not exist");

    observe_runs(&root, &[(47416508714, FIRST), (47425740975, different.as_str())]);

    assert!(active_hold(&root, BRANCH).is_none());
    assert!(diagnose_tasks(&root).is_empty());
    assert_eq!(supervisor_wakes(&root), 0);
}

#[test]
fn supervisor_override_note_with_a_reason_lifts_the_hold() {
    let (project, root) = project();
    observe_runs(&root, &[(47416508714, FIRST), (47425740975, LATER)]);
    let hold = active_hold(&root, BRANCH).unwrap();
    let merge = || merge_refusal(&root, project.path(), BRANCH, "unrelated", Some("cas-other"));
    let rerun = invocations("gh run rerun 47425740975");
    assert!(merge().is_some());

    let store = crate::store::open_task_store(&root).unwrap();
    let mut task = store.get(&hold.diagnose_task).unwrap();
    task.notes = OVERRIDE_MARKER.to_string();
    store.update(&task).unwrap();
    assert!(merge().is_some());

    task.notes = format!("{OVERRIDE_MARKER} fixture fix is in review; land the migration now");
    store.update(&task).unwrap();
    assert_eq!(merge(), None);
    assert_eq!(shell_refusal(&root, &rerun), None);
}
