use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use rmcp::model::{CallToolResult, ContentBlock, ErrorCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::{CasService, mutation_receipt::Receipt};

type ToolResult = Result<CallToolResult, rmcp::ErrorData>;
type Joined = Result<ToolResult, tokio::task::JoinError>;

pub(super) enum Admission {
    Start(MutationResponseReceipt),
    Replay(CallToolResult),
}

#[derive(Deserialize, Serialize)]
struct SpawnDispatch {
    receipt_id: String,
    fingerprint: String,
}

/// What the receipt answers for: a merge, a spawn admission or (cas-c475,
/// GH #2323) a supervisor test-receipt record.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Merge,
    Spawn,
    Record,
}

#[derive(Clone)]
pub(super) struct MutationResponseReceipt {
    id: String,
    path: PathBuf,
    task: Option<String>,
    source: Option<String>,
    kind: Kind,
}

impl MutationResponseReceipt {
    pub(super) fn begin(root: &Path, arguments: Option<&serde_json::Map<String, Value>>, kind: Kind) -> io::Result<Admission> {
        let spawn = kind == Kind::Spawn;
        let get = |key| arguments.and_then(|args| args.get(key)).and_then(Value::as_str).map(str::to_string);
        if kind == Kind::Record {
            return Self::begin_record(root, get("task_id"), get("payload"));
        }
        let id = uuid::Uuid::new_v4().to_string();
        let task = get("task_id").or_else(|| {
            if !spawn { return None; }
            let ids = arguments?.get("task_ids")?.as_array()?;
            let [task] = ids.as_slice() else { return None };
            task.as_str().map(str::to_string)
        });
        let directory = if spawn { "spawn-receipts" } else { "merge-receipts" };
        let receipt = Self { path: root.join(directory).join(format!("{id}.json")), id,
            task, source: get("id"), kind };
        let explicit = spawn.then(|| get("request_id")).flatten()
            .map(|key| uuid::Uuid::parse_str(&key)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error)))
            .transpose()?;
        if !spawn || (receipt.task.is_none() && explicit.is_none()) {
            receipt.save(json!({"state":"preparing", "mutation_outcome":"IN_PROGRESS"}))?;
            return Ok(Admission::Start(receipt));
        }
        let fingerprint = format!("{:x}", Sha256::digest(serde_json::to_vec(&arguments)?));
        let identity = explicit.map(|key| key.to_string()).unwrap_or_else(|| fingerprint.clone());
        let scope = (std::env::var("CAS_FACTORY_SESSION").ok(), std::env::var("CAS_AGENT_NAME").ok(), identity);
        let key = Sha256::digest(serde_json::to_vec(&scope)?);
        let directory = root.join("spawn-dispatches");
        std::fs::create_dir_all(&directory)?;
        let dispatch = directory.join(format!("{key:x}.json"));
        let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .open(directory.join(format!("{key:x}.lock")))?;
        let _wait = cas_store::wait_budget::bound_waits_for(Duration::from_millis(100));
        cas_store::wait_budget::lock_file_exclusive_within_budget(&lock, "spawn dispatch")?;
        let binding = SpawnDispatch { receipt_id: receipt.id.clone(), fingerprint };
        match std::fs::read(&dispatch) {
            Ok(bytes) => {
                let existing: SpawnDispatch = serde_json::from_slice(&bytes)?;
                if existing.fingerprint != binding.fingerprint {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "spawn request_id was already used with different arguments"));
                }
                let id = uuid::Uuid::parse_str(&existing.receipt_id)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?.to_string();
                let path = receipt.path.with_file_name(format!("{id}.json"));
                let value: Value = serde_json::from_slice(&std::fs::read(&path)?)?;
                let outcome = value["mutation_outcome"].as_str().unwrap_or("UNKNOWN");
                let request_id = value["request_id"].as_i64();
                if explicit.is_some() || !implicit_spawn_settled(root, outcome, request_id) {
                    let previous = Self { id, path, ..receipt };
                    let connector_notice = value["connector_notice"].as_str().unwrap_or_default();
                    return Ok(Admission::Replay(previous.spawn_answer(
                        outcome,
                        request_id,
                        connector_notice,
                    )));
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        receipt.save(json!({"state":"preparing", "mutation_outcome":"IN_PROGRESS"}))?;
        persist_json(&dispatch, &binding)?;
        Ok(Admission::Start(receipt))
    }

    /// cas-c475 (GH #2323): one receipt per exact (task, payload), so a retry of
    /// a record that outlived its response finds that record, still running or
    /// already committed, instead of writing it again. A refused or abandoned
    /// record (another process's, or a refusal) starts afresh.
    fn begin_record(root: &Path, task: Option<String>, payload: Option<String>) -> io::Result<Admission> {
        let id = format!("{:x}", Sha256::digest(serde_json::to_vec(&(&task, &payload))?));
        let receipt = Self { path: root.join("test-receipt-records").join(format!("{id}.json")),
            id, task, source: None, kind: Kind::Record };
        if let Some(previous) = std::fs::read(&receipt.path).ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        {
            let running = previous["state"] != "completed" && previous["process_id"] == std::process::id();
            if running || previous["mutation_outcome"] == "COMMITTED" {
                return Ok(Admission::Replay(receipt.record_answer(
                    if running { "IN_PROGRESS" } else { "COMMITTED" })));
            }
        }
        receipt.save(json!({"state":"preparing", "mutation_outcome":"IN_PROGRESS"}))?;
        Ok(Admission::Start(receipt))
    }

    fn record_answer(&self, outcome: &str) -> CallToolResult {
        let (state, detail) = if outcome == "COMMITTED" {
            ("committed", "The test receipt is recorded; this request did not record it again.")
        } else {
            ("preparing", "The test receipt is still being recorded; its final state is in the receipt.")
        };
        let mut answer = CallToolResult::success(vec![ContentBlock::text(format!(
            "{outcome}: {detail} Receipt: {}. Do not retry: an identical retry returns this receipt.", self.path.display()))]);
        answer.structured_content = Some(json!({"mutation_outcome":outcome, "state":state,
            "receipt_id":self.id, "receipt_path":self.path, "task_id":self.task}));
        answer
    }

    fn save(&self, mut value: Value) -> io::Result<()> {
        value["receipt_id"] = json!(self.id);
        value["task_id"] = json!(self.task);
        value["source"] = json!(self.source);
        value["process_id"] = std::process::id().into();
        persist_json(&self.path, &value)
    }

    pub(super) fn finish(&self, joined: &Joined, receipt: &Receipt, task_status: Option<&str>) -> io::Result<&'static str> {
        let result = match joined {
            Ok(Ok(result)) => json!({"ok":result}),
            Ok(Err(error)) => json!({"error":error}),
            Err(error) => json!({"handler_error":error.to_string()}),
        };
        if self.kind == Kind::Spawn {
            let admission = receipt.spawn.get();
            let request_id = admission.map(|spawn| spawn.request_id);
            let connector_notice = admission.map(|spawn| spawn.connector_notice.as_str());
            let outcome = match (request_id, joined) {
                (Some(_), _) => "COMMITTED",
                (None, Ok(Err(error))) if matches!(error.code, ErrorCode::INVALID_PARAMS | ErrorCode::INVALID_REQUEST) => "NOT_ADMITTED",
                (None, _) => "UNKNOWN",
            };
            self.save(json!({"state":"completed", "result":result,
                "mutation_outcome":outcome, "request_id":request_id, "connector_notice":connector_notice}))?;
            return Ok("completed");
        }
        let commit = receipt.commit.get();
        let (state, outcome) = match commit {
            Some(_) => ("completed", "COMMITTED"),
            None if self.kind == Kind::Record => ("completed", "NOT_COMMITTED"),
            None if merge_is_held(joined) => ("held", "NOT_COMMITTED"),
            None => ("refused", "NOT_COMMITTED"),
        };
        self.save(json!({"state":state, "result":result, "task_status":task_status,
            "mutation_outcome":outcome, "commit":commit.map(|commit| &commit.description),
            "merge_close_outcome":receipt.followup.lock().ok().and_then(|followup| followup.clone())}))?;
        Ok(state)
    }

    pub(super) fn answer(&self, receipt: &Receipt) -> CallToolResult {
        if self.kind == Kind::Spawn {
            return match receipt.spawn.get() {
                Some(spawn) => self.spawn_answer(
                    "COMMITTED",
                    Some(spawn.request_id),
                    &spawn.connector_notice,
                ),
                None => self.spawn_answer("IN_PROGRESS", None, ""),
            };
        }
        if self.kind == Kind::Record {
            return self.record_answer(if receipt.commit.get().is_some() { "COMMITTED" } else { "IN_PROGRESS" });
        }
        let committed = receipt.commit.get();
        let outcome = if committed.is_some() { "COMMITTED" } else { "IN_PROGRESS" };
        let state = if committed.is_some() { "merged" } else { "preparing" };
        let mut answer = CallToolResult::success(vec![ContentBlock::text(format!(
            "{outcome}: merge {state}. {}Receipt: {}. Work continues in the background; a supervisor notice reports the outcome. Do not retry.",
            committed.map(|commit| format!("{}; ", commit.description)).unwrap_or_default(), self.path.display()))]);
        answer.structured_content = Some(json!({"mutation_outcome":outcome, "state":state,
            "receipt_id":self.id, "receipt_path":self.path, "task_id":self.task}));
        answer
    }

    fn spawn_answer(
        &self,
        outcome: &str,
        request_id: Option<i64>,
        connector_notice: &str,
    ) -> CallToolResult {
        let (state, detail) = match (outcome, request_id) {
            ("COMMITTED", Some(id)) => ("queued", format!("Spawn request {id} was queued. Use worker_status to check launch.")),
            ("IN_PROGRESS", _) => ("preparing", "Spawn admission is not yet confirmed.".to_owned()),
            _ => ("completed", "Spawn admission was not confirmed.".to_owned()),
        };
        let mut answer = CallToolResult::success(vec![ContentBlock::text(format!(
            "{outcome}: {detail} Read receipt {} for the outcome.{connector_notice}", self.path.display()
        ))]);
        answer.structured_content = Some(json!({"mutation_outcome":outcome, "state":state,
            "receipt_id":self.id, "receipt_path":self.path, "task_id":self.task, "request_id":request_id}));
        answer
    }

    pub(super) fn watch(self, service: CasService, handle: tokio::task::JoinHandle<ToolResult>, receipt: Arc<Receipt>) {
        // Backend replacement waits for both the execution and its durable notice.
        let work = service.tool_work.permit();
        tokio::spawn(async move {
            let _work = work;
            let joined = handle.await;
            if self.kind == Kind::Record {
                let summary = super::server_handler::late_close_summary(&joined);
                let recorded = tokio::task::spawn_blocking(move || -> Result<(), String> {
                    self.finish(&joined, &receipt, None).map_err(|error| error.to_string())?;
                    let outcome = if receipt.commit.get().is_some() { "COMMITTED" } else { "NOT_COMMITTED" };
                    let task = self.task.as_deref().ok_or("receipt has no task")?;
                    // qa_evidence::is_system_outcome_note consumes this prefix.
                    service.inner.open_task_store().map_err(|error| error.to_string())?
                        .append_note(task, &format!("[{}] 📝 PROGRESS POST_COMMIT_OUTCOME: Test receipt record finished after its response: {outcome}. {summary}. Full result: {}",
                            chrono::Utc::now().format("%Y-%m-%d %H:%M"), self.path.display()))
                        .map(|_| ()).map_err(|error| error.to_string())
                }).await;
                if !matches!(&recorded, Ok(Ok(()))) {
                    tracing::warn!(?recorded, "Test receipt outcome could not be recorded");
                }
                return;
            }
            if self.kind == Kind::Spawn {
                if let Err(error) = tokio::task::spawn_blocking(move || self.finish(&joined, &receipt, None))
                    .await.map_err(|error| error.to_string())
                    .and_then(|saved| saved.map_err(|error| error.to_string()))
                {
                    tracing::warn!(%error, "Spawn outcome receipt could not be updated");
                }
                return;
            }
            let summary = super::server_handler::late_close_summary(&joined);
            let recorded = tokio::task::spawn_blocking(move || -> Result<(), String> {
                let current = self.task.as_deref().and_then(|task| {
                    service.inner.open_task_store().ok()?.get(task).ok()
                });
                let status = current.as_ref().map(|task| task.status.to_string());
                let state = self.finish(&joined, &receipt, status.as_deref()).map_err(|error| error.to_string())?;
                let close = receipt.followup.lock().ok().and_then(|followup| followup.clone());
                let failed = !matches!(&joined, Ok(Ok(result)) if result.is_error != Some(true));
                let outcome = match close {
                    Some(close) if failed => format!("{close}. Merge failure: {summary}"),
                    Some(close) => close,
                    None => summary,
                };
                let detail = format!("Merge {state} for {} (receipt {}); task status now `{}`. Close outcome: {outcome}. Full result: {}",
                    self.source.as_deref().unwrap_or("<unknown>"), self.id,
                    status.as_deref().unwrap_or("unknown"), self.path.display());
                if let Some(task) = &self.task {
                    let noted = (|| -> Result<(), String> {
                        let store = service.inner.open_task_store().map_err(|error| error.to_string())?;
                        // qa_evidence::is_system_outcome_note consumes this prefix.
                        store.append_note(task, &format!("[{}] 📝 PROGRESS POST_COMMIT_OUTCOME: {detail}", chrono::Utc::now().format("%Y-%m-%d %H:%M")))
                            .map(|_| ()).map_err(|error| error.to_string())
                    })();
                    if let Err(error) = noted {
                        tracing::warn!(%task, %error, "Merge receipt saved; task note unavailable");
                    }
                }
                let agents = service.inner.open_agent_store().map_err(|error| error.to_string())?
                    .list(None).map_err(|error| error.to_string())?;
                let owner = service.inner.get_registered_agent_id_read_only().ok();
                let recipient = crate::supervisor_notices::resolve(&agents, owner.as_deref(), None);
                let occurrence = current.as_ref().and_then(crate::supervisor_notices::merge_outcome_occurrence)
                    .unwrap_or_else(|| self.id.clone());
                crate::supervisor_notices::enqueue_once(&service.inner.cas_root, &recipient,
                    "merge_outcome", &detail, &occurrence, Some(json!({"receipt_id":self.id, "receipt_path":self.path,
                        "task_status":status, "merge_close_outcome":receipt.followup.lock().ok().and_then(|followup| followup.clone())})))
                    .map_err(|error| error.to_string())
            }).await;
            if !matches!(&recorded, Ok(Ok(()))) {
                tracing::warn!(?recorded, "MCP merge outcome could not be recorded");
            }
        });
    }
}

