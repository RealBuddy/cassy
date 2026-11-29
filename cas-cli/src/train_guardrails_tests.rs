//! cas-dcc9, cas-d9d3c: a batch drop keeps the rest of the train, a revert
//! conflict changes nothing and names its files, the second ejection goes to
//! the operator; one cut notice per train state, naming the project's command.
use super::*;
use crate::store::{open_agent_store, open_supervisor_queue_store, open_task_store};
use crate::test_support::TestEnvGuard;
use cas_types::{Agent, AgentRole, Dependency, DependencyType, TaskType};
use std::sync::Mutex;

const EPIC: &str = "cas-tr00";
const TRAIN: &str = "epic/release-train-cas-tr00";

fn run(repo: &Path, args: &[&str]) -> String {
    git(repo, args).unwrap()
}

#[derive(Default)]
struct FakeQueue(Mutex<Vec<u64>>);

impl TrainQueue for FakeQueue {
    fn open_pr(&self, branch: &str) -> Result<Option<u64>> {
        Ok((branch == TRAIN).then_some(42))
    }
    fn enqueue(&self, pr: u64) -> Result<()> {
        self.0.lock().unwrap().push(pr);
        Ok(())
    }
}

/// A train epic with `children` (id, status); returns the Cassy dir.
fn train(repo: &Path, children: &[(&str, TaskStatus)]) -> PathBuf {
    let cas_dir = crate::store::init_cas_dir(repo).unwrap();
    let tasks = open_task_store(&cas_dir).unwrap();
    let agents = open_agent_store(&cas_dir).unwrap();
    let mut supervisor = Agent::new_with_role("sup-id".into(), "supervisor".into(), AgentRole::Supervisor);
    supervisor.factory_session = Some("factory-session".into());
    agents.register(&supervisor).unwrap();
    let mut epic = Task::new(EPIC.into(), "Release train vNEXT".into());
    epic.task_type = TaskType::Epic;
    epic.labels = vec![crate::mcp::tools::core::task::release_train::RELEASE_TRAIN_LABEL.into()];
    epic.branch = Some(TRAIN.into());
    epic.epic_verification_owner = Some("sup-id".into());
    tasks.add(&epic).unwrap();
    for (id, status) in children {
        let worker = format!("worker-{id}");
        agents.register(&Agent::new_with_role(format!("{worker}-id"), worker.clone(), AgentRole::Worker)).unwrap();
        let mut task = Task::new((*id).into(), format!("fix {id}"));
        task.status = *status;
        task.assignee = Some(worker);
        tasks.add(&task).unwrap();
        tasks.add_dependency(&Dependency::new((*id).into(), EPIC.into(), DependencyType::ParentChild)).unwrap();
    }
    cas_dir
}

/// Merge `factory/<id>`, which writes `<id>.txt` and each of `also`, into the
/// train and record it.
fn merge_child(repo: &Path, cas_dir: &Path, id: &str, also: &[&str]) {
    let branch = format!("factory/{id}");
    run(repo, &["checkout", "-q", "-b", &branch, TRAIN]);
    for file in std::iter::once(format!("{id}.txt")).chain(also.iter().map(|f| f.to_string())) {
        std::fs::write(repo.join(file), id).unwrap();
    }
    run(repo, &["add", "."]);
    run(repo, &["commit", "-q", "-m", id]);
    let source = run(repo, &["rev-parse", "HEAD"]);
    run(repo, &["checkout", "-q", TRAIN]);
    run(repo, &["merge", "-q", "--no-ff", "-m", &format!("merge {id}"), &branch]);
    let merge = run(repo, &["rev-parse", "HEAD"]);
    cas_store::record_observed_delivery_merge(cas_dir, id, &branch, TRAIN, &source, &merge, "sup-id").unwrap();
}

fn repo_with_origin() -> (tempfile::TempDir, tempfile::TempDir) {
    let origin = tempfile::tempdir().unwrap();
    run(origin.path(), &["init", "-q", "--bare"]);
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    run(repo, &["init", "-q", "-b", "main"]);
    run(repo, &["config", "user.name", "CAS Test"]);
    run(repo, &["config", "user.email", "cas@example.test"]);
    std::fs::write(repo.join(".gitignore"), ".cas/\n").unwrap();
    run(repo, &["add", "."]);
    run(repo, &["commit", "-q", "-m", "seed"]);
    run(repo, &["remote", "add", "origin", origin.path().to_str().unwrap()]);
    run(repo, &["checkout", "-q", "-b", TRAIN]);
    (dir, origin)
}

