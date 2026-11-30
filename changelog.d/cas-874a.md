### Fixed — Factory

- **Reused workers refresh their commit guard** — Release-cut workers can
  commit on their recorded release branch even if their worktree previously
  held an older guard. Existing project hooks still run.
