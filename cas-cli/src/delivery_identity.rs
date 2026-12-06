//! One delivery's identity against its current target, for every merge gate.
//!
//! Its own effect is the source's diff from its merge-base with the target, so
//! the target's own movement is never charged to it. Once it has landed, the
//! target is read as it stood before the landing
//! ([`crate::qa_evidence::delivery_range`]), and a landing that dropped or
//! superseded content does not shrink what the delivery changed. Its surface
//! fingerprint hashes the rendered files of the tree its merge produces, so
//! evidence bound to the pair survives a target move that leaves both alone.
//! [`target_drift`] judges the same pair across two positions of the target, and
//! [`effect_stands`] judges a delivery's change to one path against a later target.
use crate::git_evidence::measurement::CommandExt as _;
use crate::mcp::tools::core::task::lifecycle::close_ops::freshest_target_ref;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

pub struct DeliveryIdentity {
    /// Where the delivery's own change starts.
    pub base: String,
    /// Paths the delivery itself changes.
    pub paths: Vec<String>,
    repo: PathBuf,
    source: String,
    target: String,
}

fn git(repo: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git").arg("-C").arg(repo).args(args).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim_end().to_string())
}

impl DeliveryIdentity {
    /// `target` is a branch, read at its freshest ref, or a commit.
    /// `recorded_base` bounds only a delivery that landed without a merge
    /// commit. `None` when Git cannot bound the delivery.
    pub fn measure(repo: &Path, source: &str, target: &str, recorded_base: Option<&str>) -> Option<Self> {
        let target = freshest_target_ref(repo, target);
        let (before, _) = crate::qa_evidence::delivery_range(repo, source, &target, recorded_base)?;
        let base = git(repo, &["merge-base", &before, source])?;
        let paths = git(repo, &["-c", "core.quotepath=off", "diff", "--name-only", "--no-renames", &base, source, "--"])?
            .lines()
            .map(str::to_owned)
            .collect();
        Some(Self { base, paths, repo: repo.to_path_buf(), source: source.to_owned(), target })
    }

    /// The patch id of the delivery's own change, without generated artifacts: two tips with
    /// the same effect carry the same reviewed source.
    pub fn effect(&self) -> Option<String> {
        crate::qa_pass::source_patch_id(&self.repo, &self.source, &self.base)
    }

    /// One hash over every rendered-surface file in the tree that merging the
    /// source into the target produces. `None` when they do not merge cleanly.
    pub fn surface_fingerprint(&self, qa: &crate::config::QaConfig) -> Option<String> {
        let tree = merged_tree(&self.repo, &self.target, &self.source)?;
        let listing = git(&self.repo, &["-c", "core.quotepath=off", "ls-tree", "-r", &tree])?;
        let entries: Vec<(&str, String)> = listing
            .lines()
            .filter_map(|line| Some((line, line.split_once('\t')?.1.to_owned())))
            .collect();
        let paths: Vec<String> = entries.iter().map(|(_, path)| path.clone()).collect();
        let rendered: HashSet<String> = crate::qa_pass::rendered_surface_paths(qa, &paths).into_iter().collect();
        let mut hash = Sha256::new();
        for (line, _) in entries.iter().filter(|(_, path)| rendered.contains(path)) {
            hash.update(line.as_bytes());
            hash.update(b"\n");
        }
        Some(format!("{:x}", hash.finalize()))
    }
}

/// The tree that merging `source` into `target` produces; `None` when they do not merge cleanly.
pub fn merged_tree(repo: &Path, target: &str, source: &str) -> Option<String> {
    git(repo, &["merge-tree", "--write-tree", target, source])
}

fn names(repo: &Path, before: &str, after: &str) -> Option<Vec<String>> {
    let diff = git(repo, &["-c", "core.quotepath=off", "diff", "--name-only", "--no-renames", before, after, "--"])?;
    Some(diff.lines().map(str::to_owned).collect())
}

/// The target moved from `walked` to `current` under one `source`: how many paths the two
/// positions differ in, and the rendered ones among the paths its merge changes. A walk of the
/// same source stands only while none is rendered. `None` when either merge is not clean.
pub fn target_drift(
    repo: &Path, qa: &crate::config::QaConfig, source: &str, walked: &str, current: &str,
) -> Option<(usize, Vec<String>)> {
    let moved = names(repo, walked, current)?.len();
    let merged = names(repo, &merged_tree(repo, walked, source)?, &merged_tree(repo, current, source)?)?;
    Some((moved, crate::qa_pass::rendered_surface_paths(qa, &merged)))
}

fn run(repo: &Path, args: &[&str]) -> Result<Output, String> {
    Command::new("git").arg("-C").arg(repo).args(args).measurement_output().map_err(|error| error.to_string())
}

