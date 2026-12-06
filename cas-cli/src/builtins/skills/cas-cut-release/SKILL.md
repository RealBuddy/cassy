---
name: cas-cut-release
description: Use when preparing a Cassy runtime release from green main.
metadata:
  managed_by: cas
---

# One-command release

Deliveries target `main` through the merge queue. Lane CI and pre-merge verification
prove each delivery; the queue runs the full suite on the landing tree. A release
is a version-bump PR from green `main`, through that same queue.

1. In a current-source checkout at remote `main`, run `scripts/release.sh --next-version`
   to read the version and draft path. The supervisor writes the draft per
   `docs/release-notes/RUBRIC.md` and `docs/RELEASE_SLACK_RUBRIC.md`; workers never
   draft release notes. Keep `changelog.d/` and product overview fragments on main.
   Refresh `.claude/CODEMAP.md` during release preparation. Use fixture versions
   `9.99.x` in tests.
2. Run `scripts/release.sh --notes <draft>` from `main` (`--hotfix` chooses the next
   patch). The command requires green CI at the exact fetched main SHA before
   creating `release/v<version>`, and refuses while `cas scorecard --offline --check`
   reports a BROKEN ledger sensor for the unreleased work. It bumps versions, builds Commander, folds doc
   and changelog fragments, commits and pushes the version branch, then opens its
   PR to main and requests auto-merge. It checks singleton queue admission once
   and returns. `--dry-run` prepares locally; `--no-watch` remains an alias.
   A factory worker cutting the release needs its task labelled `release-cut`;
   its commit and push guards then admit only the branch this command computed.
3. A failed enqueue leaves the prepared branch for retry. Rerun there with the
   same arguments. If main moved, the branch keeps the main commit it was cut
   from, which release PR admission validates; it merges main only when they
   conflict (another release landed, recalculating the version) or with
   `--merge-main`. Conflicts outside release files stop with exit 4. Resolve them
   on the release branch and rerun. Missing queue admission is exit 3. Use a
   durable CI completion reminder for follow-up; never block on a watch.
4. The merge queue proves the version commit and Release Prebuild builds its
   archives. Landing on main starts `release.yml`, which adopts those archives
   by tree id, checks ISA and launch smoke evidence, creates the annotated tag
   and GitHub release, and dispatches install-path proof. Verify actual host
   installation with `cas --version`; publication alone is not install proof.
5. Fill draft checksums with `release-published-receipt.sh --write-draft`, post
   through the Violet hub using `cas-release-notes`, and publish `cas-release-report`.
   Report main landing from GitHub `mergedAt`, publication from `publishedAt` and
   installation from its matching receipt. Missing endpoints stay unavailable.
6. If publication fails after landing, fix the cause on main and dispatch
   `gh workflow run release.yml -f dry_run=false`. It never replaces an existing
   release. A dry run uses `release-prebuild.yml --ref <branch>`, then
   `release.yml --ref <branch>` and removes its throwaway prerelease.

After retirement lands, a registered supervisor runs `cas release retire-trains`
once. It moves open legacy train children to main, records each decision, removes
the parent edges and supersedes the train epics. Historical release receipts and
measurements remain readable.
