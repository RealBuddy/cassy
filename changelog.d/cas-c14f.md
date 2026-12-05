### Fixed — Factory

- **Worker status filters** — Look up one worker by name or ID. Fleet status hides workers dead for over an hour unless `full=true`.
- **Acceptance checklist in self-review** — Incomplete acceptance criteria appear as an advisory when a worker requests or reads self-review.
- **Shell write guard** — The guard recognizes executable variables with known values and allows read-only input process substitution while checking the commands it runs.
- **Task completion reminders** — `task_closed` registers the same reminder as `task_completed`.
