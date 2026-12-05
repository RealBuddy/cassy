//! cas-3798: tasks pinned to an epic lane that has died.
//!
//! A task whose own target is an epic lane can outlive that lane: the epic is
//! retired, the branch is deleted, or trunk absorbed the lane and moved on.
//! When trunk already holds all of the lane's work, staffing moves the task to
//! trunk with one decision note. Otherwise staffing refuses, so ready lists
//! show the task as needing a target and the factory's idle counts skip it.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use cas_store::TaskStore;
use cas_types::{Task, TaskType};

use crate::ui::factory::daemon::runtime::ci_watch::normalize_external_target_branch;

/// What staffing makes of a task's own target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PinnedTarget {
    /// Not an epic lane, or a lane staffing can cut from.
    Live,
    /// Staffing moves the task to trunk: the lane is gone, or it is retired
    /// or stale and trunk holds all of its work. `reason` describes the lane.
    Retarget { lane: String, reason: String },
    /// Staffing refuses until someone picks a target: the lane is retired or
    /// stale and holds work trunk lacks.
    Refuse { lane: String, reason: String },
}

/// The task's own target when it names an epic lane, and whether that lane's
/// epic is retired. `owners` memoizes the store lookup per lane.
fn pinned_lane(
    store: &dyn TaskStore,
    task: &Task,
    owners: &mut HashMap<String, Option<bool>>,
) -> Option<(String, bool)> {
    let declared = task.deliverables.work_target.as_ref()?;
    let lane = normalize_external_target_branch(&declared.target_branch).to_string();
    let retired = *owners.entry(lane.clone()).or_insert_with(|| {
        store.epic_for_branch(&lane).ok()?.map(|epic| epic.is_terminal())
    });
    (lane.starts_with("epic/") || retired.is_some()).then_some((lane, retired == Some(true)))
}

/// Tips of each branch's `origin/` and local refs, origin first, read with
/// one git call. A branch with neither ref has no entry.
fn tips(repo: &Path, branches: &[&str]) -> HashMap<String, Vec<String>> {
    let refs = |branch: &str| [format!("refs/remotes/origin/{branch}"), format!("refs/heads/{branch}")];
    let Ok(output) = std::process::Command::new("git")
        .args(["for-each-ref", "--format=%(refname) %(objectname)"])
        .args(branches.iter().flat_map(|branch| refs(*branch)))
        .current_dir(repo)
        .output()
    else {
        return HashMap::new();
    };
    let listed: HashMap<String, String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(reference, sha)| (reference.to_string(), sha.to_string()))
        .collect();
    branches
        .iter()
        .map(|branch| {
            let shas: Vec<String> = refs(*branch).iter().filter_map(|reference| listed.get(reference).cloned()).collect();
            (branch.to_string(), shas)
        })
        .filter(|(_, shas)| !shas.is_empty())
        .collect()
}

/// Commits `tip` has that `trunk_tip` lacks, and commits it lacks that
/// `trunk_tip` has. Two commits' divergence never changes, so answers are
/// kept for the life of the process.
fn divergence(repo: &Path, tip: &str, trunk_tip: &str) -> Option<(usize, usize)> {
    type Answers = HashMap<(PathBuf, String, String), (usize, usize)>;
    static ANSWERS: OnceLock<Mutex<Answers>> = OnceLock::new();
    let answers = ANSWERS.get_or_init(Default::default);
    let key = (repo.to_path_buf(), tip.to_string(), trunk_tip.to_string());
    if let Some(answer) = answers.lock().unwrap_or_else(|poison| poison.into_inner()).get(&key) {
        return Some(*answer);
    }
    let output = std::process::Command::new("git")
        .args(["rev-list", "--left-right", "--count", &format!("{tip}...{trunk_tip}")])
        .current_dir(repo)
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut counts = text.split_whitespace().map(str::parse::<usize>);
    let answer = (counts.next()?.ok()?, counts.next()?.ok()?);
    let mut answers = answers.lock().unwrap_or_else(|poison| poison.into_inner());
    if answers.len() >= 4096 {
        answers.clear();
    }
    answers.insert(key, answer);
    Some(answer)
}

/// The verdict on `lane` given the refs in `tips`. Staleness only counts when
/// the spawn would cut from the lane (`base_is_lane`).
fn verdict(
    repo: &Path,
    lane: String,
    retired: bool,
    tips: &HashMap<String, Vec<String>>,
    trunk: &str,
    base_is_lane: bool,
    threshold: usize,
) -> PinnedTarget {
    let Some(lane_tips) = tips.get(&lane) else {
        return PinnedTarget::Retarget { lane, reason: "no longer exists".into() };
    };
    let counts: Option<Vec<(usize, usize)>> = tips.get(trunk).and_then(|trunk_tips| trunk_tips.first()).map(|trunk_tip| {
        lane_tips.iter().filter_map(|tip| divergence(repo, tip, trunk_tip)).collect()
    });
    let merged = counts
        .as_ref()
        .is_some_and(|counts| counts.len() == lane_tips.len() && counts.iter().all(|(ahead, _)| *ahead == 0));
    let reason = if retired {
        "is retired".to_string()
    } else {
        let behind = counts.as_ref().and_then(|counts| counts.iter().map(|(_, behind)| *behind).min());
        match behind {
            Some(behind) if base_is_lane && behind > threshold => {
                format!("is {behind} commits behind {trunk} (limit {threshold})")
            }
            _ => return PinnedTarget::Live,
        }
    };
    if merged {
        PinnedTarget::Retarget { lane, reason: format!("{reason} and {trunk} holds all of its work") }
    } else {
        PinnedTarget::Refuse { lane, reason }
    }
}