/// `path`'s blob at `revision`; `None` when the path is absent there.
fn blob(repo: &Path, revision: &str, path: &str) -> Result<Option<String>, String> {
    let found = run(repo, &["rev-parse", "--verify", "--quiet", &format!("{revision}:{path}")])?;
    if found.status.success() {
        return Ok(Some(String::from_utf8_lossy(&found.stdout).trim().to_owned()));
    }
    // `--quiet` exits 1 for an absent path; a revision Git cannot read is an error.
    run(repo, &["rev-parse", "--verify", "--quiet", &format!("{revision}^{{tree}}")])?
        .status.success().then_some(None).ok_or_else(|| format!("Git could not read `{revision}`"))
}

fn blob_text(repo: &Path, oid: &str) -> Result<Option<String>, String> {
    let output = run(repo, &["cat-file", "blob", oid])?;
    if !output.status.success() {
        return Err(format!("Git could not read blob `{oid}`"));
    }
    Ok((!output.stdout.contains(&0)).then(|| String::from_utf8_lossy(&output.stdout).into_owned()))
}

fn line_counts(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for line in text.lines() {
        *counts.entry(line).or_insert(0) += 1;
    }
    counts
}

/// Whether what `delivery` changed in `path` since `parent` still stands in `target`. The
/// delivery's own effect is the lines whose count it moved; it stands while the target keeps each
/// one on the delivered side, wherever the lines now sit and whatever has been rewritten around
/// them. Lines with a letter or digit decide; a delivery that moved only others is judged by them.
/// An absent or binary path stands only as the delivery left it.
pub fn effect_stands(repo: &Path, parent: &str, delivery: &str, target: &str, path: &str) -> Result<bool, String> {
    let (before, delivered, now) = (blob(repo, parent, path)?, blob(repo, delivery, path)?, blob(repo, target, path)?);
    if delivered == now {
        return Ok(true);
    }
    let (Some(before), Some(delivered), Some(now)) = (before, delivered, now) else { return Ok(false) };
    let (Some(before), Some(delivered), Some(now)) =
        (blob_text(repo, &before)?, blob_text(repo, &delivered)?, blob_text(repo, &now)?)
    else {
        return Ok(false);
    };
    let (before, delivered, now) = (line_counts(&before), line_counts(&delivered), line_counts(&now));
    let count = |counts: &HashMap<&str, usize>, line: &str| counts.get(line).copied().unwrap_or(0);
    let moved: HashSet<&str> = before.keys().chain(delivered.keys()).copied()
        .filter(|line| count(&before, line) != count(&delivered, line))
        .collect();
    let lettered: Vec<&str> = moved.iter().copied().filter(|line| line.chars().any(char::is_alphanumeric)).collect();
    let judged: Vec<&str> = if lettered.is_empty() { moved.iter().copied().collect() } else { lettered };
    Ok(!judged.is_empty() && judged.iter().all(|line| {
        let delivered_count = count(&delivered, line);
        if delivered_count > count(&before, line) { count(&now, line) >= delivered_count } else { count(&now, line) <= delivered_count }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The epic's incident: walked UI deliveries were voided when a merge that
    /// touched no rendered file moved the target.
    #[test]
    fn identity_survives_a_target_move_that_leaves_the_surface_alone() {
        let repo = tempfile::tempdir().unwrap();
        let run = |args: &[&str]| {
            let output = Command::new("git").arg("-C").arg(repo.path()).args(args).output().unwrap();
            assert!(output.status.success(), "{args:?}");
        };
        let commit = |branch: &str, path: &str| {
            run(&["checkout", "-q", branch]);
            let file = repo.path().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, path).unwrap();
            run(&["add", "-A"]);
            run(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", path]);
        };
        run(&["init", "-q", "-b", "main"]);
        run(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "seed"]);
        run(&["branch", "lane"]);
        commit("lane", "hub-web/src/card.ts");
        let qa = crate::config::QaConfig {
            user_facing_paths: vec!["hub-web/**".into(), "!hub-web/dist/**".into()],
            ..Default::default()
        };
        let measure = || {
            let identity = DeliveryIdentity::measure(repo.path(), "lane", "main", None).unwrap();
            (identity.paths.clone(), identity.surface_fingerprint(&qa).unwrap())
        };
        let walked = measure();
        assert_eq!(walked.0, ["hub-web/src/card.ts"]);

        commit("main", "cas-cli/src/hooks/guard.rs");
        commit("main", "hub-web/dist/app.js");
        assert_eq!(measure(), walked);

        commit("main", "hub-web/src/other.ts");
        let moved = measure();
        assert_eq!(moved.0, walked.0);
        assert_ne!(moved.1, walked.1);
    }
}
