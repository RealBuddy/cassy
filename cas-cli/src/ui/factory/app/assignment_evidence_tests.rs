use super::*;
use cas_store::{AgentStore, ReminderStore, TaskStore};
use cas_types::{Agent, Dependency, DependencyType, Task, TaskStatus, TaskType};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn active_ready_epic(stores: &DirectorStores, task_id: &str) {
    let mut epic = Task::new("cas-active".into(), "Active work".into());
    epic.task_type = TaskType::Epic;
    epic.status = TaskStatus::InProgress;
    stores.task_store.add(&epic).unwrap();
    stores.task_store.add_dependency(&Dependency::new(
        task_id.into(), epic.id, DependencyType::ParentChild,
    )).unwrap();
}

#[test]
fn stall_and_task_ready_share_total_without_contained_delivery_cas_cc6b() {
    let _env = crate::test_support::TestEnvGuard::temp_home();
    let project = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git").current_dir(project.path()).args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    };
    git(&["init", "-b", "main"]);
    git(&["config", "user.name", "Fixture"]);
    git(&["config", "user.email", "fixture@example.test"]);
    git(&["commit", "--allow-empty", "-m", "Base"]);
    git(&["branch", "epic/retired"]);
    git(&["switch", "-c", "staging"]);
    git(&["commit", "--allow-empty", "-m", "Squash merged delivery"]);
    let merged = git(&["rev-parse", "HEAD"]);
    git(&["switch", "-c", "factory/unlanded", "main"]);
    git(&["commit", "--allow-empty", "-m", "Unlanded delivery"]);
    let unlanded = git(&["rev-parse", "HEAD"]);

    let cas = crate::store::init_cas_dir(project.path()).unwrap();
    std::fs::write(cas.join("config.toml"), "[project]\ncanonical_id = \"ready-fixture\"\n[factory]\nepic_base_branch = \"staging\"\n").unwrap();
    let stores = DirectorStores::open(&cas).unwrap();
    let mut ready = Task::new("cas-unlanded".into(), "Unlanded".into());
    let mut delivered = Task::new("cas-landed".into(), "Already delivered".into());
    delivered.deliverables.work_target = Some(cas_types::WorkTarget {
        repo_selector: "project:ready-fixture".into(), target_branch: "epic/retired".into(),
    });
    delivered.deliverables.delivery_pr_merge_commit = Some(merged);
    ready.deliverables.factory_branch_anchor = Some(unlanded);
    let outside_focus = Task::new("cas-backlog".into(), "Outside the staffing scope".into());
    // Parked at its own start base: that commit is on trunk, but no work landed.
    let mut empty_park = Task::new("cas-empty-park".into(), "Parked without commits".into());
    let base = git(&["rev-parse", "main"]);
    empty_park.deliverables.factory_branch_anchor = Some(base.clone());
    empty_park.deliverables.factory_branch_start = Some(cas_types::FactoryBranchStart {
        work_target: cas_types::WorkTarget { repo_selector: "project:ready-fixture".into(), target_branch: "staging".into() },
        assignee: "worker".into(), branch: "factory/empty".into(), base_sha: base,
    });
    for task in [&ready, &delivered, &outside_focus, &empty_park] {
        stores.task_store.add(task).unwrap();
    }
    active_ready_epic(&stores, &ready.id);
    stores.task_store.add_dependency(&Dependency::new(delivered.id.clone(), "cas-active".into(), DependencyType::ParentChild)).unwrap();

    let core = crate::mcp::CasCore::with_daemon(cas.clone(), None, None);
    let result = tokio::runtime::Runtime::new().unwrap().block_on(core.cas_task_ready(
        rmcp::handler::server::wrapper::Parameters(serde_json::from_value(json!({ "limit": 100 })).unwrap()),
    )).unwrap();
    let text = &result.content[0].as_text().unwrap().text;
    let listed = [&ready, &delivered, &outside_focus, &empty_park].into_iter().filter(|task| text.contains(task.id.as_str())).count();
    assert!(!text.contains(delivered.id.as_str()));
    assert_eq!(listed, 3);

    let mut app = FactoryApp::for_test();
    app.cas_dir = cas.clone();
    app.factory_session = Some("ready-test".into());
    app.current_epic_id = Some("cas-active".into());
    let data = DirectorData::load_fast(&cas).unwrap();
    let assignment = assignment_evidence::AssignmentRequest::new(cas, &data, "ready-test", "supervisor").unwrap().read();
    assert_eq!(app.supervisor_actionable_from_ownership(
        &data, &Default::default(), Some(&HashSet::new()), Utc::now(), &assignment,
    ), Some(super::super::director::SupervisorActionableState::AssignReadyWork {
        task_ids: vec![ready.id], idle_workers: Vec::new(), ready_total: Some(listed),
    }));
}

