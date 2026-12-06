---
name: cas-ci-audit
description: Use when CI is slow, flaky, red for the wrong reasons or green when it should not be, or before redesigning a GitHub Actions pipeline; runs the read-only `cas ci audit` and turns its top fixes into tasks.
metadata:
  managed_by: cas
---

# Audit a project's CI

## When to run it

- CI feels slow, a red main push turned out to be a stale test, or a job
  passed while doing nothing.
- Before you add, split or remove a CI job.
- After a CI change has run for a few days, to confirm the number moved.

## Procedure

1. **Confirm each finding before acting.** Open one named run or job from
   `--json` and check the log. The detectors are heuristics: a fan-in job is
   the job that starts after every other job finished; a "stale test" red is
   one whose fix commit touched only test files or assertions.
2. **File one task per fix you accept**, citing the audit numbers and one run
   ID as the baseline, and rerun the audit after the change lands.

Done when each accepted fix is a task with a measured baseline.
