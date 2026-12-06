---
name: cas-shadow-review
description: Use when a supervisor runs independent Spec and Standards reviews alongside the legacy task-verifier; records advisory verdicts and cross-checked fix commits before explicit opt-in.
license: MIT
metadata:
  managed_by: cas
  author: Matt Pocock
  upstream: https://github.com/mattpocock/skills
  provenance: Adapted from mattpocock/skills engineering/code-review (MIT, © 2026 Matt Pocock).
---

# Shadow review

1. Each child calls `{"op":"context","round_id":"<round-id>"}`. The server
   returns that axis's sources, side ref, worktree and fixed diff bounds.
   Review `git diff <base_commit>...<head_commit>` in that worktree. Rank each
   axis independently. For a certain finding, commit a small fix on its own
   side ref with subject `review(spec): f1 <fix>` or
   `review(standards): f1 <fix>`. Report uncertain findings without commits.
   Optional Rust proof uses the capped targeted runner: one package and an
   explicit `-E 'test(module::name)'` filter, after the supervisor seeds that
   review worktree's private target cache. An older runtime denial requires
   supervisor proof; never bypass it with another compiling command.
2. As supervisor, call `{"op":"show","round_id":"<round-id>"}`. Retain the
   exact legacy verdict alongside both separate axis reports, all fix SHAs,
   cross-check decisions and revert SHAs. A missing legacy verdict is pending
   evidence, not an agreement. Keep rankings separate, including disagreements.
3. Before enabling any policy that consumes these verdicts, collect at least
   three real delivery comparisons for the shadow API.
   Record source task/dispatch ids and the comparison JSON in the epic evidence.
   Synthetic contract tests prove behavior, not review accuracy.