#[cfg(unix)]
fn pending_delivery_fixture(env: &mut crate::test_support::TestEnvGuard) -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;

    let project = tempfile::tempdir().unwrap();
    let repo = project.path();
    let bare = repo.join("origin.git");
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git").current_dir(repo).args(args).output().unwrap();
        assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "--bare", "origin.git"]);
    git(&["init", "-b", "main"]);
    git(&["config", "user.name", "Fixture"]);
    git(&["config", "user.email", "fixture@example.invalid"]);
    let slug = format!("fixture/delivery-{}", repo.file_name().unwrap().to_str().unwrap());
    let url = format!("https://github.com/{slug}");
    git(&["config", &format!("url.{}.insteadOf", bare.display()), &url]);
    git(&["remote", "add", "origin", &url]);
    git(&["commit", "--allow-empty", "-m", "base"]);
    let base = git(&["rev-parse", "HEAD"]);
    git(&["push", "origin", "main"]);
    git(&["switch", "-c", "factory/local-only"]);
    git(&["commit", "--allow-empty", "-m", "delivery"]);
    let anchor = git(&["rev-parse", "HEAD"]);
    git(&["push", bare.to_str().unwrap(), "HEAD:refs/heads/factory/delivered", "HEAD:refs/heads/factory/reused"]);
    git(&["update-ref", "refs/remotes/origin/factory/local-only", &anchor]);

    let cas = crate::store::init_cas_dir(repo).unwrap();
    std::fs::write(cas.join("config.toml"), "[project]\ncanonical_id = \"pending-fixture\"\n").unwrap();
    let store = crate::store::open_task_store(&cas).unwrap();
    store.init().unwrap();
    let stores = DirectorStores::open(&cas).unwrap();
    for (id, branch, tip) in [
        ("cas-delivered", "factory/delivered", &anchor),
        ("cas-open-pr", "factory/open-pr", &anchor),
        ("cas-queued-pr", "factory/queued-pr", &anchor),
        ("cas-local-only", "factory/local-only", &anchor),
        ("cas-reused", "factory/reused", &base),
    ] {
        let mut task = Task::new(id.into(), id.into());
        task.deliverables.record_park(Some(branch), Some(tip), None);
        if id == "cas-reused" {
            // A reused lane parked at its own start base holds no delivery.
            task.deliverables.factory_branch_start = Some(cas_types::FactoryBranchStart {
                work_target: cas_types::WorkTarget { repo_selector: "project:fixture".into(), target_branch: "main".into() },
                assignee: "worker".into(), branch: branch.into(), base_sha: base.clone(),
            });
        }
        store.add(&task).unwrap();
        if id == "cas-delivered" {
            active_ready_epic(&stores, id);
        } else {
            store.add_dependency(&Dependency::new(id.into(), "cas-active".into(), DependencyType::ParentChild)).unwrap();
        }
    }

    // Rows that recorded only their start. A tip is submitted once an open PR
    // carries it or main contains it; a pushed branch alone is resumable work.
    let selector = "project:pending-fixture".to_string();
    let tip = |name: &str| {
        git(&["switch", "-c", &format!("tmp/{name}"), &base]);
        git(&["commit", "--allow-empty", "-m", name]);
        git(&["rev-parse", "HEAD"])
    };
    let mut queued_tip = String::new();
    for id in ["cas-start-queued", "cas-start-merged", "cas-start-unsubmitted"] {
        let branch = format!("factory/worker-{id}");
        let sha = tip(id);
        git(&["update-ref", &format!("refs/remotes/origin/{branch}"), &sha]);
        match id {
            "cas-start-queued" => queued_tip = sha,
            "cas-start-merged" => { git(&["update-ref", "refs/heads/main", &sha]); }
            _ => {}
        }
        let target = cas_types::WorkTarget { repo_selector: selector.clone(), target_branch: "main".into() };
        let mut task = Task::new(id.into(), id.into());
        task.deliverables.work_target = Some(target.clone());
        task.deliverables.factory_branch_start = Some(cas_types::FactoryBranchStart {
            work_target: target, assignee: "worker".into(), branch, base_sha: base.clone(),
        });
        store.add(&task).unwrap();
        store.add_dependency(&Dependency::new(id.into(), "cas-active".into(), DependencyType::ParentChild)).unwrap();
    }
    crate::cloud::peers_detail::save_pr_snapshot(&cas, vec![crate::cloud::peers_detail::PeerPr {
        url: None, head_sha: queued_tip, branch: "factory/worker-cas-start-queued".into(),
        number: 3, state: "OPEN".into(), in_merge_queue: true,
    }], Utc::now());

    let pulls: Vec<_> = [(1, "factory/open-pr", false), (2, "factory/queued-pr", true)]
        .into_iter().map(|(number, branch, queued)| json!({
            "number": number, "headRefName": branch, "headRefOid": anchor,
            "isInMergeQueue": queued, "updatedAt": "2026-01-01T00:00:00Z",
        })).collect();
    let response = json!({"data": {"repository": {"pullRequests": {"nodes": pulls}}}});
    let gh = repo.join("gh-fixture");
    std::fs::write(&gh, format!("#!/bin/sh\ncase \"$1 $2\" in\n'repo view') printf '%s\\n' '{{\"nameWithOwner\":\"{slug}\"}}';;\n'api graphql') printf '%s\\n' '{response}';;\n*) exit 1;;\nesac\n")).unwrap();
    std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).unwrap();
    env.set(crate::github_issue_attach::GH_BIN_ENV, gh);
    project
}

