### Fixed — Factory

- **Parked branches can sync without rebuilding inherited Commander assets** — Pre-push checks use the advanced task target for a branch awaiting merge, so a release's version and bundle changes do not count as changes made by the task.
