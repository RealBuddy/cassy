---
name: cas-ci-audit
description: Use when CI is slow, flaky, red for the wrong reasons or green when it should not be, or before redesigning a GitHub Actions pipeline; runs the read-only `cas ci audit` and turns its top fixes into tasks.
metadata:
  managed_by: cas
---

# Audit a project's CI

`cas ci audit` reads a repository's GitHub Actions history through `gh api`
and changes nothing. It judges job and step names, durations, conclusions,
logs and annotations, so it works for any language. It prints the three
costliest fixes first, then one line per detector.

## When to run it

- CI feels slow, a red main push turned out to be a stale test, or a job
  passed while doing nothing.
- Before you add, split or remove a CI job.
- After a CI change has run for a few days, to confirm the number moved.

## Procedure

1. **Check the API budget.** `gh api rate_limit --jq .resources.core`. The
   audit refuses to start when the budget is too small for the window; a busy
   repository uses about one call per run plus one per sampled log.
2. **Run it.** `cas ci audit --repo owner/name --days 3` (default 7 days,
   ending today in UTC; `--until YYYY-MM-DD` pins the window). Add `--json`
   for every finding with its run IDs and numbers.
3. **Read the top fixes first.** Gates and green jobs that let breaks in
   (c, d) rank above minutes because they hide real failures; then fixes are
   ordered by job-minutes saved.
4. **Confirm each finding before acting.** Open one named run or job from
   `--json` and check the log. The detectors are heuristics: a fan-in job is
   the job that starts after every other job finished; a "stale test" red is
   one whose fix commit touched only test files or assertions.
5. **File one task per fix you accept**, citing the audit numbers and one run
   ID as the baseline, and rerun the audit after the change lands.

## Detector key

| Line | Finds |
| --- | --- |
| a builds | jobs compiling or building the same push |
| b retests | the same source tree tested by more than one run; tests selected per green push |
| c gates | fan-in gates that pass while the jobs they gate were skipped or deferred |
| d greens | jobs that concluded success with error annotations or `##[error]` lines |
| e catches | jobs that never alone failed on a real break |
| f deaths | exit 143/137, lost runners, timeouts; peak memory where logged |
| g reds | red default-branch pushes: real, stale test, infrastructure or unresolved |
| h path | the job chain and the one job setting the wall time of the slowest runs |
| i cache | hit rates per job, rates seen at timeouts, cache fullness |

Done when each accepted fix is a task with a measured baseline.
