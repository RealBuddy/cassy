### Fixed — Factory

- **Train readiness wakes once** — Cut polling, green CI and the progress watchdog share one readiness notice per train tip and child status set. Unchanged trains no longer wake their supervisor every minute; stall escalation remains independent.
