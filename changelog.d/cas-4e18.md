### Fixed — Factory

- **A context respawn no longer floods the supervisor while a detached run owns the build** — the checkpoint recycle waits until the worker's detached run exits, then queues once, instead of re-queuing and being refused about every 10s.
