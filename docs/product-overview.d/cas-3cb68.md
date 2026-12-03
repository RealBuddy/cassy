## Core Concepts

### CI audit

`cas ci audit` is a read-only analyzer for any repository's GitHub Actions history. It reads runs, jobs, steps, annotations and a sample of logs through `gh api`, judges them only by names, durations, conclusions, log lines and annotations (so it is language-agnostic), and prints a one-page report: the three costliest fixes first, gates and green jobs that let breaks in ranked above job-minutes, then one line for each of nine detectors. `--json` carries every finding with run IDs. The `cas-ci-audit` skill turns accepted fixes into tasks with a measured baseline.
