### Fixed — Factory

- **Close no longer hangs on small Git archive pipes** — The dead-code check drains Git's archive padding before waiting for the process to exit.
