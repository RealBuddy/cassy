### Fixed — Factory delivery

- **A task in a repository with no remote starts on a local delivery route** — Was: a factory task created without a `delivery_mode` defaulted to `push_branch` even when the repository had no `origin`, so the worker finished, tried to push, failed with exit 128 and blocked until the supervisor switched the mode by hand. Now: such a task defaults to `local_merge` (the worker commits, the supervisor merges) and records a decision note saying so. An explicit `delivery_mode`, an epic's mode and repositories that have an `origin` are unchanged.