fn merge_is_held(joined: &Joined) -> bool {
    use crate::factory_ci_retry::{CI_PENDING, CI_PENDING_RETRY_ARMED, PR_MERGE_QUEUED};

    match joined {
        Ok(Err(error)) => {
            matches!(error.data.as_ref().and_then(|data| data["reason"].as_str()),
                Some(CI_PENDING | CI_PENDING_RETRY_ARMED))
                || crate::gates::codes_in(&error.message).into_iter().any(|code|
                    matches!(code, "G-92" | "G-94" | "G-95" | "G-104" | "G-172" | "G-178"))
        }
        Ok(Ok(result)) => result.structured_content.as_ref().is_some_and(|data|
            data["reason"] == PR_MERGE_QUEUED),
        Err(_) => false,
    }
}

fn implicit_spawn_settled(root: &Path, outcome: &str, request_id: Option<i64>) -> bool {
    if outcome == "NOT_ADMITTED" {
        return true;
    }
    let Some(request_id) = request_id else { return false };
    cas_store::shared_db::with_private_connections(|| {
        cas_store::SqliteSpawnQueueStore::open(root)
            .and_then(|queue| queue.find_spawn_lifecycle(&request_id.to_string()))
            .is_ok_and(|row| row.is_none_or(|row| row.state.is_terminal()))
    })
}

fn persist_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let directory = path.parent().expect("receipt directory");
    std::fs::create_dir_all(directory)?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    temporary.write_all(&serde_json::to_vec_pretty(value)?)?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}
