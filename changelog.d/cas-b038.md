### Fixed — Factory

- **Resume retargeted worker deliveries** — Starting a worker for a parked task carries its changes onto the current target, so retiring an epic branch no longer leaves Codex with outdated project hooks.
- **Reclaim idle release scratch on macOS** — Release cleanup recognizes the idle-owner record and still checks the scratch lease before removing files.
