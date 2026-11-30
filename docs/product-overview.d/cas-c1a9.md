## Core Concepts

- **Parked code deliveries** — Workers park their deliveries with task close. Supervisors start merge admission with `factory action=worktree_merge`; a supervisor close on an unmerged parked delivery without active review returns the exact merge command instead of re-parking it.
