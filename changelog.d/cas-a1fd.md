### Fixed — Factory

- **Retry artifact writes without shell lookups** — When the workspace guard cannot resolve a shell write target, it offers a copyable assignment for the active task’s existing artifact directory. The retry still passes through the usual write-root checks.
