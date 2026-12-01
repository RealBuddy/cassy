### Fixed — Developer testing

- **Portable macOS fixtures** — Relay rotation and retained-worker tests resolve temporary-directory aliases before checking secure state and worktree paths. The GC test verifies reclamation on Linux and preservation when native process evidence is unavailable on macOS.
