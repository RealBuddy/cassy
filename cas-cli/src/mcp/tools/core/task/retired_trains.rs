use std::path::Path;

use cas_types::{DependencyType, Task, TaskStatus, TaskType};

pub(crate) const RELEASE_TRAIN_LABEL: &str = "release-train";

pub(crate) fn is_release_train(task: &Task) -> bool {
    task.task_type == TaskType::Epic
        && (task.labels.iter().any(|label| label == RELEASE_TRAIN_LABEL)
            || task
                .effective_epic_branch()
                .is_some_and(|branch| branch.starts_with("epic/release-train-")))
}

pub(crate) fn retire(root: &Path, actor: &str) -> anyhow::Result<serde_json::Value> {
    let store = crate::store::open_task_store(root)?;
    let trains: Vec<_> = store
        .list(None)?
        .into_iter()
        .filter(|task| is_release_train(task) && !task.is_terminal())
        .collect();
    let mut moved = Vec::new();
    let mut retired = Vec::new();
    for train in trains {
        let children = store.get_subtasks(&train.id)?;
        for current in children.into_iter().filter(|task| !task.is_terminal()) {
            let mut task = current.clone();
            let mut target = task
                .deliverables
                .work_target
                .clone()
                .or_else(|| train.deliverables.work_target.clone())
                .ok_or_else(|| anyhow::anyhow!("{} has no repository selector", task.id))?;
            target.target_branch = "main".into();
            let marker = format!("RETIRED_TRAIN:{}", train.id);
            if !task.notes.lines().any(|line| line.starts_with(&marker)) {
                let previous = task.deliverables.work_target.clone();
                task.deliverables
                    .record_prior_work_target(previous.as_ref());
                task.deliverables.work_target = Some(target.clone());
                task.deliverables.work_target_pinned = true;
                if let Some(mut start) = task.deliverables.factory_branch_start.clone() {
                    start.work_target = target;
                    super::rebind::rebind_start(
                        &mut task,
                        start,
                        actor,
                        "release trains retired; target main",
                        super::rebind::StartAudit::Note,
                    );
                }
                task.notes.push_str(&format!("\n{marker} DECISION by {actor}: release trains superseded; delivery targets main through the merge queue.\n"));
                task.updated_at = chrono::Utc::now();
                if current.status == TaskStatus::AwaitingMerge
                    || current.pending_verification
                    || current.pending_worktree_merge
                {
                    task.status = TaskStatus::Open;
                    task.pending_verification = false;
                    task.pending_worktree_merge = false;
                    let merged = cas_store::get_latest_worker_delivery(root, &task.id)?
                        .is_some_and(|(_, delivery)| {
                            matches!(
                                delivery.state,
                                cas_types::WorkerDeliveryState::Merged
                                    | cas_types::WorkerDeliveryState::CloseReady
                            )
                        });
                    if merged {
                        cas_store::correct_parked_delivery_proof_targets(
                            root,
                            &task,
                            current.updated_at,
                            actor,
                            "release trains retired; target main",
                        )?;
                    } else {
                        cas_store::correct_parked_delivery_proof_scope(
                            root,
                            &task,
                            current.updated_at,
                            actor,
                            "release trains retired; target main",
                        )?;
                    }
                } else {
                    store.update_if_current(&task, &current)?;
                }
            }
            crate::store::publish_direct_task_write(root, &task.id).map_err(anyhow::Error::msg)?;
            store.remove_dependency_of_type(&task.id, &train.id, DependencyType::ParentChild)?;
            moved.push(task.id);
        }
        let current = store.get(&train.id)?;
        let mut task = current.clone();
        task.status = TaskStatus::Cancelled;
        task.terminal_outcome = Some(cas_types::TaskTerminalOutcome::Cancelled {
            superseded_by: None,
        });
        task.closed_at = Some(chrono::Utc::now());
        task.notes.push_str(&format!("\nDECISION by {actor}: superseded by main and its merge queue; all open children migrated.\n"));
        store.update_if_current(&task, &current)?;
        retired.push(task.id);
    }
    let mut config = crate::config::Config::load(root)?;
    config.set("factory.release_train", "false")?;
    config.save(root)?;
    Ok(serde_json::json!({"target":"main", "migrated":moved, "superseded":retired}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cas_types::WorkTarget;

    fn git(repo: &Path, args: &[&str]) -> String {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap().trim().to_string()
    }

    fn init_repo(repo: &Path) {
        git(repo, &["init", "-b", "main"]);
        git(repo, &["config", "user.name", "Fixture"]);
        git(repo, &["config", "user.email", "fixture@example.test"]);
        git(repo, &["commit", "--allow-empty", "-m", "landed"]);
        git(repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    }

    #[test]
    fn retires_all_open_trains_and_children_once() {
        let _env = crate::test_support::TestEnvGuard::temp_home();
        let temp = tempfile::tempdir().unwrap();
        init_repo(temp.path());
        let root = crate::store::init_cas_dir(temp.path()).unwrap();
        std::fs::write(
            root.join("config.toml"),
            "[project]\ncanonical_id=\"fixture\"\n[factory]\nrelease_train=true\n",
        )
        .unwrap();
        let store = crate::store::open_task_store(&root).unwrap();
        for (n, status) in [
            TaskStatus::Open,
            TaskStatus::InProgress,
            TaskStatus::Blocked,
            TaskStatus::AwaitingMerge,
            TaskStatus::AwaitingMerge,
        ]
        .into_iter()
        .enumerate()
        {
            let mut train = Task::new(format!("cas-tr{n}"), format!("Old train {n}"));
            train.task_type = TaskType::Epic;
            train.labels = vec![RELEASE_TRAIN_LABEL.into(), "release-train-cut".into()];
            train.branch = Some(format!("epic/release-train-{n}"));
            git(temp.path(), &["branch", train.branch.as_deref().unwrap()]);
            train.deliverables.work_target = Some(WorkTarget {
                repo_selector: "project:fixture".into(),
                target_branch: "main".into(),
            });
            store.add(&train).unwrap();
            let mut child = Task::new(format!("cas-child{n}"), "Delivery".into());
            child.status = status;
            child.deliverables.work_target = Some(WorkTarget {
                repo_selector: "project:fixture".into(),
                target_branch: train.branch.clone().unwrap(),
            });
            if status == TaskStatus::AwaitingMerge {
                child.pending_worktree_merge = true;
                child.deliverables.factory_branch_anchor = Some("b".repeat(40));
                child.deliverables.factory_branch_start = Some(cas_types::FactoryBranchStart {
                    branch: "factory/worker".into(),
                    assignee: "worker".into(),
                    base_sha: "a".repeat(40),
                    work_target: child.deliverables.work_target.clone().unwrap(),
                });
            }
            store
                .create_atomic(&child, &[], Some(&train.id), None)
                .unwrap();
            if status == TaskStatus::AwaitingMerge {
                let receipt = cas_store::build_worker_completion_receipt(
                    &cas_types::WorkerCompletionReceiptInput {
                        task_id: child.id.clone(),
                        worker_agent_id: "worker".into(),
                        repo_selector: "project:fixture".into(),
                        source_branch: "factory/worker".into(),
                        commit_sha: "b".repeat(40),
                        merge_base_sha: "a".repeat(40),
                        target_branch: train.branch.clone().unwrap(),
                        target_sha: "a".repeat(40),
                        proof_reference: "fixture".into(),
                        scope_summary: "delivery".into(),
                        artifact_path: None,
                    },
                    "worker",
                    chrono::Utc::now(),
                );
                let state = if n == 3 {
                    cas_types::WorkerDeliveryState::AwaitingMerge
                } else {
                    cas_types::WorkerDeliveryState::Merged
                };
                cas_store::create_worker_delivery(&root, &receipt, state, "supervisor").unwrap();
            }
        }
        git(temp.path(), &["checkout", "epic/release-train-0"]);
        git(temp.path(), &["commit", "--allow-empty", "-m", "unlanded"]);
        assert_eq!(
            git(
                temp.path(),
                &["rev-list", "--count", "origin/main..epic/release-train-0"]
            ),
            "1"
        );
        let first = retire(&root, "supervisor").unwrap();
        eprintln!(
            "REPRO: train cas-tr0 is one commit ahead of origin/main; retire returned {first}"
        );
        assert_eq!(first["migrated"].as_array().unwrap().len(), 5);
        assert_eq!(first["superseded"].as_array().unwrap().len(), 5);
        let before = serde_json::to_value(store.list(None).unwrap()).unwrap();
        for task in store.list(None).unwrap() {
            if is_release_train(&task) {
                assert!(task.is_terminal());
            } else {
                assert_eq!(
                    task.deliverables
                        .work_target
                        .as_ref()
                        .unwrap()
                        .target_branch,
                    "main"
                );
                if let Some(start) = task.deliverables.factory_branch_start.as_ref() {
                    assert_eq!(
                        start.work_target,
                        task.deliverables.work_target.clone().unwrap()
                    );
                    assert_eq!(start.base_sha, "a".repeat(40));
                    assert_eq!(
                        task.deliverables.factory_branch_anchor,
                        Some("b".repeat(40))
                    );
                    assert_eq!(task.status, TaskStatus::Open);
                    assert!(!task.pending_worktree_merge);
                    let (receipt, delivery) =
                        cas_store::get_latest_worker_delivery(&root, &task.id)
                            .unwrap()
                            .unwrap();
                    assert_ne!(receipt.target_branch, "main");
                    assert_eq!(
                        delivery.state,
                        if task.id == "cas-child3" {
                            cas_types::WorkerDeliveryState::Stale
                        } else {
                            cas_types::WorkerDeliveryState::Merged
                        }
                    );
                }
                assert!(store.get_parent_epic(&task.id).unwrap().is_none());
                assert_eq!(
                    task.notes
                        .lines()
                        .filter(|line| line.starts_with("RETIRED_TRAIN:"))
                        .count(),
                    1
                );
            }
        }
        assert!(
            retire(&root, "supervisor").unwrap()["migrated"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            serde_json::to_value(store.list(None).unwrap()).unwrap(),
            before
        );
        assert!(
            !crate::config::Config::load(&root)
                .unwrap()
                .factory()
                .release_train
        );
    }
}
