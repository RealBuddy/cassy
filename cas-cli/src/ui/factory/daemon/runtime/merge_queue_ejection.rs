//! cas-fd0a: the merge-queue ejection wake. The CI watcher (cas-0f05) sees a
//! tracked PR leave the queue; the supervisor gets one typed wake naming the
//! PR and the failing job. cas-e369's diagnosis and automatic re-enqueue are
//! retired: a person decides what an ejection means (rule-176 (5)).
//! cas-dab7: the one exception is an exit the PR's code did not cause (the
//! runner was lost, a download failed in transit, or the check timed out);
//! it is requeued once per head, and a second exit reaches a person as before.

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
    logs: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<u64, FailedLogEvidence>>>,
    annotations: std::sync::Arc<std::sync::Mutex<std::collections::HashMap<u64, Vec<String>>>>,
}

#[derive(Clone)]
struct FailedLogEvidence {
    tests: Vec<String>,
    download_exit: Option<u8>,
}

fn transport_download_exit(log: &str) -> Option<u8> {
    use super::ci_watch::log_text;

    let mut lines = log.lines().peekable();
    while let Some(line) = lines.next() {
        if !line.contains("curl: (") {
            continue;
        }
        let text = log_text(line);
        let Some((code, detail)) = text.trim().strip_prefix("curl: (").and_then(|text| text.split_once(')'))
        else {
            continue;
        };
        let retryable = match code {
            "5" | "6" | "7" | "16" | "18" | "28" | "52" | "55" | "56" | "92" => true,
            "22" => matches!(detail.split_whitespace().last().and_then(|word| word.parse::<u16>().ok()),
                Some(408 | 425 | 429 | 500..=599 | 618)),
            _ => false,
        };
        if retryable && lines.peek().is_some_and(|next| {
            line.splitn(3, '\t').take(2).eq(next.splitn(3, '\t').take(2))
                && log_text(next).trim() == format!("##[error]Process completed with exit code {code}.")
        }) {
            return code.parse().ok();
        }
    }
    None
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

    fn log_evidence(&self, transport: &dyn CiTransport, run_id: u64) -> Option<FailedLogEvidence> {
        Self::remember(&self.logs, run_id, || {
            let log = transport.failed_log(run_id).ok()?.unwrap_or_default();
            Some(FailedLogEvidence {
                tests: super::ci_watch::failing_tests(&log).take(10).collect(),
                download_exit: transport_download_exit(&log),
            })
        })
    }

    /// "job › step" of the failed merge_group run, when GitHub names one, plus
    /// the failing tests its log names (cas-25ce: they become the worker's
    /// change request). Lookup errors degrade to `None`; the wake is sent
    /// either way.
    pub(crate) fn failing_job(&self, transport: &dyn CiTransport, run_id: Option<u64>) -> Option<String> {
        let run_id = run_id?;
        Self::remember(&self.named, run_id, || {
            let job = self.job(transport, run_id)?;
            let mut named = match job.step {
                Some(step) => format!("{} › {step}", job.name),
                None => job.name,
            };
            if let Some(FailedLogEvidence { tests, .. }) = self.log_evidence(transport, run_id)
                && !tests.is_empty()
            {
                named.push_str(&format!(" (failing tests: {})", tests.join(", ")));
            }
            Some(named)
        })
    }

    /// cas-bc25: the structured names behind [`Self::failing_job`], once it ran.
    pub(crate) fn failing_test_names(&self, run_id: Option<u64>) -> Vec<String> {
        run_id.and_then(|id| Some(self.logs.lock().ok()?.get(&id)?.tests.clone())).unwrap_or_default()
    }

    /// cas-dab7: why a queue exit is the runner's fault rather than the PR's,
    /// or `None`. Only a queue exit of a known head whose run names no
    /// failing test qualifies: GitHub removed it for `checks_timed_out`, or
    /// its failed log shows a transport-level download exit or a runner annotation.
    pub(crate) fn infra_cause(&self, transport: &dyn CiTransport, ejection: &MergeQueueEjection) -> Option<String> {
        /// Runner loss or cancellation, in GitHub's annotation wording.
        const INFRA: [&str; 4] = [
            "lost communication with the server",
            "received a shutdown signal",
            "exceeded the maximum execution time",
            "exit code 143",
        ];
        if !ejection.occurrence.starts_with("queue-exit:")
            || ejection.head_sha.is_empty()
        {
            return None;
        }
        let evidence = ejection.failed_run_id.and_then(|run| self.log_evidence(transport, run));
        if evidence.as_ref().is_some_and(|evidence| !evidence.tests.is_empty()) {
            return None;
        }
        if ejection.removal_reason.as_deref() == Some("checks_timed_out") {
            return Some("the merge queue's check timed out".to_string());
        }
        let run_id = ejection.failed_run_id?;
        if let Some(code) = evidence.and_then(|evidence| evidence.download_exit) {
            return Some(format!("CI download failed in transit (curl exit {code})"));
        }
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
                "PR #{} re-entered the merge queue automatically after an infra-only exit ({cause}); a second exit at this head will be relayed. {marker}",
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
