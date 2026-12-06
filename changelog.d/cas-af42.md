### Fixed — Cloud sync

- **Turn sync continues after a payload refusal** — Cloud used to leave later turns waiting behind one invalid payload. Cassy now counts and logs the refusal and keeps syncing later turns.