#[tokio::test]
async fn batch_drop_reverts_the_bad_children_once_and_a_conflict_changes_nothing_cas_d9d3c() {
    let mut env = TestEnvGuard::temp_home();
    let (dir, _origin) = repo_with_origin();
    let repo = dir.path();
    let children = [("cas-a", TaskStatus::Closed), ("cas-b", TaskStatus::Closed), ("cas-c", TaskStatus::Closed)];
    let cas_dir = train(repo, &children);
    merge_child(repo, &cas_dir, "cas-a", &[]);
    merge_child(repo, &cas_dir, "cas-b", &[]);
    // cas-c also rewrites cas-b's file, so reverting cas-b alone conflicts.
    merge_child(repo, &cas_dir, "cas-c", &["cas-b.txt"]);
    // The supervisor's shared checkout stays on main; the train is a branch.
    run(repo, &["checkout", "-q", "main"]);
    run(repo, &["push", "-q", "origin", TRAIN]);
    let before = run(repo, &["rev-parse", TRAIN]);
    env.set("CAS_ROOT", &cas_dir);
    env.set("CAS_AGENT_ROLE", "supervisor");
    let core = CasCore::with_daemon(cas_dir.clone(), None, None);
    core.set_agent_id_for_testing("sup-id".into());
    let queue = FakeQueue::default();
    let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();

    let error = drop_children(&core, &ids(&["cas-a", "cas-b"]), "merge_group: suite failed", &queue).await.unwrap_err();
    let error = format!("{error:#}");

    assert_eq!(run(repo, &["rev-parse", TRAIN]), before);
    assert!(queue.0.lock().unwrap().is_empty());

    let receipt = drop_children(&core, &ids(&["cas-b", "cas-c", "cas-b"]), "merge_group: suite failed", &queue).await.unwrap();

    let files = run(repo, &["ls-tree", "--name-only", TRAIN]);
    assert!(files.contains("cas-a.txt") && !files.contains("cas-b.txt") && !files.contains("cas-c.txt"), "{files}");
    assert!(is_ancestor(repo, &before, TRAIN), "revert commits, never a history rewrite");
    assert_eq!(receipt.dropped.len(), 2);
    let tip = run(repo, &["rev-parse", TRAIN]);
    assert_eq!(run(repo, &["ls-remote", "origin", TRAIN]).split_whitespace().next(), Some(tip.as_str()));
    let tasks = open_task_store(&cas_dir).unwrap();
    let sq = open_supervisor_queue_store(&cas_dir).unwrap();
    for dropped in &receipt.dropped {
        let task = tasks.get(&dropped.task_id).unwrap();
        let worker = format!("worker-{}", dropped.task_id);
        assert_eq!((task.status, task.assignee.as_deref()), (TaskStatus::Open, Some(worker.as_str())));
        assert!(task.notes.contains(&format!("git revert {}", dropped.revert)), "{}", task.notes);
        assert_eq!(sq.peek(&format!("{worker}-id"), 10).unwrap().len(), 1, "each worker gets the failure");
    }
    assert_eq!(tasks.get("cas-a").unwrap().status, TaskStatus::Closed);
    assert_eq!(*queue.0.lock().unwrap(), vec![42], "one re-enqueue for the batch");

    // The re-enqueue was the train's one repair cycle (rule-176(5)).
    let error = drop_children(&core, &ids(&["cas-a"]), "ejected again", &queue).await.unwrap_err().to_string();
    assert!(error.contains("P0") && error.contains("rule-176(5)"), "{error}");
    assert_eq!(run(repo, &["rev-parse", TRAIN]), tip, "nothing reverted");
    assert_eq!(*queue.0.lock().unwrap(), vec![42]);
    assert_eq!(sq.peek("operator", 10).unwrap().len(), 1);
}

/// The receipt `train_ci::observe` records for the train's current tip.
fn tip_receipt(repo: &Path, cas_dir: &Path, outcome: &str) {
    let dir = crate::train_ci::directory(cas_dir, EPIC).unwrap();
    std::fs::create_dir_all(&dir).unwrap();
    let state = serde_json::json!({"branch": TRAIN, "head": run(repo, &["rev-parse", TRAIN]), "outcome": outcome});
    std::fs::write(dir.join("state.json"), state.to_string()).unwrap();
}

