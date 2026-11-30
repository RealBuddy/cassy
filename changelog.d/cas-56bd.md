### Fixed — Factory watchdog

- **Unattended staffing respects worker reservations** — The watchdog counts each worker reserved by a spawn request until registration or failure, and skips tasks that already have a worker on the way.
