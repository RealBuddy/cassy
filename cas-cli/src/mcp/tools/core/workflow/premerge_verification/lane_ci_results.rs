//! cas-5308: result lines for the tests a delivery adds or changes, read from
//! the green lane CI run at the exact tip. Workers run no tests locally, so
//! this is the pre-merge verifier's execution receipt.
use crate::factory_worker_check::stability::{self, Identity};
use crate::ui::factory::daemon::runtime::ci_watch::{GhCiTransport, log_text};
use serde_json::{Value, json};
use std::path::Path;

/// Log lines quoted per test; `matches` counts every one.
const LINES_PER_TEST: usize = 4;

struct Line {
    result: &'static str,
    name: String,
    job: String,
    at: String,
    text: String,
}

/// A nextest `PASS|FAIL [time] (n/m) <binary> <test>` line (the test is its
/// last word) or a vitest `✓|❯|× <file> ...` line (the test file).
fn result_line(raw: &str) -> Option<Line> {
    let mut columns = raw.splitn(3, '\t');
    let (job, _step, stamped) = (columns.next()?, columns.next()?, columns.next()?);
    let text = log_text(raw);
    let text = text.trim();
    let (result, name) = if let Some(rest) = text.strip_prefix("PASS [") {
        ("PASS", rest.split_whitespace().last()?)
    } else if let Some(rest) = text.strip_prefix("FAIL [") {
        ("FAIL", rest.split_whitespace().last()?)
    } else {
        let (mark, rest) = text.split_once(' ')?;
        let file = rest.split_whitespace().next()?;
        let result = match mark { "✓" => "PASS", "❯" | "×" => "FAIL", _ => return None };
        (file.contains(".test.") || file.contains(".spec.")).then_some(())?;
        (result, file)
    };
    Some(Line {
        result,
        name: name.to_string(),
        job: job.to_string(),
        at: stamped.split_once(' ').map_or("", |(stamp, _)| stamp).to_string(),
        text: text.to_string(),
    })
}

fn names(test: &Identity, line: &Line) -> bool {
    if test.path.ends_with(".rs") {
        line.name == test.name || line.name.ends_with(&format!("::{}", test.name))
    } else {
        test.path == line.name || test.path.ends_with(&format!("/{}", line.name))
    }
}

/// One row per changed test: PASS, FAIL (any failing line) or absent (no line
/// in the log names it), with the quoted lines, job and timestamp.
pub(super) fn results(log: &str, tests: &[Identity]) -> Vec<Value> {
    let lines: Vec<Line> = log.lines().filter_map(result_line).collect();
    tests.iter().map(|test| {
        let mut found: Vec<&Line> = lines.iter().filter(|line| names(test, line)).collect();
        found.sort_by_key(|line| line.result != "FAIL");
        let result = match found.first() { Some(line) => line.result, None => "absent" };
        json!({"test": test.name, "path": test.path, "result": result, "matches": found.len(),
            "lines": found.iter().take(LINES_PER_TEST)
                .map(|line| json!({"job": line.job, "timestamp": line.at, "line": line.text})).collect::<Vec<_>>()})
    }).collect()
}

/// The verifier's `lane_ci_test_results` input for the delivery at `head`.
pub(super) fn evidence(repo: &Path, head: &str, target: &str) -> Value {
    let unavailable = |reason: String| json!({"status": "unavailable", "reason": reason});
    let Some(paths) = crate::qa_evidence::delivery_range(repo, head, target, None)
        .and_then(|(base, tip)| crate::qa_evidence::range_paths(repo, &base, &tip))
    else {
        return unavailable("the delivery's changed paths could not be read".to_string());
    };
    let tests = match stability::requirements(repo, head, target, &paths, None) {
        Ok((tests, _widened)) => tests,
        Err(error) => return unavailable(format!("the delivery's changed tests could not be read: {error:#}")),
    };
    if tests.is_empty() {
        return json!({"status": "no_changed_tests"});
    }
    match GhCiTransport::from_project(repo).and_then(|github| github.green_run_log(head)) {
        Ok((run_id, log)) => json!({"status": "read", "run_id": run_id, "sha": head, "tests": results(&log, &tests)}),
        Err(error) => unavailable(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lines of real `gh run view --log` output: run 47207297113's suite shards
    /// 6/6 and 2/6 and its Commander vitest line, plus a nextest FAIL line from
    /// run 44882742591. Each is `job<TAB>step<TAB>timestamp text` with gh's
    /// caret colour codes.
    const LOG: &str = include_str!("fixtures/lane-ci-run-47207297113.log");

    #[test]
    fn lane_log_lines_show_found_failed_and_absent_tests() {
        let tests = [
            Identity::exact("cas-cli/src/account_links.rs", "tests::recreated_retired_folders_are_named_and_never_linked"),
            Identity::exact("cas-cli/src/account_lifecycle.rs", "tests::keychain_migration_refuses_before_reading_any_secret"),
            Identity::exact("cas-cli/src/gates/registry_tests.rs", "registry_tests::every_registered_refusal_site_emits_its_code"),
            Identity::exact("cas-cli/src/account_links.rs", "tests::never_ran_in_lane_ci"),
            Identity::exact("hub-web/e2e/.verified-fixture-9mbE7L/proof.test.js", "proof"),
            Identity::exact("hub-web/src/other.test.ts", "other"),
        ];
        let rows = results(LOG, &tests);
        let seen: Vec<_> = rows.iter().map(|row| row["result"].as_str().unwrap()).collect();
        assert_eq!(seen, ["PASS", "PASS", "FAIL", "absent", "PASS", "absent"]);
        // The receipt names the shard job and the log's own timestamp.
        assert_eq!(rows[0]["matches"], 1);
        assert_eq!(rows[0]["lines"][0]["job"], "Full lane / Fast Validation — suite shard 6/6");
        assert_eq!(rows[0]["lines"][0]["timestamp"], "2026-12-03T21:39:36.3749259Z");
        assert_eq!(rows[1]["lines"][0]["job"], "Full lane / Fast Validation — suite shard 2/6");
        // An absent test quotes nothing: no line is invented for it.
        assert_eq!(rows[3]["lines"], json!([]));
        assert_eq!(rows[5]["matches"], 0);
    }
}
