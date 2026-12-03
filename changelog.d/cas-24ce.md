### Fixed — Factory auto-return

- **A corrected delivery that goes red returns to its worker again** — Was: after one red required lane, every later red head of the same task skipped the automatic return and waited on the supervisor. Now: each failed head returns the task to its worker once.
- **A running owner with a late heartbeat gets the finding** — Was: a pre-merge finding for an owner whose process was proven running but whose heartbeat lagged was left with the supervisor. Now: the finding wakes that owner in its registered factory session, and its pane is never recycled.
