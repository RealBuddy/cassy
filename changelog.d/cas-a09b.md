### Fixed — Factory

- **Artifact-only close recovery wakes the supervisor, not the worker** — A held automatic close with a current approval sends one recovery wake to the responsible supervisor instead of repeating worker-stall alerts. Codex's persistent Node REPL no longer counts as active work on its own; in-flight calls and advancing jobs still do.
