### Fixed — Factory shutdown

- **Stopping a worker no longer leaves a lock on the main checkout** — Was: a worker's session end ran `git status` in the main checkout, and a worker killed mid-run left a holderless `.git/index.lock` that made the next `worktree_merge` refuse with `TARGET_DIVERGED_FROM_ORIGIN`. Now: session end inspects and records the worker's own worktree, and the session-end and worktree-inventory status probes run with optional locks off, so a killed probe cannot leave `index.lock`.
