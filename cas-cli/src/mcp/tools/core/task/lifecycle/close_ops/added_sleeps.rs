use super::{DiffEntry, added_comments, added_diff_entries};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

static SLEEP_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bwaitForTimeout\s*\(").unwrap());

fn journey_spec(path: &str) -> bool {
    path.rsplit('/').next().is_some_and(|file| file.contains(".journey."))
}

fn sleeps(diff_text: &str) -> Vec<String> {
    added_diff_entries(diff_text)
        .into_iter()
        .filter_map(|entry| match entry {
            DiffEntry::Added(added) => Some(added),
            DiffEntry::HunkBoundary => None,
        })
        .filter(|added| journey_spec(&added.path) && SLEEP_RE.is_match(added.content))
        .map(|added| format!("- {}:{}", added.path, added.file_line))
        .collect()
}

// gate[G-180 notice]: Park lists fixed sleeps the delivery adds to Playwright journey specs
pub(super) fn at_park(repo: &Path, target: &str, head: Option<&str>) -> Option<String> {
    let head = head?;
    let found = sleeps(&added_comments::delivery_diff(repo, target, head)?);
    if found.is_empty() {
        return None;
    }
    Some(crate::gates::tag(
        "G-180",
        format!(
            "Advisory: the delivery adds {} fixed sleep(s) (`waitForTimeout`) to Playwright journey specs.\n{}\n\nNext: wait on the event the step needs: a web-first `expect(...)`, `expect.poll`, or `waitForResponse`. A fixed sleep passes on a fast machine and flakes on a slow one.",
            found.len(),
            found.join("\n"),
        ),
    ))
}

#[cfg(test)]
#[path = "added_sleeps_tests.rs"]
mod tests;
