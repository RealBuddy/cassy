### Fixed — Factory

- **Restore builds and pushes in sandboxed macOS Claude workers** — Capped builds use a worker-local sccache socket and cache. Pre-push checks use private release scratch so fast rows can run with the sandbox enabled.