#[cfg(unix)]
#[tokio::test]
async fn pending_delivery_is_listed_for_merge_not_staffing() {
    use rmcp::handler::server::wrapper::Parameters;
    use crate::mcp::CasCore;
    use crate::mcp::tools::{TaskAvailableRequest, TaskListRequest, TaskReadyBlockedRequest};

    let mut env = crate::test_support::TestEnvGuard::temp_home();
    let project = pending_delivery_fixture(&mut env);
    let cas = project.path().join(".cas");
    let core = CasCore::with_daemon(cas.clone(), None, None);
    let ready: TaskReadyBlockedRequest = serde_json::from_value(json!({"epic": "cas-active"})).unwrap();
    let available: TaskAvailableRequest = serde_json::from_value(json!({})).unwrap();
    let pending: TaskListRequest = serde_json::from_value(json!({"status": "awaiting_merge"})).unwrap();
    let text = |result: rmcp::model::CallToolResult| {
        result.content.iter().filter_map(|item| item.as_text().map(|item| item.text.as_str())).collect::<Vec<_>>().join("\n")
    };
    let ready = text(core.cas_task_ready(Parameters(ready)).await.unwrap());
    let available = text(core.cas_tasks_available(Parameters(available)).await.unwrap());
    let pending = text(core.cas_task_list(Parameters(pending)).await.unwrap());
    let store = crate::store::open_task_store(&cas).unwrap();
    for id in ["cas-delivered", "cas-open-pr", "cas-queued-pr", "cas-start-queued"] {
        assert!(
            !ready.contains(id) && !available.contains(id) && pending.contains(id),
            "{id}: ready={} available={} pending={}", ready.contains(id), available.contains(id), pending.contains(id),
        );
        assert_eq!(store.get(id).unwrap().status, TaskStatus::Open);
    }
    assert!(!ready.contains("cas-start-merged") && !available.contains("cas-start-merged"));
    for id in ["cas-local-only", "cas-reused", "cas-start-unsubmitted"] {
        assert!(
            ready.contains(id) && available.contains(id) && !pending.contains(id),
            "{id}: ready={} available={} pending={}", ready.contains(id), available.contains(id), pending.contains(id),
        );
    }
    let mut app = FactoryApp::for_test();
    app.cas_dir = cas.clone();
    app.current_epic_id = Some("cas-active".into());
    app.unfiltered_director_data = DirectorData::load_fast(&cas).unwrap();
    let evidence = super::assignment_evidence::AssignmentRequest::new(
        cas, &app.unfiltered_director_data, "fixture", &app.supervisor_name,
    ).unwrap().read();
    assert_eq!(app.supervisor_actionable_from_ownership(&app.unfiltered_director_data,
        &Default::default(), Some(&HashSet::new()), Utc::now(), &evidence),
        Some(crate::ui::factory::director::SupervisorActionableState::AssignReadyWork {
            task_ids: vec!["cas-local-only".into(), "cas-reused".into(), "cas-start-unsubmitted".into()],
            idle_workers: Vec::new(), ready_total: Some(3),
        }));
}

