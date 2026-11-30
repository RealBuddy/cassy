### Fixed — Factory

- **Fast-forward lagging merge targets** — `worktree_merge` updates a checkout that only lags origin without disturbing unrelated untracked files. If tracked changes or an untracked collision block the update, Cassy names the affected paths instead of reporting diverged history.
