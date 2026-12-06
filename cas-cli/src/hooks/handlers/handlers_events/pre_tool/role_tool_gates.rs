//! Tool gates for rules that were prose only (cas-9fe8, text audit phase 2).
//!
//! Each function answers from the tool call alone (plus the task store for the
//! worker gate) and returns the tagged refusal reason; `pre_tool` decides where
//! it runs and how the refusal is routed. Every remedy names the call to make
//! next.
use super::*;
use std::path::PathBuf;

/// Extensions a supervisor must leave to workers. Docs, config and data files
/// (`md`, `json`, `toml`, `yaml`) stay writable: the supervisor keeps notes and
/// settings, workers write code.
const SOURCE_EXTENSIONS: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "py", "go", "java", "kt", "swift", "c", "h", "cc",
    "cpp", "hpp", "cs", "rb", "php", "sh", "bash", "sql", "css", "scss", "vue", "svelte",
];

/// Worktree-relative first components a worker may touch with no task: local
/// state and build output, never the delivery.
const UNTRACKED_PREFIXES: &[&str] = &[".cas", "target"];

fn resolve(path: &Path, cwd: &Path) -> PathBuf {
    let absolute = if path.is_absolute() { path.to_path_buf() } else { cwd.join(path) };
    canonicalize_for_containment(&absolute).unwrap_or_else(|| lexically_normalize_path(absolute))
}

// gate[H-52 pre-tool]: Built-in task tracker or plan mode in a Cassy project
pub(super) fn builtin_tracker_denial(tool_name: &str) -> Option<String> {
    if !matches!(tool_name, "TodoWrite" | "EnterPlanMode") {
        return None;
    }
    let prefix = crate::harness_policy::own_tool_prefix();
    Some(crate::gates::tag(
        "H-52",
        format!(
            "🚫 {tool_name} does not persist or reach the supervisor in a Cassy project. \
             Track the work with `{prefix}task action=create`, `{prefix}task action=start id=<task-id>` and `{prefix}task action=close`."
        ),
    ))
}

// gate[H-53 pre-tool]: Supervisor edit of a project source file
pub(super) fn supervisor_source_edit_denial(input: &HookInput, cas_root: &Path) -> Option<String> {
    if !crate::harness_policy::is_supervisor(input) {
        return None;
    }
    let cwd = Path::new(&input.cwd);
    let project = resolve(cas_root.parent().unwrap_or(cwd), cwd);
    let target = worker_edit_targets(input).into_iter().find(|target| {
        let path = Path::new(target);
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| SOURCE_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()))
            && resolve(path, cwd).starts_with(&project)
    })?;
    let prefix = crate::harness_policy::own_tool_prefix();
    Some(crate::gates::tag(
        "H-53",
        format!(
            "🚫 A supervisor does not edit project source (`{target}`). Create a task with `{prefix}task action=create`, \
             then assign it with `{prefix}factory action=spawn_workers`; workers write the code."
        ),
    ))
}

/// `Some(true)` when an in-progress task is assigned to this agent, `None` when
/// the task store cannot be read (the gate then lets the call through).
fn has_started_task(stores: &mut ToolHookStores<'_>, input: &HookInput) -> Option<bool> {
    let tasks = stores.tasks()?.list(Some(cas_types::TaskStatus::InProgress)).ok()?;
    let agent_id = current_agent_id(input);
    let agent_name = std::env::var("CAS_AGENT_NAME").ok().filter(|name| !name.trim().is_empty());
    Some(tasks.iter().any(|task| {
        task.assignee
            .as_deref()
            .is_some_and(|assignee| assignee == agent_id || agent_name.as_deref() == Some(assignee))
    }))
}

// gate[H-54 pre-tool]: Worker file edit before task start
pub(super) fn worker_edit_before_start_denial(stores: &mut ToolHookStores<'_>, input: &HookInput) -> Option<String> {
    if !crate::harness_policy::is_factory_agent(input) || !crate::harness_policy::is_worker(input) {
        return None;
    }
    let targets = worker_edit_targets(input);
    if targets.is_empty() {
        return None;
    }
    // An unregistered session has no identity to match a task against.
    let agent_id = current_agent_id(input);
    stores.agents()?.get(&agent_id).ok()?;
    let cwd = Path::new(&input.cwd);
    let worktree = resolve(&registered_factory_worktree_root(stores, input)?, cwd);
    let target = targets.into_iter().find(|target| {
        resolve(Path::new(target), cwd).strip_prefix(&worktree).is_ok_and(|relative| {
            relative
                .components()
                .next()
                .and_then(|first| first.as_os_str().to_str())
                .is_some_and(|first| !UNTRACKED_PREFIXES.contains(&first))
        })
    })?;
    if has_started_task(stores, input)? {
        return None;
    }
    let prefix = crate::harness_policy::own_tool_prefix();
    Some(crate::gates::tag(
        "H-54",
        format!(
            "🚫 No task is started, so `{target}` is not yours to edit yet. Run `{prefix}task action=mine`, then \
             `{prefix}task action=start id=<task-id>` for your assigned task before editing. {}",
            super::super::worker_denied_tools::blocker_steps(
                "No assigned task",
                "I have no task to start; what should I work on?"
            )
        ),
    ))
}

// gate[H-55 pre-tool]: Worker task-verifier spawn
pub(super) fn worker_verifier_spawn_denial(input: &HookInput, tool_name: &str) -> Option<String> {
    let verifier = matches!(tool_name, "Agent" | "Task")
        && input
            .tool_input
            .as_ref()
            .and_then(|tool_input| tool_input.get("subagent_type"))
            .and_then(|value| value.as_str())
            == Some("task-verifier");
    if !verifier || !crate::harness_policy::is_factory_agent(input) || !crate::harness_policy::is_worker(input) {
        return None;
    }
    let prefix = crate::harness_policy::own_tool_prefix();
    Some(crate::gates::tag(
        "H-55",
        format!(
            "🚫 A worker does not spawn a task-verifier: the supervisor dispatches verification after the merge request. \
             Close the task with `{prefix}task action=close id=<task-id> reason=\"...\"` and wait for the verdict."
        ),
    ))
}

// gate[H-56 pre-tool]: Agent spawn inside a maintenance job
pub(super) fn maintenance_job_spawn_denial(tool_name: &str) -> Option<String> {
    if !matches!(tool_name, "Agent" | "Task")
        || cas_core::env_overlay::var_os("CAS_MAINTENANCE_JOB").is_none_or(|value| value.is_empty())
    {
        return None;
    }
    Some(crate::gates::tag(
        "H-56",
        format!("🚫 A maintenance job runs its work itself; {tool_name} spawns another agent. Do the job's steps directly in this session."),
    ))
}