#[cfg(unix)]
#[tokio::test]
async fn pending_delivery_refuses_spawn_before_provisioning() {
    use crate::mcp::{CasCore, CasService};

    let mut env = crate::test_support::TestEnvGuard::temp_home();
    let project = pending_delivery_fixture(&mut env);
    let cas = project.path().join(".cas");
    let core = CasCore::with_daemon(cas.clone(), None, None);
    #[cfg(feature = "mcp-proxy")]
    let service = CasService::new(core, None);
    #[cfg(not(feature = "mcp-proxy"))]
    let service = CasService::new(core);
    let context = crate::ops::fleet::FleetContext::operator("fixture");
    for (id, branch) in [
        ("cas-delivered", "factory/delivered"),
        ("cas-queued-pr", "factory/queued-pr"),
        ("cas-start-queued", "factory/worker-cas-start-queued"),
    ] {
        let req = serde_json::from_value(json!({"action": "spawn_workers", "task_id": id})).unwrap();
        let error = service.factory_spawn_workers_in(&context, req).await.unwrap_err();
        assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_REQUEST);
        assert_eq!(error.data, Some(json!({"code": "delivery_awaiting_merge", "task_id": id, "branch": branch})));
    }
    let req = serde_json::from_value(json!({"action": "spawn_workers", "task_id": "cas-start-merged"})).unwrap();
    let error = service.factory_spawn_workers_in(&context, req).await.unwrap_err();
    assert_eq!(error.data, Some(json!({"code": "delivery_already_merged", "task_id": "cas-start-merged"})));
    assert!(crate::store::open_spawn_queue_store(&cas).unwrap().peek(10).unwrap().is_empty());
    assert!(crate::store::open_agent_store(&cas).unwrap().list(None).unwrap().is_empty());
}

