//! cas-c2b9: a supervisor may override red lane CI only for a failure the
//! target tip's CI shows too. A test that is green there failed because of
//! the delivery, whatever the override reason says.

use super::{gh_api_get_within, workflow_run_in_url};
use serde_json::Value;
use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Every read in one override shares this window; one call gets at most half.
const READ_WINDOW: Duration = Duration::from_secs(30);
const CALL_CAP: Duration = Duration::from_secs(15);
const MAX_ARTIFACT_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ARCHIVES: usize = 12;
const MAX_RUNS: usize = 5;
const NAMED_TESTS: usize = 10;
const TARGET_WORKFLOWS: [&str; 2] = [".github/workflows/lane.yml", ".github/workflows/ci.yml"];

/// One failing test as the lane's receipts name it: its test binary, then its name.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Failure {
    binary: String,
    test: String,
}

struct Reads<'a> {
    repo: &'a str,
    cwd: &'a Path,
    binary: PathBuf,
    deadline: crate::bounded_process::Deadline,
    archives: usize,
}

impl Reads<'_> {
    fn get(&self, endpoint: &str) -> Result<Vec<u8>, String> {
        let output = gh_api_get_within(endpoint, self.cwd, &self.binary, self.deadline.remaining().min(CALL_CAP));
        if output.success {
            return Ok(output.stdout);
        }
        Err(format!("GET {endpoint} failed ({}): {}", output.status, super::first_stderr_line(&output.stderr)))
    }

    fn json(&self, endpoint: &str) -> Result<Value, String> {
        serde_json::from_slice(&self.get(endpoint)?).map_err(|error| format!("GET {endpoint} returned invalid JSON: {error}"))
    }

    /// The failing tests that the receipts of this run's artifacts (those `wanted` by name) record at `head`.
    fn receipt_failures(&mut self, run: &str, head: &str, wanted: impl Fn(&str) -> bool) -> Result<BTreeSet<Failure>, String> {
        let listing = self.json(&format!("repos/{}/actions/runs/{run}/artifacts", self.repo))?;
        let mut failures = BTreeSet::new();
        for artifact in listing["artifacts"].as_array().into_iter().flatten() {
            let (Some(id), Some(name)) = (artifact["id"].as_u64(), artifact["name"].as_str()) else { continue };
            if artifact["expired"].as_bool() == Some(true)
                || artifact["size_in_bytes"].as_u64().unwrap_or(0) > MAX_ARTIFACT_BYTES
                || !wanted(name)
                || self.archives == MAX_ARCHIVES
            {
                continue;
            }
            self.archives += 1;
            let bytes = self.get(&format!("repos/{}/actions/artifacts/{id}/zip", self.repo))?;
            let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
                .map_err(|error| format!("artifact {name} is not a readable archive: {error}"))?;
            for index in 0..archive.len() {
                let Ok(file) = archive.by_index(index) else { continue };
                if !file.name().ends_with("receipt.json") || file.size() > 1024 * 1024 {
                    continue;
                }
                let Ok(receipt) = serde_json::from_reader::<_, Value>(file.take(1024 * 1024)) else { continue };
                if receipt["head"].as_str() != Some(head) {
                    continue;
                }
                let text = |row: &Value, field: &str| row[field].as_str().unwrap_or_default().to_string();
                failures.extend(receipt["failures"].as_array().into_iter().flatten().filter(|row| row["test"].is_string()).map(|row| Failure {
                    binary: format!("{}::{}", text(row, "package"), text(row, "binary")),
                    test: text(row, "test"),
                }));
            }
        }
        Ok(failures)
    }
}

/// Err when the red lane run named failing tests that the target tip's CI does
/// not also fail, or when that cannot be read. A red with no named test (infra,
/// lint, a build that never ran tests) is left to the supervisor's reason.
pub(super) fn require_red_on_target(repo: Option<&str>, red_url: Option<&str>, sha: &str, target: &str, cwd: &Path) -> Result<(), String> {
    cas_store::lane_guard::note_blocking_call(cas_store::lane_guard::BlockingKind::Command, "gh target tip CI lookup");
    let unverified = |why: String| crate::gates::tag("G-108", format!(
        "RED CI OVERRIDE UNVERIFIED: cannot compare the failing tests of {sha} with the CI of {target}: {why}. Retry; no merge was attempted."
    ));
    let Some(run) = red_url.and_then(workflow_run_in_url) else { return Ok(()) };
    let Some(repo) = repo else { return Err(unverified("repository unresolved".into())) };
    let mut reads = Reads {
        repo,
        cwd,
        binary: crate::github_repo::gh_binary(),
        deadline: crate::bounded_process::Deadline::after(READ_WINDOW),
        archives: 0,
    };
    let lane_prefix = format!("lane-impact-{run}-");
    let failing = reads
        .receipt_failures(run, sha, |name| {
            name.strip_prefix(&lane_prefix).is_some_and(|rest| {
                rest == "own" || rest.strip_prefix("ring-").is_some_and(|shard| shard.parse::<u32>().is_ok())
            })
        })
        .map_err(&unverified)?;
    if failing.is_empty() {
        return Ok(());
    }
    let tip = reads.json(&format!("repos/{repo}/branches/{target}")).map_err(&unverified)?["commit"]["sha"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| unverified(format!("branch {target} has no tip")))?;
    let runs = reads
        .json(&format!("repos/{repo}/actions/runs?head_sha={tip}&status=completed"))
        .map_err(&unverified)?;
    let mut red_there = BTreeSet::new();
    let candidates = runs["workflow_runs"].as_array().into_iter().flatten().filter(|run| {
        run["head_sha"].as_str() == Some(tip.as_str())
            && run["head_repository"]["full_name"].as_str() == Some(repo)
            && run["path"].as_str().and_then(|path| path.split('@').next()).is_some_and(|path| TARGET_WORKFLOWS.contains(&path))
    });
    for target_run in candidates.take(MAX_RUNS) {
        let Some(id) = target_run["id"].as_u64() else { continue };
        red_there.extend(
            reads
                .receipt_failures(&id.to_string(), &tip, |name| {
                    name != "lane-impact-archive" && (name.starts_with("lane-impact-") || name.starts_with("ci-test-impact-"))
                })
                .map_err(&unverified)?,
        );
        if failing.is_subset(&red_there) {
            return Ok(());
        }
    }
    let green: Vec<String> = failing.difference(&red_there).map(|failure| format!("{} ({})", failure.test, failure.binary)).collect();
    let more = green.len().saturating_sub(NAMED_TESTS);
    Err(crate::gates::tag("G-108", format!(
        "RED CI OVERRIDE REFUSED: {} of the tests failing on {sha} are not red on the tip {tip} of {target}: {}{}. They fail because of this delivery; repair it. An override is accepted only when every failing test is also red on the target tip's CI. No merge was attempted.",
        green.len(),
        green.iter().take(NAMED_TESTS).cloned().collect::<Vec<_>>().join(", "),
        if more > 0 { format!(" and {more} more") } else { String::new() },
    )))
}
