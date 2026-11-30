//! cas-fd0a: the merge-queue ejection wake. The CI watcher (cas-0f05) sees a
//! tracked PR leave the queue; the supervisor gets one typed wake naming the
//! PR and the failing job. cas-e369's diagnosis and automatic re-enqueue are
//! retired: a person decides what an ejection means (rule-176 (5)).
//! cas-dab7: the one exception is an exit the PR's code did not cause (the
//! runner was lost or the queue's check timed out); it is requeued once per
//! head, and a second exit on that head reaches a person as before.
//! cas-e722: a job timeout, or failing tests that are all known flakes,
//! qualify too.

use std::path::Path;

use super::ci_watch::{AwaitingMergeDelivery, CiTransport, CiWatchError, MergeQueueEjection, SupervisorPr};

/// Parked deliveries whose PR GitHub has not yet been seen merging.
/// cas-c24e: a recorded merge is final, and in batch QA a merged delivery
/// stays AwaitingMerge until the release verdict; polling its PR every tick
/// was the factory's largest GitHub GraphQL cost.
pub(crate) fn awaiting_merge_deliveries(cas_dir: &Path) -> Vec<AwaitingMergeDelivery> {
    crate::store::open_task_store_cached(cas_dir)
        .ok()
        .and_then(|store| store.list(Some(cas_types::TaskStatus::AwaitingMerge)).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|task| {
            task.deliverables.delivery_pr_merge_commit.is_none()
                || task.deliverables.delivery_pr_merged_at.is_none()
        })
        .filter_map(|task| {
            let worker = task.assignee?;
            // GH #2282: every configured target, not only main.
            task.deliverables.work_target.as_ref()?;
            let branch = task
                .deliverables
                .parked_branch
                .or(task.branch)
                .unwrap_or_else(|| format!("factory/{worker}"));
            Some(AwaitingMergeDelivery {
                task_id: task.id,
                worker,
                branch,
                branch_tip: task.deliverables.factory_branch_anchor,
                pr_number: task.deliverables.delivery_pr_number,
            })
        })
        .collect()
}

/// Open epics whose `epic/` branch the supervisor queues as a PR.
pub(crate) fn supervisor_prs(cas_dir: &Path) -> Vec<SupervisorPr> {
    use cas_types::TaskStatus;
    let Ok(store) = crate::store::open_task_store_cached(cas_dir) else {
        return Vec::new();
    };
    [
        TaskStatus::Open,
        TaskStatus::InProgress,
        TaskStatus::Blocked,
        TaskStatus::AwaitingMerge,
    ]
    .into_iter()
    .flat_map(|status| store.list(Some(status)).unwrap_or_default())
    .filter(|task| task.task_type == cas_types::TaskType::Epic)
    .filter_map(|task| {
        let branch = task.branch.filter(|branch| branch.starts_with("epic/"))?;
        Some(SupervisorPr {
            task_id: task.id,
            branch,
        })
    })
    .collect()
}

/// cas-f2ea: failed-run lookups the CI watcher keeps across polls, so a
/// repeat ejection reuses its job and log instead of downloading them every
/// poll. Only successful lookups are kept; an error retries next poll.
#[derive(Clone, Default)]
pub(crate) struct FailedRunLookups {
    jobs: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<u64, super::ci_watch::FailedJob>>>,
    named: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<u64, String>>>,
    tests: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<u64, Vec<String>>>>,
    annotations: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<u64, Vec<String>>>>,
    flakes: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<u64, Vec<String>>>>,
}

impl FailedRunLookups {
    /// Runs remembered before the oldest are forgotten.
    const CAPACITY: usize = 256;

    fn remember<V: Clone>(
        map: &std::sync::Mutex<std::collections::HashMap<u64, V>>,
        run_id: u64,
        lookup: impl FnOnce() -> Option<V>,
    ) -> Option<V> {
        if let Some(value) = map.lock().ok()?.get(&run_id).cloned() {
            return Some(value);
        }
        let value = lookup()?;
        if let Ok(mut map) = map.lock() {
            if map.len() >= Self::CAPACITY {
                let oldest = *map.keys().min().expect("non-empty");
                map.remove(&oldest);
            }
            map.insert(run_id, value.clone());
        }
        Some(value)
    }

    fn job(&self, transport: &dyn CiTransport, run_id: u64) -> Option<super::ci_watch::FailedJob> {
        Self::remember(&self.jobs, run_id, || transport.failed_job_detail(run_id).ok().flatten())
    }

    /// "job › step" of the failed merge_group run, when GitHub names one, plus
    /// the failing tests its log names (cas-25ce: they become the worker's
    /// change request). Lookup errors degrade to `None`; the wake is sent
    /// either way.
    pub(crate) fn failing_job(&self, transport: &dyn CiTransport, run_id: Option<u64>) -> Option<String> {
        /// Enough names to batch the repair; the run log holds the rest.
        const TESTS: usize = 10;
        let run_id = run_id?;
        Self::remember(&self.named, run_id, || {
            let job = self.job(transport, run_id)?;
            let mut named = match job.step {
                Some(step) => format!("{} › {step}", job.name),
                None => job.name,
            };
            let log = transport.failed_log(run_id).ok().flatten().unwrap_or_default();
            let tests: Vec<_> = super::ci_watch::failing_tests(&log).take(TESTS).collect();
            if !tests.is_empty() {
                named.push_str(&format!(" (failing tests: {})", tests.join(", ")));
                if let Ok(mut recorded) = self.tests.lock() {
                    recorded.insert(run_id, tests);
                }
            }
            Some(named)
        })
    }