#[tokio::test]
async fn cas_7806_stall_assignment_respects_peer_splits_and_live_claims() {
    let server = MockServer::start().await;
    let now = Utc::now();
    // Live, expired and local ownership claims exercise the real start policy.
    for (id, owner, expires) in [
        (
            "cas-claimed",
            "peer-worker",
            now + chrono::Duration::minutes(10),
        ),
        (
            "cas-expired",
            "peer-worker",
            now - chrono::Duration::minutes(1),
        ),
        ("cas-own", "id-local", now + chrono::Duration::minutes(10)),
        (
            "cas-loose-claimed",
            "peer-worker",
            now + chrono::Duration::minutes(10),
        ),
    ] {
        let key = crate::cloud::peer_claims::claim_key("github.com/acme/widgets", id);
        Mock::given(method("GET"))
            .and(path(format!("/api/agents/tasks/{key}/lock")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"lock": {
                "id": format!("lock-{id}"), "task_id": key, "agent_id": owner,
                "status": "active", "expires_at": expires, "renewed_at": now,
                "renewal_count": 0, "epoch": 1, "claim_reason": null
            }})))
            .mount(&server)
            .await;
    }
    Mock::given(method("GET"))
        .and(path("/api/agents/locks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"locks": []})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/agents"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"agents": []})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"lock": null})))
        .with_priority(10)
        .mount(&server)
        .await;
    let endpoint = server.uri();
    tokio::task::spawn_blocking(move || {
        let mut env = crate::test_support::TestEnvGuard::temp_home();
        env.set("CAS_FACTORY_SESSION", "fixture");
        let dir = tempfile::tempdir().unwrap();
        let cas = crate::store::init_cas_dir(dir.path()).unwrap();
        crate::cloud::set_canonical_id_in_config_toml(&cas, "github.com/acme/widgets").unwrap();
        crate::cloud::CloudConfig { endpoint, token: Some("fixture".into()), ..Default::default() }
            .save_to_cas_dir(&cas).unwrap();
        let stores = DirectorStores::open(&cas).unwrap();
        let mut local = Agent::new("id-local".into(), "local".into());
        local.role = cas_types::AgentRole::Worker;
        local.factory_session = Some("fixture".into());
        local.registered_at = now - chrono::Duration::hours(1);
        stores.agent_store.register(&local).unwrap();
        for id in ["cas-epic", "cas-split", "cas-claimed", "cas-free", "cas-expired", "cas-own", "cas-running"] {
            let mut task = Task::new(id.into(), id.into());
            if id == "cas-epic" { task.task_type = TaskType::Epic; task.status = TaskStatus::InProgress; }
            if id == "cas-running" { task.status = TaskStatus::InProgress; task.assignee = Some("busy-worker".into()); }
            stores.task_store.add(&task).unwrap();
            if id != "cas-epic" {
                stores.task_store.add_dependency(&Dependency::new(id.into(), "cas-epic".into(), DependencyType::ParentChild)).unwrap();
            }
        }
        for id in ["cas-loose-free", "cas-loose-claimed"] {
            stores.task_store.add(&Task::new(id.into(), id.into())).unwrap();
        }
        cas_store::insert_epic_split(&cas, &cas_store::EpicSplit {
            id: "split-peer".into(), epic_id: "cas-epic".into(), local_agent_id: "supervisor".into(),
            peer_agent_id: "peer-supervisor".into(), peer_name: "peer".into(), peer_machine: "elsewhere".into(),
            direction: cas_store::SplitDirection::Outgoing, mine: vec!["cas-free".into()],
            theirs: vec!["cas-split".into()], state: cas_store::SplitState::Accepted,
            reason: None, message_id: None, expires_at: now - chrono::Duration::hours(1),
            created_at: now - chrono::Duration::hours(2), decided_at: Some(now),
            decided_by: None,
            cleanup_pending: false,
            expiry_notice_pending: false,
        }).unwrap();
        let mut app = FactoryApp::for_test();
        app.cas_dir = cas.clone();
        app.factory_session = Some("fixture".into());
        app.current_epic_id = Some("cas-epic".into());
        app.unfiltered_director_data = DirectorData::load_fast(&cas).unwrap();
        let classify = |app: &mut FactoryApp| {
            if let Some(request) = app.ci_status_request() {
                app.apply_ci_status(request.run());
            }
            app.supervisor_actionable_from_evidence(&app.unfiltered_director_data, &Default::default(), &HashSet::new(), now)
        };
        let expected = |ids: &[&str]| Some(super::super::director::SupervisorActionableState::AssignReadyWork {
            task_ids: ids.iter().map(|id| (*id).to_string()).collect(), idle_workers: vec!["local".into()], ready_total: Some(7),
        });
        assert_eq!(classify(&mut app), expected(&["cas-expired", "cas-free", "cas-own"]),
            "binding peer split and live peer claim cannot be assigned here; expired/local claims stay available");
        for held in ["local", "id-local"] {
            assert_eq!(app.supervisor_actionable_from_evidence(&app.unfiltered_director_data,
                &Default::default(), &HashSet::from([held.to_string()]), now),
                Some(super::super::director::SupervisorActionableState::AssignReadyWork {
                    task_ids: ["cas-expired", "cas-free", "cas-own"].map(String::from).to_vec(), idle_workers: Vec::new(), ready_total: Some(7),
                }),
                "a held worker cannot receive an assignment by either identity");
        }
        // cas-f497: unreadable holds refuse an assignment, and only an assignment.
        assert_eq!(app.supervisor_actionable_from_ownership(&app.unfiltered_director_data,
            &Default::default(), None, now, &app.assignment_evidence), None);
        let mut with_merge = app.unfiltered_director_data.clone();
        let mut parked = with_merge.ready_tasks[0].clone();
        parked.id = "cas-parked".into();
        parked.status = TaskStatus::AwaitingMerge;
        parked.assignee = Some("local".into());
        parked.epic = Some("cas-epic".into());
        with_merge.in_progress_tasks.push(parked);
        let merge_ready = std::collections::HashMap::from([("cas-parked".to_string(), delivery_evidence::DeliveryEvidence {
            worker: "local".into(),
            delivery: ("factory/local".into(), Some("tip".into())),
            hold: None,
            merged_close_blocked: None,
        })]);
        assert!(matches!(
            app.supervisor_actionable_from_ownership(&with_merge, &merge_ready, None, now, &app.assignment_evidence),
            Some(super::super::director::SupervisorActionableState::MergeBranches { .. })
        ));
        // A split accepted after detection must retract the old assignment at
        // delivery, even while the loop still has its earlier ownership evidence.
        let detected = app.supervisor_actionable_from_evidence(&app.unfiltered_director_data,
            &Default::default(), &HashSet::new(), now).unwrap();
        let event = DirectorEvent::SupervisorStalled {
            next_step: detected, occurrence: now.to_rfc3339(), actionable_idle_secs: 600,
            operator_page_episode: None, daemon_staff: false,
        };
        let mut later = cas_store::open_epic_splits(&cas).unwrap().remove(0);
        later.id = "split-after-detection".into();
        later.theirs = vec!["cas-free".into()];
        later.mine.clear();
        cas_store::insert_epic_split(&cas, &later).unwrap();
        let request = app.delivery_request(std::slice::from_ref(&event));
        assert!(request.needs_external_lane(), "claim reads cannot run on the shared read lane");
        let inputs = request.read(Some(&stores));
        let progress = SessionProgressRead {
            progress: Some((None, Default::default())), held_workers: Some(HashSet::new()),
            open_operator_ask: false,
        };
        assert!(!app.supervisor_stall_event_is_current(&event, inputs.data.as_ref().unwrap(),
            &Default::default(), &progress, inputs.assignment.as_ref()),
            "fresh delivery ownership must override the older assign set");
        cas_store::decide_epic_split(&cas, "split-after-detection", &[cas_store::SplitState::Accepted], cas_store::SplitState::Cancelled, None, now).unwrap();
        // Accepted ownership survives proposal expiry, but cancellation releases it without task edits.
        cas_store::decide_epic_split(&cas, "split-peer", &[cas_store::SplitState::Accepted], cas_store::SplitState::Cancelled, None, now).unwrap();
        assert_eq!(classify(&mut app), expected(&["cas-expired", "cas-free", "cas-own", "cas-split"]));
        // Close every ready child but keep one in-progress child, so the
        // focused epic has no ready work without becoming assemble-ready.
        for id in ["cas-expired", "cas-free", "cas-own", "cas-split", "cas-claimed"] {
            let mut task = stores.task_store.get(id).unwrap();
            task.status = TaskStatus::Closed;
            stores.task_store.update(&task).unwrap();
        }
        app.unfiltered_director_data = DirectorData::load_fast(&cas).unwrap();
        assert_eq!(classify(&mut app), None,
            "with no ready children, a pinned epic must not wake for unrelated fallback tasks");
        app.current_epic_id = None;
        assert_eq!(classify(&mut app), None,
            "no focused scope cannot recruit from the historical backlog");
        let request = assignment_evidence::AssignmentRequest::new(
            cas.clone(),
            &app.unfiltered_director_data,
            "fixture",
            "supervisor",
        )
        .unwrap();
        let mut closed = stores.task_store.get("cas-loose-free").unwrap();
        closed.status = TaskStatus::Closed;
        stores.task_store.update(&closed).unwrap();
        assert!(!request.read().allows("cas-loose-free"), "live terminal state must override a stale ready snapshot");

    }).await.unwrap();
}

