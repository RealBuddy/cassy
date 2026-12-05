### Fixed — Cloud sync

- **Team pull no longer hides teammates' tasks** — Was: a task id left in the local quarantine list by an old cleanup hid every later task that reused the short id, so a peer's parked delivery never arrived and `cas cloud pull` said "nothing newer". Now: a task this project owns that was created after the quarantine entry is pulled, and a host that skipped rows this way re-pulls once automatically.
- **Team pull survives a busy database** — Was: one locked write failed the whole team pull with "database is locked". Now: the pull retries after a short wait and only fails if the database stays locked.
- **`cas cloud pull` exit code** — Was: a pull that printed "Pull incomplete" still exited 0. Now: it exits non-zero.