/// GH #1635: no notice asks for a cut without a green verdict at the tip.
/// cas-0fc56: an unfrozen train has no train suite, so its notice asks for
/// the freeze that starts one; once frozen, only green at the current tip notifies.
#[test]
fn frozen_train_cut_notice_waits_for_green_at_its_tip_gh_1635() {
    let _env = TestEnvGuard::temp_home();
    let (dir, _origin) = repo_with_origin();
    let repo = dir.path();
    let cas_dir = train(repo, &[("cas-a", TaskStatus::Closed), ("cas-b", TaskStatus::InProgress)]);
    merge_child(repo, &cas_dir, "cas-a", &[]);
    let sq = open_supervisor_queue_store(&cas_dir).unwrap();
    let notices = || sq.peek("sup-id", 10).unwrap().len();
    let none = BTreeSet::new();
    let late = Utc::now() + chrono::Duration::hours(3);

    notify_train_cuts(&cas_dir, &none, late).unwrap();
    assert_eq!(notices(), 1, "unfrozen: the max-age notice asks for the freeze");
    crate::mcp::tools::core::workflow::release_freeze::freeze(&cas_dir, EPIC, "operator", None).unwrap();
    notify_train_cuts(&cas_dir, &none, late).unwrap();
    assert_eq!(notices(), 1, "frozen, no verdict yet: no cut notice");
    tip_receipt(repo, &cas_dir, "FAIL");
    notify_train_cuts(&cas_dir, &none, late).unwrap();
    assert_eq!(notices(), 1, "red tip: no cut notice");

    tip_receipt(repo, &cas_dir, "PASS");
    merge_child(repo, &cas_dir, "cas-c", &[]);
    notify_train_cuts(&cas_dir, &none, late).unwrap();
    assert_eq!(notices(), 1, "green at an older tip does not count");

    tip_receipt(repo, &cas_dir, "PASS");
    notify_train_cuts(&cas_dir, &none, late).unwrap();
    assert_eq!(notices(), 2, "green at the current frozen tip notifies");

    // The max-age notice is per tip, not per train: a changed tip that goes green notifies again.
    merge_child(repo, &cas_dir, "cas-d", &[]);
    tip_receipt(repo, &cas_dir, "PASS");
    for _ in 0..2 {
        notify_train_cuts(&cas_dir, &none, late).unwrap();
    }
    assert_eq!(notices(), 3, "a new green tip notifies once more");
}

