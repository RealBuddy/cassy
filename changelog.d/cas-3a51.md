### Fixed — Factory

- **Safe spawn retries** — Repeating an unsettled task-scoped worker spawn returns the original receipt instead of queuing another worker. Once the spawn settles, ordinary requests can staff the task again.
