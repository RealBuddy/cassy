//! cas-c2b9: a supervisor may override red lane CI only for a failure the
//! target tip's CI shows too. A test that is green there failed because of
//! the delivery, whatever the override reason says.

use super::gh_api_get_within;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Every read in one override shares this window; one call gets at most half.
const READ_WINDOW: Duration = Duration::from_secs(30);
const CALL_CAP: Duration = Duration::from_secs(15);
const MAX_ARTIFACT_BYTES: u64 = 64 * 1024 * 1024;
const MAX_RECEIPT_BYTES: u64 = 1024 * 1024;
const MAX_ARCHIVES: usize = 16;
const MAX_RUNS: usize = 5;
const NAMED_TESTS: usize = 10;
/// The workflows whose receipts record a branch tip's failing tests: the
/// lane on a lane or epic branch, the merge-group full suite on a trunk tip.
const TARGET_WORKFLOWS: [&str; 3] = [".github/workflows/lane.yml", ".github/workflows/ci.yml", ".github/workflows/full-validation.yml"];

/// One failed verdict-bearing check of a commit's CI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FailedCheck {
    pub(super) name: String,
    /// The Actions workflow run in the check's URL.
    pub(super) run: Option<String>,
    /// Whether merge admission counts the check as test evidence.
    pub(super) test: bool,
}

/// The receipt artifact that the test job `job` of workflow run `run`
/// publishes (lane.yml, ci.yml), without the `-failures` copy it may publish
/// before attribution. None for a job that publishes no receipt.
fn receipt_artifact(job: &str, run: &str) -> Option<String> {
    // A called workflow's jobs carry their caller's name: "Full lane / ...".
    let job = job.rsplit(" / ").next().unwrap_or(job);
    let shard = |rest: &str| {
        let shard = rest.split_once('/')?.0;
        (!shard.is_empty() && shard.bytes().all(|byte| byte.is_ascii_digit())).then(|| shard.to_string())
    };
    let receipt = match job {
        "Scoped Validation — impact own tests" => format!("lane-impact-{run}-own"),
        "Scoped Validation (fast)" => format!("ci-test-impact-{run}-scoped-fast"),
        "Scoped Validation (factory/PR)" => format!("ci-test-impact-{run}-scoped"),
        _ => {
            if let Some(shard) = job.strip_prefix("Scoped Validation — impact ring ").and_then(shard) {
                format!("lane-impact-{run}-ring-{shard}")
            } else {
                format!("ci-test-impact-{run}-full-{}", job.strip_prefix("Fast Validation — suite shard ").and_then(shard)?)
            }
        }
    };
    Some(receipt)
}

/// One failing test as the lane's receipts name it: its test binary, then its name.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Failure {
    binary: String,
    test: String,
}

/// The failing tests of a receipt; None unless `failures` is an array whose
/// rows each name a string package, binary and test.
fn named_failures(receipt: &Value) -> Option<Vec<Failure>> {
    receipt["failures"]
        .as_array()?
        .iter()
        .map(|row| {
            let text = |field: &str| row.get(field).and_then(Value::as_str);
            Some(Failure { binary: format!("{}::{}", text("package")?, text("binary")?), test: text("test")?.to_string() })
        })
        .collect()
}

/// What the receipts of a commit's workflow runs say about its failing tests.
#[derive(Default)]
struct Evidence {
    failures: BTreeSet<Failure>,
    /// Reasons the receipts may not name every failing test.
    gaps: Vec<String>,
    /// Receipts read at the commit.
    read: usize,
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