/// Staffing's verdict on `task`'s own target in `repo`. `base` is the branch
/// the spawn would cut from.
pub(crate) fn classify(
    store: &dyn TaskStore,
    repo: &Path,
    task: &Task,
    trunk: &str,
    base: &str,
    threshold: usize,
) -> PinnedTarget {
    match pinned_lane(store, task, &mut HashMap::new()) {
        Some((lane, retired)) if lane != trunk => {
            let refs = tips(repo, &[lane.as_str(), trunk]);
            let base_is_lane = lane == normalize_external_target_branch(base);
            verdict(repo, lane, retired, &refs, trunk, base_is_lane, threshold)
        }
        _ => PinnedTarget::Live,
    }
}

/// Moves `current` off its dead `lane` onto `trunk` and records one decision
/// note, which it returns. An epic, or a task that already started on its
/// lane, keeps its target and returns `Ok(None)`: moving a recorded start is
/// the supervisor's migration (G-151).
pub(crate) fn retarget(
    store: &dyn TaskStore,
    current: &Task,
    lane: &str,
    reason: &str,
    trunk: &str,
) -> Result<Option<String>, String> {
    let delivery = &current.deliverables;
    if current.task_type == TaskType::Epic
        || delivery.factory_branch_start.is_some()
        || delivery.parked_branch.is_some()
        || delivery.factory_branch_anchor.is_some()
    {
        return Ok(None);
    }
    let mut task = current.clone();
    let previous = task.deliverables.work_target.clone();
    let Some(target) = task.deliverables.work_target.as_mut() else { return Ok(None) };
    target.target_branch = trunk.to_string();
    task.deliverables.record_prior_work_target(previous.as_ref());
    task.deliverables.work_target_pinned = true;
    let now = chrono::Utc::now();
    let note = format!(
        "[{}] DECISION: staffing retargeted {} from {lane} to {trunk}: {lane} {reason} (cas-3798).",
        now.format("%Y-%m-%d %H:%M"),
        task.id,
    );
    if !task.notes.is_empty() {
        task.notes.push_str("\n\n");
    }
    task.notes.push_str(&note);
    task.updated_at = now;
    store
        .update_if_current(&task, current)
        .map_err(|error| format!("SPAWN_TARGET_STALE: task {} could not be retargeted to {trunk}: {error}", task.id))?;
    Ok(Some(note))
}

/// The tasks in `tasks` that staffing refuses, by id, each with why (for
/// example "epic/x is retired"). Only lanes in the project's own repository
/// are judged; anything unreadable counts as staffable.
pub(crate) fn unstaffable<'a>(
    cas_root: &Path,
    store: &dyn TaskStore,
    tasks: impl IntoIterator<Item = &'a Task>,
) -> BTreeMap<String, String> {
    use crate::mcp::tools::core::task::repo_context;

    let repo = cas_root.parent().unwrap_or(cas_root);
    let mut owners = HashMap::new();
    let mut local: HashMap<String, bool> = HashMap::new();
    let candidates: Vec<(&Task, String, bool)> = tasks
        .into_iter()
        .filter_map(|task| {
            let (lane, retired) = pinned_lane(store, task, &mut owners)?;
            let selector = &task.deliverables.work_target.as_ref()?.repo_selector;
            let in_repo = *local
                .entry(selector.clone())
                .or_insert_with(|| repo_context::repo_answers_to(repo, selector));
            in_repo.then_some((task, lane, retired))
        })
        .collect();
    if candidates.is_empty() {
        return BTreeMap::new();
    }
    let Some(trunk) = crate::config::Config::configured_epic_base_branch(repo)
        .or_else(|| repo_context::resolve_default_branch(repo).ok())
    else {
        return BTreeMap::new();
    };
    let mut branches: Vec<&str> = candidates.iter().map(|(_, lane, _)| lane.as_str()).collect();
    branches.push(trunk.as_str());
    branches.sort_unstable();
    branches.dedup();
    let refs = tips(repo, &branches);
    let threshold = crate::config::Config::load(cas_root).unwrap_or_default().factory().stale_threshold_commits as usize;
    candidates
        .into_iter()
        .filter(|(_, lane, _)| *lane != trunk)
        .filter_map(|(task, lane, retired)| match verdict(repo, lane, retired, &refs, &trunk, true, threshold) {
            PinnedTarget::Refuse { lane, reason } => Some((task.id.clone(), format!("{lane} {reason}"))),
            _ => None,
        })
        .collect()
}

/// Adds every ready task in `data` that staffing refuses to its start gates,
/// so nothing that counts or recommends ready work names it.
pub(crate) fn gate_unstaffable(cas_root: &Path, data: &mut cas_factory::DirectorData) {
    let Ok(store) = crate::store::open_task_store_cached(cas_root) else { return };
    let mut lanes: HashMap<String, bool> = HashMap::new();
    let tasks: Vec<Task> = data
        .ready_tasks
        .iter()
        .filter(|task| {
            let Some(lane) = task.branch.as_deref().map(normalize_external_target_branch) else { return false };
            *lanes.entry(lane.to_string()).or_insert_with(|| {
                lane.starts_with("epic/") || store.epic_for_branch(lane).ok().flatten().is_some()
            })
        })
        .filter_map(|task| store.get(&task.id).ok())
        .collect();
    data.start_gated_task_ids
        .extend(unstaffable(cas_root, store.as_ref(), &tasks).into_keys());
}
