### Added — Factory

- **Host-operations handoff** — Cassy refuses worker spawns for tasks labeled `host-operations` and directs supervisors to an authorized operator on the intended host. Worker privileges do not change.
