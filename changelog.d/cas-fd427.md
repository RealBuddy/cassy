### Fixed — Factory

- **Forced shutdown no longer publishes the project checkout** — Was: forcing
  down a worker that shared the project checkout (spawned without
  `isolate=true`) pushed a rescue ref of every dirty and untracked file in it,
  customer-derived docs included, to `origin`. Now: the shared checkout stays on
  disk and no rescue ref is written or pushed for it; isolated worker worktrees
  are still rescued as before.
