use super::*;
use cas_types::{Agent, AgentRole, TaskStatus};

fn git(repo: &Path, args: &[&str]) -> String {
    let output = Command::new("git").arg("-C").arg(repo).args(args).output().unwrap();
    assert!(output.status.success(), "{args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

const CAPTURE: &[u8] = include_bytes!("../../../scripts/visual-qa-fixtures/batch-park/pass/127-0-0-1-52391-ranking-expanded-light-390x800.png");

/// A strict sweep bundle of build `revision` under `dir`: its report and the capture a ledger cites.
pub(crate) fn write_sweep(dir: &Path, revision: &str) -> String {
    let mut report: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../scripts/visual-qa-fixtures/batch-park/pass/visual-qa.json",
    )).unwrap();
    report["build"]["revision"] = revision.into();
    report["generatedAt"] = chrono::Utc::now().to_rfc3339().into();
    let name = report["screenshots"][1]["path"].as_str().unwrap().to_owned();
    std::fs::create_dir_all(dir.join("visual-qa")).unwrap();
    std::fs::write(dir.join("visual-qa").join(&name), CAPTURE).unwrap();
    std::fs::write(dir.join("visual-qa/visual-qa.json"), report.to_string()).unwrap();
    format!("visual-qa/{name}")
}

/// The ledger the no-code walk task `owner` publishes in `dir` for build `build`, covering
/// `covering`: citing the sweep capture `cited`, or a row not run. Its path and artifact id.
pub(crate) fn publish_walk(
    artifacts: &cas_store::SqliteArtifactStore, root: &Path, dir: &Path, owner: &Task, covering: &str, build: &str, cited: Option<&str>,
) -> (std::path::PathBuf, String) {
    let ledger = dir.join("LEDGER.md");
    let (counts, row) = match cited {
        Some(path) => ("PASS=1; NOT EXERCISED=0", format!("| M01 | /ranking/ [expanded] | Ranking visible (src/index.html:1) | visible: Ranking | PASS | real-build | {path} | - |")),
        None => ("PASS=0; NOT EXERCISED=1", "| M01 | /ranking/ [expanded] | Ranking visible (src/index.html:1) | not run | NOT EXERCISED: browser unavailable | real-build | - | - |".into()),
    };
    std::fs::write(&ledger, format!(
        "schema: 2\nbuild: {build}\ncovers: {covering}\ncells=1; FAIL=0; {counts}\nlabels: real-build=1\n{}\n{row}\n", crate::qa_ledger::HEADER,
    )).unwrap();
    let context = crate::artifacts::PublishContext {
        store: artifacts,
        roots: crate::artifacts::paths::PublishRoots::new(root, &dir.join("artifacts"), &owner.id),
        task_id: owner.id.clone(), cloud: None,
    };
    let artifact = crate::artifacts::publish(&context, &ledger).unwrap().artifact;
    (ledger, artifact.id)
}

