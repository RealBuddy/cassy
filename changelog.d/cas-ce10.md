### Fixed — Factory

- **Identify the holder of a busy receipt lane** — Retrying a supervisor test receipt now identifies an in-progress receipt write or capped worker run when holder details are available. Concurrent writes still share the worktree's exclusive lane lock.
