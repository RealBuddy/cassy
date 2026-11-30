### Fixed — Factory

- **Isolated workers recycle after package-local runs** — Clearing or recycling a worker checks its checkout's build lease even if a run started in a package directory and ended without an exit code. Runs outside the worker's private checkout still block recycle.