    /// cas-bc25: the structured names behind [`Self::failing_job`], once it ran.
    pub(crate) fn failing_test_names(&self, run_id: Option<u64>) -> Vec<String> {
        run_id.and_then(|id| self.tests.lock().ok()?.get(&id).cloned()).unwrap_or_default()
    }

    /// cas-dab7: why a queue exit is not the PR's fault, or `None`. Only a
    /// queue exit of a known head qualifies. With failing tests named, every
    /// one must be a known flake (cas-e722). With none, GitHub removed it for
    /// `checks_timed_out`, or its run carries a runner-infrastructure or job
    /// timeout annotation.
    pub(crate) fn infra_cause(&self, transport: &dyn CiTransport, ejection: &MergeQueueEjection) -> Option<String> {
        /// Runner loss or cancellation, in GitHub's annotation wording.
        const INFRA: [&str; 4] = [
            "lost communication with the server",
            "received a shutdown signal",
            super::ci_watch::JOB_TIMEOUT,
            "exit code 143",
        ];
        if !ejection.occurrence.starts_with("queue-exit:") || ejection.head_sha.is_empty() {
            return None;
        }
        let tests = self.failing_test_names(ejection.failed_run_id);
        if !tests.is_empty() {
            let run_id = ejection.failed_run_id?;
            let known = Self::remember(&self.flakes, run_id, || {
                transport.known_flaky_tests(run_id, ejection.pr_number, &tests).ok()
            })?;
            return tests.iter().all(|test| known.contains(test))
                .then(|| format!("known flaky test(s) {}", tests.join(", ")));
        }
        if ejection.removal_reason.as_deref() == Some("checks_timed_out") {
            return Some("the merge queue's check timed out".to_string());
        }
        let run_id = ejection.failed_run_id?;
        let annotations = Self::remember(&self.annotations, run_id, || transport.failed_job_annotations(run_id).ok())?;
        annotations.into_iter().find(|message| INFRA.iter().any(|infra| message.contains(infra)))
            .map(|message| message.split(". ").next().unwrap_or_default().trim_end_matches('.').to_string())
    }

    /// cas-25ce/cas-f2ea: whether the merge-group entry ahead may have caused
    /// this failure, so it must not spend the task's repair cycle: it failed
    /// the same job, or it is still running or unreadable. Only an entry
    /// ahead that is clear, or that failed a different job, lets it count.
    pub(crate) fn ahead_may_be_cause(
        &self,
        transport: &dyn CiTransport,
        run_id: Option<u64>,
        ahead: super::ci_watch::AheadEntry,
    ) -> bool {
        use super::ci_watch::AheadEntry;
        let (Some(run_id), AheadEntry::Failed(ahead_run_id)) = (run_id, ahead) else {
            return ahead == AheadEntry::Unknown;
        };
        match (self.job(transport, run_id), self.job(transport, ahead_run_id)) {
            (Some(own), Some(ahead)) => own.name == ahead.name,
            _ => true,
        }
    }
}

/// cas-dab7: requeue each runner-caused queue exit once per PR head and
/// return the ejections still owed a wake. The task note records the exit
/// it requeued, so a repeat poll of that exit stays quiet and a second exit
/// on the same head is relayed. A failed requeue is relayed.
pub(crate) fn requeue_infra_exits(
    cas_dir: &Path,
    ejections: Vec<(MergeQueueEjection, Option<String>, bool)>,
    mut requeue: impl FnMut(u64, &str) -> Result<(), CiWatchError>,
) -> Vec<(MergeQueueEjection, Option<String>, bool)> {
    ejections
        .into_iter()
        .filter(|(ejection, _, _)| {
            let Some(cause) = ejection.infra_cause.as_deref() else { return true };
            let Ok(store) = crate::store::open_task_store_cached(cas_dir) else { return true };
            let Ok(task) = store.get(&ejection.task_id) else { return true };
            let head = format!("(merge-queue-requeue pr={} head={} ", ejection.pr_number, ejection.head_sha);
            let marker = format!("{head}occurrence={})", ejection.occurrence);
            if task.notes.contains(&marker) {
                return false;
            }
            if task.notes.contains(&head) {
                return true;
            }
            if let Err(error) = requeue(ejection.pr_number, &ejection.head_sha) {
                tracing::warn!(task_id = %ejection.task_id, pr = ejection.pr_number, %error, "cas-dab7: infra-only queue exit not requeued");
                return true;
            }
            let _ = store.append_note(&ejection.task_id, &format!(
                "PR #{} re-entered the merge queue automatically after an exit its diff did not cause ({cause}); a second exit at this head will be relayed. {marker}",
                ejection.pr_number,
            ));
            tracing::info!(task_id = %ejection.task_id, pr = ejection.pr_number, %cause, "cas-dab7: requeued infra-only queue exit");
            false
        })
        .collect()
}

#[cfg(test)]
#[path = "merge_queue_ejection_tests.rs"]
mod tests;