#[test]
fn readiness_emitters_share_one_queue_wake_per_tip_and_child_state_cas_8a6c() {
    let mut env = TestEnvGuard::temp_home();
    env.set("CAS_FACTORY_SESSION", "factory-session");
    let (dir, _origin) = repo_with_origin();
    let repo = dir.path();
    let cas_dir = train(repo, &[("cas-a", TaskStatus::Closed), ("cas-b", TaskStatus::Open)]);
    std::fs::write(cas_dir.join("config.toml"), "[release]\nauto_cut_max_per_day=0\n").unwrap();
    merge_child(repo, &cas_dir, "cas-a", &[]);
    let tasks = open_task_store(&cas_dir).unwrap();
    let queue = crate::store::open_prompt_queue_store(&cas_dir).unwrap();
    let notices = open_supervisor_queue_store(&cas_dir).unwrap();
    let observer = tempfile::tempdir().unwrap();
    let script = observer.path().join("train-ci.py");
    std::fs::write(&script, include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../scripts/train-ci.py"))).unwrap();
    let forge = observer.path().join("forge.py");
    std::fs::write(&forge, r#"import json, subprocess, sys
args = sys.argv[1:]
if args[:2] == ['repo', 'view']:
    print('fixture/repo')
elif args[0] == 'api':
    endpoint = next(arg for arg in args if arg.startswith('repos/'))
    if endpoint.endswith('/runs'):
        def git(*args):
            return subprocess.check_output(['git', *args], text=True).strip()
        print(json.dumps({'workflow_runs': [{'id': 101, 'run_attempt': 1,
            'head_sha': git('rev-parse', 'HEAD'), 'head_branch': git('branch', '--show-current'),
            'event': 'workflow_dispatch', 'status': 'completed', 'conclusion': 'success'}]}))
    elif endpoint.endswith('/jobs'):
        print(json.dumps({'jobs': [{'name': 'Full-set gate', 'conclusion': 'success'}]}))
    else:
        raise ValueError(args)
else:
    raise ValueError(args)
"#).unwrap();
    let gh = observer.path().join("gh");
    crate::test_paths::warm_stub(&gh, "#!/bin/sh\nexec python3 \"$TRAIN_OBSERVER_FORGE\" \"$@\"\n");
    let collect_and_observe = r#"import contextlib, io, json, os, pathlib, runpy, sys, zipfile
from types import SimpleNamespace
script, repo, out, gh = sys.argv[1:]
repo, out = pathlib.Path(repo), pathlib.Path(out)
ci = runpy.run_path(script)
head = ci['git'](repo, 'rev-parse', 'HEAD')
branch = ci['git'](repo, 'branch', '--show-current')
out = out / head
evidence = out / '101-1'
os.environ.update(GITHUB_SHA=head, GITHUB_REF_NAME=branch, GITHUB_RUN_ID='101',
                  GITHUB_RUN_ATTEMPT='1', GITHUB_REPOSITORY='fixture/repo')
with contextlib.redirect_stdout(io.StringIO()):
    ci['full_collect'](SimpleNamespace(repo=repo, evidence=evidence,
        jobs_json=json.dumps({job: {'result': 'success'} for job in ci['REQUIRED_JOBS']}),
        main_baseline='main', started_at='2026-01-01T00:00:00Z',
        gate_status='success', publication_status='success'))
with zipfile.ZipFile(evidence / 'complete-workflow-logs.zip', 'w') as logs:
    logs.writestr('full-set.log', 'fixture workflow completed')
sys.argv = [script, 'observe', '--repo', str(repo), '--branch', branch,
            '--head', head, '--out', str(out), '--gh', gh]
ci['main']()
"#;
    let now = Utc::now();
    let poll = |minute| {
        let epic = tasks.get(EPIC).unwrap();
        let output = Command::new("python3").args(["-c", collect_and_observe])
            .arg(&script).arg(repo).arg(observer.path().join("observations")).arg(&gh)
            .env("TRAIN_OBSERVER_FORGE", &forge).current_dir(repo).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let state: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(state["outcome"], "PASS");
        crate::train_ci::notify(&cas_dir, &epic, None, &state).unwrap();
        notify_train_cuts(&cas_dir, &BTreeSet::new(), now + chrono::Duration::minutes(minute)).unwrap();
        crate::ui::factory::daemon::runtime::progress_watchdog::sweep(
            &cas_dir, "factory-session", now + chrono::Duration::minutes(minute));
    };
    for minute in 0..12 {
        tasks.append_note(EPIC, &format!("poll {minute}")).unwrap();
        tasks.append_note("cas-a", &format!("poll {minute}")).unwrap();
        poll(minute);
        let rows = queue.peek_all(50).unwrap();
        assert_eq!(rows.len(), 1, "minute {minute}: {rows:?}");
        assert_eq!(rows[0].target, "supervisor");
        assert_eq!(rows[0].factory_session.as_deref(), Some("factory-session"));
        let pending = notices.peek("sup-id", 50).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(serde_json::from_str::<serde_json::Value>(&pending[0].payload).unwrap()["kind"], "release_cut_ready");
    }

    run(repo, &["commit", "-qm", "new train tip", "--allow-empty"]);
    notify_train_cuts(&cas_dir, &BTreeSet::new(), now + chrono::Duration::minutes(12)).unwrap();
    assert_eq!(queue.peek_all(50).unwrap().len(), 2);
    poll(12);
    poll(13);
    assert_eq!(queue.peek_all(50).unwrap().len(), 2);
    let mut child = tasks.get("cas-b").unwrap();
    child.status = TaskStatus::Cancelled;
    tasks.update(&child).unwrap();
    crate::ui::factory::daemon::runtime::progress_watchdog::sweep(
        &cas_dir, "factory-session", now + chrono::Duration::minutes(14));
    assert_eq!(queue.peek_all(50).unwrap().len(), 3);
    poll(14);
    poll(15);
    assert_eq!(queue.peek_all(50).unwrap().len(), 3);

    for minute in [59, 60, 104, 105] { poll(minute); }
    let rows = queue.peek_all(50).unwrap();
    let kinds: Vec<_> = notices.peek("sup-id", 50).unwrap().iter()
        .map(|row| serde_json::from_str::<serde_json::Value>(&row.payload).unwrap()["kind"].clone()).collect();
    assert_eq!(kinds.iter().filter(|kind| *kind == "release_cut_ready").count(), 3, "{kinds:?}");
    assert_eq!(kinds.iter().filter(|kind| *kind == "progress_stalled").count(), 2, "{kinds:?}");
    assert_eq!(rows.iter().filter(|row| row.target == "supervisor").count(), 5, "{rows:?}");
    assert_eq!(rows.iter().filter(|row| row.target == "operator").count(), 1, "{rows:?}");
}

#[test]
fn cut_notice_is_sent_once_per_state_and_names_the_project_release_command_cas_d9d3c() {
    let _env = TestEnvGuard::temp_home();
    let (dir, _origin) = repo_with_origin();
    let repo = dir.path();
    let cas_dir = train(repo, &[("cas-a", TaskStatus::Closed), ("cas-b", TaskStatus::InProgress)]);
    merge_child(repo, &cas_dir, "cas-a", &[]);
    tip_receipt(repo, &cas_dir, "PASS");
    std::fs::create_dir_all(repo.join("scripts")).unwrap();
    std::fs::write(repo.join("scripts/release.sh"), "#!/bin/sh\n").unwrap();
    let sq = open_supervisor_queue_store(&cas_dir).unwrap();
    let notices = || sq.peek("sup-id", 10).unwrap();
    let none = BTreeSet::new();
    let now = Utc::now();

    notify_train_cuts(&cas_dir, &none, now).unwrap();
    assert!(notices().is_empty(), "a child in progress on a young train waits");
    let later = now + chrono::Duration::hours(3);
    for _ in 0..2 {
        notify_train_cuts(&cas_dir, &none, later).unwrap();
    }
    assert_eq!(notices().len(), 1, "one max-age notice");

    assert!(notices()[0].payload.contains("run `scripts/release.sh`"), "the repository's own script by default");
    let notice = notices()[0].payload.to_lowercase();

    // A project that releases by promotion names its own command.
    let mut config = crate::config::Config::load(&cas_dir).unwrap();
    config.set("factory.release_command", "scripts/promote.sh staging main").unwrap();
    config.save(&cas_dir).unwrap();

    let tasks = open_task_store(&cas_dir).unwrap();
    let mut b = tasks.get("cas-b").unwrap();
    b.status = TaskStatus::Closed;
    tasks.update(&b).unwrap();
    notify_train_cuts(&cas_dir, &BTreeSet::from([TRAIN.to_string()]), now).unwrap();
    assert_eq!(notices().len(), 1, "a train in the merge queue is already being cut");
    for _ in 0..2 {
        notify_train_cuts(&cas_dir, &none, now).unwrap();
    }
    assert_eq!(notices().len(), 2, "one ready notice");
    assert!(notices()[1].payload.contains(&format!("on {TRAIN}, run `scripts/promote.sh staging main`")), "{}", notices()[1].payload);
    let prompts = crate::store::open_prompt_queue_store(&cas_dir).unwrap().peek_all(10).unwrap();
    assert_eq!(prompts.len(), 2);
    assert!(
        prompts.iter().all(|p| p.target == "supervisor" && crate::supervisor_notices::is_action_envelope(&p.prompt)),
        "cut notices wake an idle supervisor: {prompts:?}"
    );
}

/// GH #1826: the cut notice counted only closed children, so six of eighteen
/// merged deliveries. A merged delivery awaiting its verdict counts; a
/// dropped, reopened one does not until it merges again.
#[test]
fn admitted_merges_count_merged_deliveries_awaiting_their_verdict_gh_1826() {
    let _env = TestEnvGuard::temp_home();
    let (dir, _origin) = repo_with_origin();
    let repo = dir.path();
    let children = [("cas-a", TaskStatus::Closed), ("cas-b", TaskStatus::AwaitingMerge), ("cas-c", TaskStatus::Open)];
    let cas_dir = train(repo, &children);
    let tasks = open_task_store(&cas_dir).unwrap();
    for (id, _) in children {
        merge_child(repo, &cas_dir, id, &[]);
    }
    let mut parked = tasks.get("cas-b").unwrap();
    parked.deliverables.factory_branch_anchor = Some(run(repo, &["rev-parse", "factory/cas-b"]));
    tasks.update(&parked).unwrap();

    let ids: Vec<_> = admitted_merges(&cas_dir, tasks.as_ref(), TRAIN).unwrap().into_iter().map(|m| m.task_id).collect();
    assert_eq!(ids, ["cas-a", "cas-b"]);
}