#[test]
fn production_batch_requires_the_walked_candidate_and_carries_it_through_landing() {
    let mut env = crate::test_support::TestEnvGuard::temp_home();
    let directory = tempfile::tempdir().unwrap();
    let origin = tempfile::tempdir().unwrap();
    let repo = directory.path();
    env.set_current_dir(repo);
    git(origin.path(), &["init", "-q", "--bare", "-b", "main"]);
    git(repo, &["init", "-q", "-b", "main"]);
    git(repo, &["config", "user.name", "Fixture"]);
    git(repo, &["config", "user.email", "fixture@example.test"]);
    git(repo, &["remote", "add", "origin", origin.path().to_str().unwrap()]);
    std::fs::write(repo.join(".gitignore"), ".cas/\n").unwrap();
    std::fs::create_dir_all(repo.join("hub-web/dist")).unwrap();
    std::fs::write(repo.join("hub-web/dist/app.js"), "export const theme = 'rose';\n").unwrap();
    let failing_generator = crate::worktree::git::REGENERATE_ARTIFACTS_SCRIPT;
    std::fs::create_dir_all(repo.join(failing_generator).parent().unwrap()).unwrap();
    std::fs::write(repo.join(failing_generator), "#!/usr/bin/env bash\nexit 3\n").unwrap();
    git(repo, &["add", ".gitignore", failing_generator, "hub-web/dist/app.js"]);
    git(repo, &["commit", "-qm", "base"]);
    git(repo, &["push", "-q", "origin", "main"]);
    let base = git(repo, &["rev-parse", "HEAD"]);
    git(repo, &["checkout", "-qb", "factory/worker"]);
    std::fs::create_dir_all(repo.join("hub-web/src")).unwrap();
    std::fs::write(repo.join("hub-web/src/index.html"), "<h1>Ranking</h1>\n").unwrap();
    git(repo, &["add", "hub-web/src/index.html"]);
    git(repo, &["commit", "-qm", "feat(cas-rendered): ranking"]);
    let anchor = git(repo, &["rev-parse", "HEAD"]);
    git(repo, &["commit", "--allow-empty", "-qm", "refresh candidate"]);
    let source = git(repo, &["rev-parse", "HEAD"]);
    let root = crate::store::init_cas_dir(repo).unwrap();
    env.set("CAS_ROOT", &root);
    env.set("CAS_CLONE_PATH", repo);
    let configure = |extra: &str| std::fs::write(root.join("config.toml"), format!(
        "[project]\ncanonical_id='candidate-fixture'\n{extra}",
    )).unwrap();
    configure("");
    let agents = crate::store::open_agent_store(&root).unwrap();
    let recorder = Agent::new_with_role("supervisor".into(), "supervisor".into(), AgentRole::Supervisor);
    agents.register(&recorder).unwrap();
    agents.register(&Agent::new_with_role("worker".into(), "worker".into(), AgentRole::Worker)).unwrap();
    let tasks = crate::store::open_task_store(&root).unwrap();
    let mut task = Task::new("cas-rendered".into(), "Ranking panel".into());
    task.status = TaskStatus::AwaitingMerge;
    task.assignee = Some("worker".into());
    task.origin_project = Some("candidate-fixture".into());
    task.deliverables.record_park(Some("factory/worker"), Some(&anchor), Some("worker"));
    tasks.add(&task).unwrap();
    let mut owner = Task::new("cas-batch".into(), "Browser walk".into());
    owner.origin_project = task.origin_project.clone();
    owner.execution_note = Some("no-code".into());
    tasks.add(&owner).unwrap();
    // GH #2831 (pulse-card): the delivery and the release walk are children of one epic.
    let mut epic = Task::new("cas-epic".into(), "Release".into());
    epic.task_type = cas_types::TaskType::Epic;
    epic.origin_project = task.origin_project.clone();
    tasks.add(&epic).unwrap();
    for child in [&task.id, &owner.id] {
        tasks.add_dependency(&cas_types::Dependency::new(
            child.clone(), epic.id.clone(), cas_types::DependencyType::ParentChild,
        )).unwrap();
    }
    cas_store::defer_qa_batch_evidence(&root, &task.id, &anchor).unwrap();
    let artifacts = cas_store::SqliteArtifactStore::open(&root).unwrap();
    std::fs::create_dir_all(repo.join("visual-qa")).unwrap();
    std::fs::write(repo.join("unrelated.png"), CAPTURE).unwrap();
    let sweep = |revision: &str| write_sweep(repo, revision);
    let code = |error: String| error.split_ascii_whitespace().next().unwrap().to_owned();
    let receive_for = |covering: &str, head: &str, build: &str, cited: Option<&str>| {
        let (ledger, artifact) = publish_walk(&artifacts, &root, repo, &owner, covering, build, cited);
        let receipt = prepare_receipt(
            &root, &recorder, "external-reviewer", &[covering.to_owned()], head,
            &artifact, &ledger, cas_store::QA_BATCH_RECEIPT_SCHEMA,
        );
        // cas-0d3a: before publishing, `cas qa ledger check` refuses the ledger exactly when the
        // receipt for the candidate it names would.
        if head == build {
            let local = crate::cli::qa_ledger::check_task(&root, &ledger, &owner);
            let walk = local.diagnostics.iter().find(|d| d.code == "production_walk").map(|d| code(d.message.clone()));
            let expected = receipt.as_ref().err().cloned().map(code).filter(|code| code.starts_with("PRODUCTION_"));
            assert_eq!(walk, expected, "{:?}", local.diagnostics);
        }
        let receipt = receipt?;
        cas_store::record_qa_batch_receipt(&root, &receipt).map_err(|error| error.to_string())?;
        Ok::<_, String>(receipt)
    };
    let receive = |head: &str, build: &str, cited: Option<&str>| receive_for(&task.id, head, build, cited);
    let candidate = production::merge_tree_candidate(repo, &base, &source).unwrap();
    let admit = || production::admit(&root, repo, "main", &candidate, Some(&source), None);
    // cas-fbe2: a raw `gh pr merge` goes through the real pre-tool entry; a `gh` stub reports
    // the PR's base and head. Returns the machine code of the denial, or None when it proceeds.
    let stubs = tempfile::tempdir().unwrap();
    let (gh, response) = (stubs.path().join("gh"), stubs.path().join("pr.json"));
    env.set("CAS_FBE2_RESPONSE", &response);
    crate::test_paths::warm_stub(&gh, "#!/bin/sh\n[ \"$1 $2\" = 'pr view' ] || exit 92\n/bin/cat \"$CAS_FBE2_RESPONSE\"\n");
    env.set("CAS_QA_GH", &gh);
    let raw_merge = |role: &str, target: &str, pr_base: &str, command: &str| {
        std::fs::write(&response, serde_json::json!({
            "baseRefName": target, "baseRefOid": pr_base, "headRefOid": source,
        }).to_string()).unwrap();
        let input = crate::hooks::HookInput {
            session_id: "raw-production-merge".into(), cwd: repo.display().to_string(),
            hook_event_name: "PreToolUse".into(), tool_name: Some("Bash".into()),
            agent_role: Some(role.into()),
            tool_input: Some(serde_json::json!({"command": command})),
            ..Default::default()
        };
        let output = crate::hooks::handlers::handle_pre_tool_use(&input, Some(&root)).unwrap();
        crate::gates::facts::hook_denial(&output).map(|reason| {
            assert!(crate::gates::codes_in(reason).contains(&"G-173"), "{reason}");
            reason.split_ascii_whitespace().next().unwrap().to_owned()
        })
    };
    let pinned = format!("gh pr merge 7 --squash --match-head-commit {source}");
    configure("[qa]\napi_paths=['hub-web/src/index.html']\n");
    admit().unwrap();
    // cas-ab22: a delivery under a `!` exclusion is not rendered work.
    configure("[qa]\nuser_facing_paths=['web/**', '!hub-web/src/**']\n");
    admit().unwrap();
    configure("[qa]\nuser_facing_paths=['**/*.html', '!hub-web/src/**']\n");
    admit().unwrap();
    configure("[factory]\nepic_base_branch='staging'\n");
    admit().unwrap();
    configure("");
    let refused = || {
        let error = admit().unwrap_err();
        let fields: Vec<_> = error.split_ascii_whitespace().collect();
        assert_eq!(fields[..2], ["PRODUCTION_BATCH_QA_REQUIRED", format!("candidate_sha={source}").as_str()]);
        // GH #2831: the refusal names the command that records this candidate's receipt.
        // cas-0d3a: and the walk that receipt requires, from the validator's own rules.
        for field in [
            "action=batch_receipt".to_owned(), format!("staging_sha={source}"), format!("walk_build={source}"),
            format!("walk_bundle={}", crate::qa_evidence::BATCH_VISUAL_REPORT), "walk_journeys=none".to_owned(),
        ] {
            assert!(fields.contains(&field.as_str()), "{field}: {error}");
        }
        assert!(fields.iter().any(|field| field.starts_with("walk_sweep=")), "{error}");
    };
    refused();
    // cas-0d3a: `cas qa ledger init` states the same walk for the walk task at that candidate.
    let build = format!("walk_build={source}");
    assert!(production::walk_requirements(&root, &owner, &source).is_some_and(|walk| walk.split_ascii_whitespace().any(|field| field == build)));
    assert_eq!(production::walk_requirements(&root, &owner, &base), None);
    configure("[qa]\nuser_facing_paths=['hub-web/src/**']\n");
    refused();
    configure("[qa]\nuser_facing_paths=['web/**']\n");
    refused();
    configure("");
    for role in ["supervisor", "worker"] {
        for data in [
            format!("printf '%s' '{pinned}' | wl-copy"),
            format!("gh issue create --title repro --body 'Steps:\nRun this; {pinned}\nExpected: no lookup.'"),
        ] {
            assert_eq!(raw_merge(role, "main", &base, &data), None, "{role}: {data}");
        }
        for command in [
            pinned.clone(),
            format!("true && {pinned}"),
            format!("true; {pinned}"),
            format!("echo $({pinned})"),
            format!("echo \"$({pinned})\""),
            format!("bash -c '{pinned}'"),
            format!("sh -c '{pinned}'"),
        ] {
            assert_eq!(raw_merge(role, "main", &base, &command).as_deref(), Some("PRODUCTION_BATCH_QA_REQUIRED"), "{role}: {command}");
        }
    }
    assert_eq!(raw_merge("supervisor", "staging", &base, &pinned), None);
    assert!(ensure_deferred_close(&root, &task, Some(&source), None).is_err());
    // cas-0d3a: no strict sweep bundle beside the ledger.
    assert_eq!(code(receive(&anchor, &anchor, Some("unrelated.png")).unwrap_err()), "PRODUCTION_BATCH_QA_BROWSER_PASS_REQUIRED");
    let walked = sweep(&anchor);
    receive(&anchor, &anchor, Some(&walked)).unwrap();
    refused();
    assert_eq!(code(receive(&source, &anchor, Some(&walked)).unwrap_err()), "PRODUCTION_BATCH_QA_BUILD_MISMATCH");
    assert_eq!(code(receive(&source, &source, Some(&walked)).unwrap_err()), "PRODUCTION_BATCH_QA_BROWSER_PASS_REQUIRED");
    let walked = sweep(&source);
    assert_eq!(code(receive(&source, &source, None).unwrap_err()), "PRODUCTION_BATCH_QA_BROWSER_PASS_REQUIRED");
    assert_eq!(code(receive(&source, &source, Some("unrelated.png")).unwrap_err()), "PRODUCTION_BATCH_QA_BROWSER_PASS_REQUIRED");
    // GH #2831 (pulse-card): the walk is its own no-code task and its ledger covers only that
    // task; naming it records the receipt for every delivery the merge carries.
    receive_for(&owner.id, &source, &source, Some(&walked)).unwrap();
    admit().unwrap();
    for role in ["supervisor", "worker"] {
        assert_eq!(raw_merge(role, "main", &base, &pinned), None, "{role}");
    }
    let rest = "gh api -X PUT repos/{owner}/{repo}/pulls/7/merge -f merge_method=squash";
    assert_eq!(raw_merge("supervisor", "main", &base, &format!("{rest} -f sha={source}")), None);
    for command in [
        "gh pr merge 7 --squash".to_string(),
        format!("gh pr merge 7 --squash --match-head-commit {anchor}"),
        rest.to_string(),
        format!("{rest} -f sha={anchor}"),
        format!("{rest} -f sha={source} -f sha={source}"),
    ] {
        assert_eq!(raw_merge("supervisor", "main", &base, &command).as_deref(), Some("PRODUCTION_RAW_MERGE_PIN_REQUIRED"), "{command}");
    }
    let prepare = |candidate: &cas_store::ProductionCandidate| git(repo, &[
        "commit-tree", &candidate.tree, "-p", &candidate.base_sha, "-p", &candidate.source_sha,
        "-m", &format!("{}fixture", crate::mcp::tools::core::workflow::premerge_verification::CANDIDATE_COMMIT_PREFIX),
    ]);
    let synthetic = prepare(&candidate);
    let waiver_candidate = || production::candidate_for_waiver(&root, repo, &task, "main", &source);
    assert!(waiver_candidate().is_err(), "nothing prepared: the failing generator runs");
    git(repo, &["update-ref", "refs/cas/verification-candidates/prepared", &synthetic]);
    assert_eq!(waiver_candidate(), Ok(Some(candidate.clone())), "the prepared candidate is bound without regenerating");
    let walked = sweep(&synthetic);
    let receipt = receive(&synthetic, &synthetic, Some(&walked)).unwrap();
    let (ledger, _) = publish_walk(&artifacts, &root, repo, &owner, &task.id, &synthetic, Some(&walked));
    std::fs::write(repo.join("functional-only.png"), CAPTURE).unwrap();
    let annotation = serde_json::json!({"frame":walked, "sha256":"0".repeat(64), "verdict":"FAIL",
        "reviewer":"external-reviewer", "design":"hub-web/DESIGN.md", "ux":"confirmation checked",
        "applicable_states":["pending", "empty", "confirmation"], "state_evidence":{}});
    let body = format!("{}\n## Frame index\n- M01: functional-only.png\n\ndesign-ux-review: {annotation}\n", std::fs::read_to_string(&ledger).unwrap());
    std::fs::write(&ledger, &body).unwrap();
    let context = crate::artifacts::PublishContext {
        store: &artifacts, roots: crate::artifacts::paths::PublishRoots::new(&root, &repo.join("artifacts"), &owner.id),
        task_id: owner.id.clone(), cloud: None,
    };
    let artifact = crate::artifacts::publish(&context, &ledger).unwrap().artifact;
    let incomplete = prepare_receipt(&root, &recorder, "external-reviewer", &[task.id.clone()], &synthetic,
        &artifact.id, &ledger, cas_store::QA_BATCH_RECEIPT_SCHEMA).unwrap();
    cas_store::record_qa_batch_receipt(&root, &incomplete).unwrap();
    let evidence = frame_review::for_task(&root, &task.id).into_iter()
        .find(|entry| entry["ledger_artifact_id"] == artifact.id).unwrap();
    assert_eq!(evidence["evidence"]["counts"], serde_json::json!({
        "expected":3, "reviewed":1, "missing":2, "failed":1, "substituted":2, "missing_states":3, "invalid":0,
    }));
    assert!(evidence["evidence"]["frames"].as_array().unwrap().iter().any(|frame| frame["path"] == "functional-only.png"));
    assert_eq!(evidence["evidence"]["reviews"][0], annotation);
    assert_eq!(frame_review::for_ledger(&ledger), evidence["evidence"]);
    let events = cas_store::quality_events_for_task(&root, &task.id).unwrap();
    assert!(events.iter().any(|event| matches!(&event.payload, cas_store::QualityPayload::CheckRun {
        check_id, outcome: cas_store::CheckOutcome::Fail, ..
    } if check_id == "qa_frame_review_advisory")));
    assert!(tasks.get(&task.id).unwrap().notes.contains("\"missing_states\":3"));
    let assets = git(repo, &["rev-parse", &format!("{synthetic}:hub-web/dist")]);
    assert_eq!(receipt.production_asset_hash.as_deref(), Some(assets.as_str()));
    production::admit(&root, repo, "main", &candidate, Some(&synthetic), None).unwrap();
    assert!(ensure_deferred_close(&root, &task, Some(&source), None).is_err());
    let set_main = |to: &str| for reference in ["refs/heads/main", "refs/remotes/origin/main"] {
        git(repo, &["update-ref", reference, to]);
    };
    let admit_at = |base_sha: &str| {
        let candidate = production::merge_tree_candidate(repo, base_sha, &source).unwrap();
        let head = prepare(&candidate);
        assert_ne!(head, synthetic);
        production::admit(&root, repo, "main", &candidate, Some(&head), None)
    };
    let advance = |parent: &str, file: &str| {
        git(repo, &["checkout", "-q", "--detach", parent]);
        std::fs::write(repo.join(file), "changed\n").unwrap();
        git(repo, &["add", file]);
        git(repo, &["commit", "-qm", "advance production"]);
        let revision = git(repo, &["rev-parse", "HEAD"]);
        git(repo, &["checkout", "-q", "factory/worker"]);
        revision
    };
    // A new prepared candidate keeps the old walk when its source and rendered assets match.
    let moved = advance(&base, "engine.rs");
    set_main(&moved);
    admit_at(&moved).unwrap();
    // cas-60c55: a candidate walked on the old base is still recorded once main has moved without
    // a rendered change; the receipt keeps the base it walked and names the one it was carried to.
    let carried = receive(&synthetic, &synthetic, Some(&walked)).unwrap();
    assert_eq!(carried.production_candidate, Some(candidate.clone()));
    assert_eq!(carried.production_carry, Some(cas_store::ProductionCarry {
        base_sha: moved.clone(), changed_paths: git(repo, &["diff", "--name-only", "--no-renames", &base, &moved]).lines().count(),
    }));
    assert_eq!(raw_merge("supervisor", "main", &moved, &pinned), None);
    git(repo, &["checkout", "-q", "main"]);
    git(repo, &["merge", "--no-ff", "-m", "land onto the moved base", "factory/worker"]);
    let landing = git(repo, &["rev-parse", "HEAD"]);
    git(repo, &["checkout", "-q", "factory/worker"]);
    set_main(&landing);
    assert_eq!(production::integrated_candidate(&root, repo, "main", &carried), Some(landing));
    // The main JS asset alone can change while the source paths and markup stay fixed.
    let changed_asset = advance(&moved, "hub-web/dist/app.js");
    set_main(&changed_asset);
    let assets = git(repo, &["rev-parse", &format!("{changed_asset}:hub-web/dist")]);
    let error = admit_at(&changed_asset).unwrap_err();
    assert!(error.split_ascii_whitespace().any(|field| field == format!("walk_asset_hash={assets}")), "{error}");
    assert_eq!(code(error), "PRODUCTION_BATCH_QA_REQUIRED");
    assert_eq!(raw_merge("supervisor", "main", &changed_asset, &pinned).as_deref(), Some("PRODUCTION_BATCH_QA_REQUIRED"));
    // A rendered path changed under the walk: refused at admission and at recording, and each
    // refusal names it.
    let restyled = advance(&moved, "restyle.html");
    set_main(&restyled);
    let error = admit_at(&restyled).unwrap_err();
    assert!(error.split_ascii_whitespace().any(|field| field == "drifted_paths=restyle.html"), "{error}");
    assert_eq!(code(error), "PRODUCTION_BATCH_QA_REQUIRED");
    let error = receive(&synthetic, &synthetic, Some(&walked)).unwrap_err();
    assert!(error.split_ascii_whitespace().any(|field| field == "drifted_paths=restyle.html"), "{error}");
    assert_eq!(code(error), "PRODUCTION_BATCH_QA_CANDIDATE_UNRESOLVED");
    assert_eq!(raw_merge("supervisor", "main", &restyled, &pinned).as_deref(), Some("PRODUCTION_BATCH_QA_REQUIRED"));
    set_main(&base);
    git(repo, &["checkout", "-q", "main"]);
    git(repo, &["merge", "--no-ff", "-m", "land the checked tree", "factory/worker"]);
    let landed = git(repo, &["rev-parse", "HEAD"]);
    production::validate_landing(repo, &candidate, &synthetic, &landed, &base).unwrap();
    let receipt = satisfying_deferred_receipt(&root, &task, repo, "main", &landed).unwrap().unwrap();
    assert_eq!(receipt.staging_sha, synthetic);
    ensure_deferred_close(&root, &task, Some(&landed), None).unwrap();
    crate::qa_pass::sync::record_batch(&root, &receipt).unwrap();
    let mut task = tasks.get(&task.id).unwrap();
    let synced = crate::qa_pass::sync::take(&mut task.notes, &task.id);
    git(repo, &["push", "-q", "origin", "main"]);
    let peer = tempfile::tempdir().unwrap();
    git(peer.path(), &["clone", "-q", "-b", "main", origin.path().to_str().unwrap(), "."]);
    let peer_root = crate::store::init_cas_dir(peer.path()).unwrap();
    std::fs::copy(root.join("config.toml"), peer_root.join("config.toml")).unwrap();
    crate::store::open_task_store(&peer_root).unwrap().add(&task).unwrap();
    crate::qa_pass::sync::import(&peer_root, &task, &synced).unwrap();
    cas_store::defer_qa_batch_evidence(&peer_root, &task.id, &anchor).unwrap();
    assert!(!Command::new("git").arg("-C").arg(peer.path()).args(["cat-file", "-e", &synthetic]).output().unwrap().status.success());
    assert_eq!(satisfying_deferred_receipt(&peer_root, &task, peer.path(), "main", &landed)
        .unwrap().unwrap().staging_sha, synthetic);
    ensure_deferred_close(&peer_root, &task, Some(&landed), None).unwrap();
}
