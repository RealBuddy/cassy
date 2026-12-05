//! One delivery's identity against its current target, for every merge gate.
//!
//! Its own effect is the source's diff from its merge-base with the target, so
//! the target's own movement is never charged to it. Once it has landed, the
//! target is read as it stood before the landing
//! ([`crate::qa_evidence::delivery_range`]), and a landing that dropped or
//! superseded content does not shrink what the delivery changed. Its surface
//! fingerprint hashes the rendered files of the tree its merge produces, so
//! evidence bound to the pair survives a target move that leaves both alone.
use crate::mcp::tools::core::task::lifecycle::close_ops::freshest_target_ref;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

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
        let tree = git(&self.repo, &["merge-tree", "--write-tree", &self.target, &self.source])?;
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