#[test]
fn operator_ask_does_not_count_workers_holding_blocked_tasks_as_idle() {
    let now = Utc::now();
    let _env = crate::test_support::TestEnvGuard::with_vars(&[("CAS_FACTORY_SESSION", "operator-ask-stall")]);
    let dir = tempfile::tempdir().unwrap();
    let cas = crate::store::init_cas_dir(dir.path()).unwrap();
    let stores = DirectorStores::open(&cas).unwrap();

    let mut supervisor = cas_types::Agent::new("id-supervisor".into(), "supervisor".into());
    supervisor.role = cas_types::AgentRole::Supervisor;
    supervisor.factory_session = Some("operator-ask-stall".into());
    stores.agent_store.register(&supervisor).unwrap();
    for (name, owner) in [("blocked-owl", "operator"), ("blocked-fox", "supervisor")] {
        let mut worker = cas_types::Agent::new(format!("id-{name}"), name.into());
        worker.role = cas_types::AgentRole::Worker;
        worker.factory_session = Some("operator-ask-stall".into());
        worker.registered_at = now - chrono::Duration::hours(1);
        stores.agent_store.register(&worker).unwrap();

        let mut blocked =
            Task::new(format!("cas-{name}"), "waiting for the operator".into());
        blocked.status = TaskStatus::Blocked;
        blocked.assignee = Some(name.into());
        blocked.notes = format!(
            "[2026-11-08 17:00] 🚫 BLOCKER owner: {owner}; waiting for the missing rustc link."
        );
        stores.task_store.add(&blocked).unwrap();
    }
    stores
        .task_store
        .add(&Task::new(
            "cas-ready".into(),
            "unassigned backlog".into(),
        ))
        .unwrap();
    stores.reminder_store.as_ref().unwrap().init().unwrap();
    stores
        .reminder_store
        .as_ref()
        .unwrap()
        .create_with_scope(
            &supervisor.id,
            Some(&supervisor.id),
            "Operator ask deadline",
            cas_store::ReminderTriggerType::Time,
            Some(now + chrono::Duration::hours(1)),
            None,
            Some(&json!({"operator_ask": 4232719})),
            0,
            Some("operator-ask-stall"),
            Some("supervisor-session"),
            false,
            None,
        )
        .unwrap();

    active_ready_epic(&stores, "cas-ready");
    let mut app = FactoryApp::for_test();
    app.cas_dir = cas.clone();
    app.current_epic_id = Some("cas-active".into());
    app.factory_session = Some("operator-ask-stall".into());
    app.supervisor_name = "supervisor".into();
    let data = DirectorData::load_fast(&cas).unwrap();
    let assignment = assignment_evidence::AssignmentRequest::new(
        cas.clone(),
        &data,
        "operator-ask-stall",
        "supervisor",
    )
    .unwrap()
    .read();
    app.unfiltered_director_data = data.clone();
    app.assignment_evidence = assignment.clone();
    app.session_progress = SessionProgressRead {
        progress: Some((Some(now - chrono::Duration::minutes(30)), Default::default())),
        held_workers: Some(HashSet::new()),
        open_operator_ask: false,
    };
    assert!(
        app.detect_supervisor_stall().is_none(),
        "a supervisor silent past the threshold must not receive a supervisor_stalled event"
    );
    assert_eq!(
        app.supervisor_actionable_from_ownership(
            &data,
            &Default::default(),
            Some(&HashSet::new()),
            now,
            &assignment,
        ),
        Some(super::super::director::SupervisorActionableState::AssignReadyWork {
            task_ids: vec!["cas-ready".into()],
            idle_workers: Vec::new(),
            ready_total: Some(1),
        }),
        "the live operator ask leaves neither supervisor- nor operator-blocked workers as assignment capacity"
    );

    let mut free = cas_types::Agent::new("id-free-worker".into(), "free-worker".into());
    free.role = cas_types::AgentRole::Worker;
    free.factory_session = Some("operator-ask-stall".into());
    free.registered_at = now - chrono::Duration::hours(1);
    stores.agent_store.register(&free).unwrap();
    let data = DirectorData::load_fast(&cas).unwrap();
    let assignment = assignment_evidence::AssignmentRequest::new(
        cas,
        &data,
        "operator-ask-stall",
        "supervisor",
    )
    .unwrap()
    .read();
    assert_eq!(
        app.supervisor_actionable_from_ownership(
            &data,
            &Default::default(),
            Some(&HashSet::new()),
            now,
            &assignment,
        ),
        Some(super::super::director::SupervisorActionableState::AssignReadyWork {
            task_ids: vec!["cas-ready".into()],
            idle_workers: vec!["free-worker".into()],
            ready_total: Some(1),
        }),
        "a worker with no task remains idle capacity"
    );
}

