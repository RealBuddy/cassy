### Fixed — Factory workers

- **A parked worker fixes its own delivery** — The worker stays live and idle until its task merges, closes or is cancelled. A merge conflict or the supervisor’s `request_changes` wakes the same worker on its own branch. A verifier rejection reaches the worker through the supervisor’s `request_changes`. The worker takes no new task while parked.
