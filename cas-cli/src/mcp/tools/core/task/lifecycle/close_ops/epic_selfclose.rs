//! cas-fe25: an epic whose last child just closed closes itself.
//!
//! The close is the ordinary epic close, run as the live supervisor that closed
//! the child: no override, no waiver. A refusal leaves the epic open and sends
//! the epic's owner one notice carrying the refusal that names the gap.
use super::*;
use sha2::{Digest, Sha256};
use std::future::Future;
use std::pin::Pin;
use std::time::{Duration, Instant};

/// The epic gate is resumable: each attempt proves more children until the
/// refusal stops changing or one of these bounds ends the run.
const MAX_ATTEMPTS: usize = 16;
const MAX_ELAPSED: Duration = Duration::from_secs(40);

impl CasCore {
    /// Whether `owner` ended its session and `successor` claimed its restart
    /// handoff, the rule that lets a restarted supervisor keep its epics.
    pub(super) fn claimed_handoff_evidence(
        &self,
        successor: &cas_types::Agent,
        owner: &str,
    ) -> Option<String> {
        let owner = owner.trim();
        cas_store::SqliteAgentStore::open(&self.cas_root)
            .ok()?
            .supervisor_handoffs_claimed_by(successor)
            .ok()?
            .into_iter()
            .find(|end| {
                end.agent_id.trim() == owner
                    || end.name.trim() == owner
                    || end.factory_session.as_deref().is_some_and(|session| session.trim() == owner)
            })
            .map(|end| {
                format!(
                    "`{}` ({}) ended its session ({}) and `{}` claimed its restart handoff",
                    end.name, end.agent_id, end.reason, successor.name
                )
            })
    }

    /// Close the epic `child_id` belongs to when `child_id` is closed and
    /// every sibling is terminal. Boxed because the epic close it runs ends in
    /// this same call.
    pub(crate) fn autoclose_parent_epic<'a>(
        &'a self,
        child_id: &'a str,
    ) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            let Ok(store) = self.open_task_store() else { return };
            let Ok(Some(epic)) = store.get_parent_epic(child_id) else { return };
            if epic.task_type != TaskType::Epic
                || epic.is_terminal()
                || crate::qa_batch::release_close::parent_authority(&self.cas_root, &epic.id).is_some()
                || !store.get(child_id).is_ok_and(|child| child.status == TaskStatus::Closed)
                || !store
                    .get_subtasks(&epic.id)
                    .is_ok_and(|children| !children.is_empty() && children.iter().all(Task::is_terminal))
                || self.resolve_live_supervisor_authority().is_err()
            {
                return;
            }
            // An unresolved default branch, or an epic branch still waiting for
            // its merge, is not a gap the close can name: manual close would
            // meet the same thing, and the merge is the supervisor's step.
            let Ok(repo) = resolve_close_gate_repo_root(&self.cas_root) else { return };
            if resolve_close_gate_default_branch(&repo).is_err()
                || matches!(
                    epic_shipping(&repo, epic.branch.as_deref(), None),
                    EpicShipping::Unshipped { .. }
                )
            {
                return;
            }
            let started = Instant::now();
            let mut previous: Option<String> = None;
            for _ in 0..MAX_ATTEMPTS {
                let request = TaskCloseRequest {
                    id: epic.id.clone(),
                    reason: Some(
                        "Every child task is closed and its delivery is on the default branch.".into(),
                    ),
                    commit_receipt: None,
                    supervisor_override: None,
                    no_delivery: None,
                    stranded_branch_override: None,
                    search_manifest: None,
                };
                let response = as_cassy_merge_close(crate::async_runtime::heap_future(|| {
                    self.cas_task_close(Parameters(request))
                }))
                .await;
                let (refused, text) = match response {
                    Ok(response) => (
                        response.is_error == Some(true),
                        response
                            .content
                            .iter()
                            .filter_map(|content| match content {
                                rmcp::model::ContentBlock::Text(text) => Some(text.text.as_str()),
                                _ => None,
                            })
                            .collect::<Vec<_>>()
                            .join("\n"),
                    ),
                    Err(error) => (true, error.message.to_string()),
                };
                let waiting_on_review = cas_store::get_latest_verification_dispatch(&self.cas_root, &epic.id)
                    .ok()
                    .flatten()
                    .is_some_and(|dispatch| {
                        matches!(
                            dispatch.state,
                            cas_types::VerificationDispatchState::Pending
                                | cas_types::VerificationDispatchState::Claimed
                        )
                    });
                if !refused
                    || waiting_on_review
                    || store.get(&epic.id).is_ok_and(|current| current.is_terminal())
                {
                    return;
                }
                if previous.as_deref() == Some(text.as_str()) || started.elapsed() >= MAX_ELAPSED {
                    previous = Some(text);
                    break;
                }
                previous = Some(text);
            }
            if let Some(gap) = previous {
                self.notify_epic_close_held(&epic, &gap);
            }
        })
    }

    /// One notice per epic and refusal: a supervisor restart or a repeated
    /// close of the same child does not repeat it.
    fn notify_epic_close_held(&self, epic: &Task, gap: &str) {
        let Ok(agents) = self.open_agent_store().and_then(|store| {
            store.list(None).map_err(|error| Self::error(ErrorCode::INTERNAL_ERROR, error.to_string()))
        }) else {
            return;
        };
        let gap: String = gap.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(900).collect();
        let digest = Sha256::digest(gap.as_bytes());
        let occurrence = format!(
            "{}:{}",
            epic.id,
            digest.iter().take(6).map(|byte| format!("{byte:02x}")).collect::<String>()
        );
        let recipient =
            crate::supervisor_notices::resolve(&agents, epic.epic_verification_owner.as_deref(), None);
        if let Err(error) = crate::supervisor_notices::enqueue_once(
            &self.cas_root,
            &recipient,
            "epic_close_held",
            &format!("Epic {} did not close itself after its last child closed: {gap}", epic.id),
            &occurrence,
            Some(serde_json::json!({ "task_id": epic.id })),
        ) {
            tracing::warn!(task_id = %epic.id, %error, "epic close notice not queued");
        }
    }
}