#[test]
fn failed_harness_is_not_idle_staffing_capacity_cas_8f40() {
    let env = crate::test_support::TestEnvGuard::temp_home();
    let project = tempfile::tempdir().unwrap();
    let cas = crate::store::init_cas_dir(project.path()).unwrap();
    let stores = DirectorStores::open(&cas).unwrap();
    stores.task_store.add(&Task::new("cas-ready".into(), "Ready work".into())).unwrap();
    active_ready_epic(&stores, "cas-ready");
    let now = Utc::now();
    let clone = cas.join("worktrees/failed-worker");
    std::fs::create_dir_all(&clone).unwrap();
    let account = env.home().join(".codex-selected");
    let sessions = account.join("sessions/2026/11/08");
    std::fs::create_dir_all(&sessions).unwrap();
    let rollout = sessions.join("rollout-failed-worker.jsonl");
    let mut worker = Agent::new("codex-failed-worker-session".into(), "failed-worker".into());
    worker.role = cas_types::AgentRole::Worker;
    worker.factory_session = Some("failed-staffing".into());
    worker.registered_at = now - chrono::Duration::hours(1);
    worker.metadata.insert("worker_cli".into(), "codex".into());
    worker.metadata.insert("clone_path".into(), clone.to_string_lossy().into_owned());
    worker.metadata.insert("worker_account_dir".into(), account.to_string_lossy().into_owned());
    stores.agent_store.register(&worker).unwrap();
    let meta = json!({"type":"session_meta", "payload":{"cwd":clone, "id":"failed-worker"}}).to_string();
    let healthy = json!({"type":"event_msg", "payload":{"type":"task_complete"}}).to_string();
    let failed = json!({"type":"event_msg", "payload":{"type":"task_complete", "error":{
        "codex_error_info":"other", "message":"The 'gpt-6.1-sol' model is not supported when using Codex with a ChatGPT account"}}}).to_string();
    let mut app = FactoryApp::for_test();
    app.cas_dir = cas.clone();
    app.current_epic_id = Some("cas-active".into());
    app.factory_session = Some("failed-staffing".into());
    app.supervisor_name = "supervisor".into();
    for (terminal, eligible) in [(&healthy, true), (&failed, false), (&healthy, true)] {
        std::fs::write(&rollout, format!("{meta}\n{terminal}\n")).unwrap();
        let data = DirectorData::load_fast(&cas).unwrap();
        let evidence = assignment_evidence::AssignmentRequest::new(cas.clone(), &data, "failed-staffing", "supervisor").unwrap().read();
        let action = app.supervisor_actionable_from_ownership(&data, &Default::default(), Some(&HashSet::new()), now, &evidence);
        let Some(super::super::director::SupervisorActionableState::AssignReadyWork { idle_workers, .. }) = action else {
            panic!("ready work stays actionable: {action:?}");
        };
        assert_eq!(idle_workers.contains(&"failed-worker".to_string()), eligible, "{terminal}");
    }
}
