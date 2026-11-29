//! cas-c2b9: a supervisor may override red lane CI only for a failure the
//! target tip's CI shows too. A test that is green there failed because of
//! the delivery, whatever the override reason says.

use super::gh_api_get_within;
use serde_json::Value;
use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Every read in one override shares this window; one call gets at most half.
const READ_WINDOW: Duration = Duration::from_secs(30);
const CALL_CAP: Duration = Duration::from_secs(15);
const MAX_ARTIFACT_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ARCHIVES: usize = 16;
const MAX_RUNS: usize = 5;
const NAMED_TESTS: usize = 10;
/// The workflows whose receipts record a branch tip's failing tests: the
/// lane on a lane or epic branch, the merge-group full suite on a trunk tip.
const TARGET_WORKFLOWS: [&str; 3] = [".github/workflows/lane.yml", ".github/workflows/ci.yml", ".github/workflows/full-validation.yml"];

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

    /// The failing tests that the receipts of this run record at `head`, and
    /// every reason a receipt of it cannot be trusted to name them all.
    fn receipt_failures(&self, run: &str, head: &str) -> Result<Receipts, String> {
        let listing = self.json(&format!("repos/{}/actions/runs/{run}/artifacts", self.repo))?;
        let mut found = Receipts::default();
        // `-failures` is the same receipt published before attribution; the archive holds no receipt.
        let mut ours: Vec<&Value> = listing["artifacts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|artifact| {
                let name = artifact["name"].as_str().unwrap_or_default();
                ["lane-impact-", "ci-test-impact-"]
                    .iter()
                    .any(|prefix| name.strip_prefix(prefix).is_some_and(|rest| rest.starts_with(&format!("{run}-"))))
                    && !name.ends_with("-failures")
            })
            .collect();
        if ours.len() > MAX_ARCHIVES {
            found.gaps.push(format!("run {run} has {} receipt artifacts, more than the {MAX_ARCHIVES} read", ours.len()));
            ours.truncate(MAX_ARCHIVES);
        }
        let mut matched = 0;
        for artifact in ours {
            let name = artifact["name"].as_str().unwrap_or_default();
            let Some(id) = artifact["id"].as_u64() else {
                found.gaps.push(format!("artifact {name} has no id"));
                continue;
            };
            if artifact["expired"].as_bool() == Some(true) || artifact["size_in_bytes"].as_u64().unwrap_or(0) > MAX_ARTIFACT_BYTES {
                found.gaps.push(format!("artifact {name} is expired or too large to read"));
                continue;
            }
            let bytes = self.get(&format!("repos/{}/actions/artifacts/{id}/zip", self.repo))?;
            let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
                .map_err(|error| format!("artifact {name} is not a readable archive: {error}"))?;
            for index in 0..archive.len() {
                let Ok(file) = archive.by_index(index) else {
                    found.gaps.push(format!("artifact {name} has an unreadable entry"));
                    continue;
                };
                let entry = file.name().to_string();
                if !entry.ends_with("receipt.json") || entry.ends_with("base-receipt.json") {
                    continue;
                }
                let receipt = (file.size() <= 1024 * 1024)
                    .then(|| serde_json::from_reader::<_, Value>(file.take(1024 * 1024)).ok())
                    .flatten();
                let Some(receipt) = receipt else {
                    found.gaps.push(format!("{entry} in {name} is malformed or too large"));
                    continue;
                };
                if receipt["head"].as_str() != Some(head) {
                    found.gaps.push(format!("{entry} in {name} records another commit than {head}"));
                    continue;
                }
                matched += 1;
                let text = |row: &Value, field: &str| row[field].as_str().unwrap_or_default().to_string();
                found.failures.extend(receipt["failures"].as_array().into_iter().flatten().filter(|row| row["test"].is_string()).map(|row| Failure {
                    binary: format!("{}::{}", text(row, "package"), text(row, "binary")),
                    test: text(row, "test"),
                }));
            }
        }
        if matched == 0 {
            found.gaps.push(format!("run {run} has no receipt recording {head}"));
        }
        Ok(found)
    }
}

/// What the receipts of one workflow run say about its failing tests.
#[derive(Default)]
struct Receipts {
    failures: BTreeSet<Failure>,
    /// Reasons the receipts may not name every failing test of the run.
    gaps: Vec<String>,
}

/// Err when a red workflow run named failing tests that the target tip's CI
/// does not also fail, or when its receipts or the tip's CI cannot be read. Only
/// a failure whose receipts are all read and name no test (infra, lint, a build
/// that never ran tests) is left to the supervisor's reason.
pub(super) fn require_red_on_target(repo: Option<&str>, red_runs: &BTreeSet<String>, sha: &str, target: &str, cwd: &Path) -> Result<(), String> {
    cas_store::lane_guard::note_blocking_call(cas_store::lane_guard::BlockingKind::Command, "gh target tip CI lookup");
    let unverified = |why: String| crate::gates::tag("G-108", format!(
        "RED CI OVERRIDE UNVERIFIED: cannot compare the failing tests of {sha} with the CI of {target}: {why}. Retry; no merge was attempted."
    ));
    if red_runs.is_empty() {
        return Ok(());
    }
    let Some(repo) = repo else { return Err(unverified("repository unresolved".into())) };
    let reads = Reads {
        repo,
        cwd,
        binary: crate::github_repo::gh_binary(),
        deadline: crate::bounded_process::Deadline::after(READ_WINDOW),
    };
    let mut failing = BTreeSet::new();
    for run in red_runs {
        let receipts = reads.receipt_failures(run, sha).map_err(&unverified)?;
        if !receipts.gaps.is_empty() {
            return Err(unverified(receipts.gaps.join("; ")));
        }
        failing.extend(receipts.failures);
    }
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
        red_there.extend(reads.receipt_failures(&id.to_string(), &tip).map_err(&unverified)?.failures);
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
