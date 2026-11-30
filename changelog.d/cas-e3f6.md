### Fixed — Factory

- **Keep platform-specific tasks on the right OS** — Worker spawns for tasks titled `macOS:` or `Linux:` now route only to a host running that OS or tell the supervisor where to retry. A platform-risk declaration by itself does not change routing.
