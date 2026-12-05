### Fixed — Factory

- **Supervisors stop getting wakes for work they cannot act on** — A delivery to the default branch now wakes only the crown holder that merges it (READY TO MERGE, CI completion and landed-on-target), instead of every supervisor. A refused close that finishes in the background wakes the supervisor once, not twice. Supervisor-stall alerts drop out of the per-turn state line once the next re-fire window passes, so hours-old alerts no longer repeat every turn.