    /// Adds the failing tests that the receipts of workflow run `run` record at
    /// `head`. Each of the run's `failed_jobs` that publishes a receipt must
    /// have one there, its final receipt or else its `-failures` copy.
    fn run_evidence(&self, run: &str, head: &str, failed_jobs: &[&str], found: &mut Evidence) -> Result<(), String> {
        let listing = self.json(&format!("repos/{}/actions/runs/{run}/artifacts", self.repo))?;
        let listed: BTreeMap<&str, &Value> = listing["artifacts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|artifact| Some((artifact["name"].as_str()?, artifact)))
            .collect();
        let receipt_of = |name: String| {
            let early = format!("{name}-failures");
            [name, early].into_iter().find(|name| listed.contains_key(name.as_str()))
        };
        let mut ours: Vec<&str> = listed
            .keys()
            .copied()
            .filter(|name| {
                ["lane-impact-", "ci-test-impact-"]
                    .iter()
                    .any(|prefix| name.strip_prefix(prefix).is_some_and(|rest| rest.starts_with(&format!("{run}-"))))
                    && !name.strip_suffix("-failures").is_some_and(|final_name| listed.contains_key(final_name))
            })
            .collect();
        if ours.len() > MAX_ARCHIVES {
            found.gaps.push(format!("run {run} has {} receipt artifacts, more than the {MAX_ARCHIVES} read", ours.len()));
            ours.truncate(MAX_ARCHIVES);
        }
        let mut read = BTreeMap::new();
        for name in ours {
            read.insert(name.to_string(), self.artifact_evidence(name, listed[name], head, found)?);
        }
        for job in failed_jobs {
            let Some(receipt) = receipt_artifact(job, run) else { continue };
            match receipt_of(receipt) {
                Some(name) if read.get(&name).is_some_and(|&count| count > 0) => {}
                Some(name) => found.gaps.push(format!("{name} of job {job} holds no readable receipt recording {head}")),
                None => found.gaps.push(format!("job {job} of run {run} published no receipt")),
            }
        }
        Ok(())
    }

    /// The receipts at `head` that one artifact holds, adding their failing tests.
    fn artifact_evidence(&self, name: &str, artifact: &Value, head: &str, found: &mut Evidence) -> Result<usize, String> {
        let Some(id) = artifact["id"].as_u64() else {
            found.gaps.push(format!("artifact {name} has no id"));
            return Ok(0);
        };
        if artifact["expired"].as_bool() == Some(true) || artifact["size_in_bytes"].as_u64().unwrap_or(0) > MAX_ARTIFACT_BYTES {
            found.gaps.push(format!("artifact {name} is expired or too large to read"));
            return Ok(0);
        }
        let bytes = self.get(&format!("repos/{}/actions/artifacts/{id}/zip", self.repo))?;
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
            .map_err(|error| format!("artifact {name} is not a readable archive: {error}"))?;
        let mut read = 0;
        for index in 0..archive.len() {
            let Ok(file) = archive.by_index(index) else {
                found.gaps.push(format!("artifact {name} has an unreadable entry"));
                continue;
            };
            let entry = file.name().to_string();
            // The attribution base's receipt records the base, not this commit.
            if !entry.ends_with("receipt.json") || entry.ends_with("base-receipt.json") {
                continue;
            }
            let receipt = (file.size() <= MAX_RECEIPT_BYTES)
                .then(|| serde_json::from_reader::<_, Value>(file.take(MAX_RECEIPT_BYTES)).ok())
                .flatten();
            let Some(receipt) = receipt else {
                found.gaps.push(format!("{entry} in {name} is malformed or too large"));
                continue;
            };
            if receipt["head"].as_str() != Some(head) {
                found.gaps.push(format!("{entry} in {name} records another commit than {head}"));
                continue;
            }
            let Some(failures) = named_failures(&receipt) else {
                found.gaps.push(format!("{entry} in {name} has no failures list naming package, binary and test"));
                continue;
            };
            found.failures.extend(failures);
            read += 1;
        }
        found.read += read;
        Ok(read)
    }
}

/// Err when the red CI of `sha` failed tests that the target tip's CI does
/// not also fail, or when either side's receipts cannot be read. Only failed
/// checks that are no test evidence, or receipts that were all read and name
/// no test (infra, a build that never ran tests), are left to the supervisor's reason.
pub(super) fn require_red_on_target(repo: Option<&str>, failed: &[FailedCheck], sha: &str, target: &str, cwd: &Path) -> Result<(), String> {
    cas_store::lane_guard::note_blocking_call(cas_store::lane_guard::BlockingKind::Command, "gh target tip CI lookup");
    let unverified = |why: String| crate::gates::tag("G-108", format!(
        "RED CI OVERRIDE UNVERIFIED: cannot compare the failing tests of {sha} with the CI of {target}: {why}. Retry when that evidence can be read; no merge was attempted."
    ));
    let unnamed: Vec<String> = failed
        .iter()
        .filter(|check| check.test && check.run.as_deref().and_then(|run| receipt_artifact(&check.name, run)).is_none())
        .map(|check| format!("job {} ran tests that no receipt names", check.name))
        .collect();
    if !unnamed.is_empty() {
        return Err(unverified(unnamed.join("; ")));
    }
    let Some(repo) = repo else { return Err(unverified("repository unresolved".into())) };
    let reads = Reads {
        repo,
        cwd,
        binary: crate::github_repo::gh_binary(),
        deadline: crate::bounded_process::Deadline::after(READ_WINDOW),
    };
    let mut delivery = Evidence::default();
    for run in failed.iter().filter_map(|check| check.run.as_deref()).collect::<BTreeSet<_>>() {
        let jobs: Vec<&str> = failed.iter().filter(|check| check.run.as_deref() == Some(run)).map(|check| check.name.as_str()).collect();
        reads.run_evidence(run, sha, &jobs, &mut delivery).map_err(&unverified)?;
    }
    if !delivery.gaps.is_empty() {
        return Err(unverified(delivery.gaps.join("; ")));
    }
    let failing = delivery.failures;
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
    let mut candidates: Vec<String> = runs["workflow_runs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|run| {
            run["head_sha"].as_str() == Some(tip.as_str())
                && run["head_repository"]["full_name"].as_str() == Some(repo)
                && run["path"].as_str().and_then(|path| path.split('@').next()).is_some_and(|path| TARGET_WORKFLOWS.contains(&path))
        })
        .filter_map(|run| run["id"].as_u64().map(|id| id.to_string()))
        .collect();
    let mut there = Evidence::default();
    if candidates.len() > MAX_RUNS {
        there.gaps.push(format!("{} completed runs, more than the {MAX_RUNS} read", candidates.len()));
        candidates.truncate(MAX_RUNS);
    }
    for run in &candidates {
        let jobs = reads.json(&format!("repos/{repo}/actions/runs/{run}/jobs")).map_err(&unverified)?;
        let failed_jobs: Vec<&str> = jobs["jobs"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|job| super::check_run_failed(job))
            .filter_map(|job| job["name"].as_str())
            .collect();
        reads.run_evidence(run, &tip, &failed_jobs, &mut there).map_err(&unverified)?;
        if failing.is_subset(&there.failures) {
            return Ok(());
        }
    }
    if there.read == 0 {
        there.gaps.push(format!("no completed run of {} holds a receipt recording it", TARGET_WORKFLOWS.join(", ")));
    }
    if !there.gaps.is_empty() {
        return Err(unverified(format!("the tip {tip}: {}", there.gaps.join("; "))));
    }
    let green: Vec<String> = failing.difference(&there.failures).map(|failure| format!("{} ({})", failure.test, failure.binary)).collect();
    let more = green.len().saturating_sub(NAMED_TESTS);
    Err(crate::gates::tag("G-108", format!(
        "RED CI OVERRIDE REFUSED: {} of the tests failing on {sha} are not red on the tip {tip} of {target}, whose receipts were read: {}{}. They fail because of this delivery; repair it. An override is accepted only when every failing test is also red on the target tip's CI. No merge was attempted.",
        green.len(),
        green.iter().take(NAMED_TESTS).cloned().collect::<Vec<_>>().join(", "),
        if more > 0 { format!(" and {more} more") } else { String::new() },
    )))
}
