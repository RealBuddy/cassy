### Fixed — Cross-machine delivery merges

- **Stale peer parks** — When a peer task has no local worktree, Cassy checks that task in Cloud once before refusing the merge. A newly synced park goes through the usual merge checks. If the worktree is still missing, G-102 reports what the Cloud check found.
