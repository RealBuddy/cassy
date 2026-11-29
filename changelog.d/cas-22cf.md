### Fixed — Factory workers

- **A parked worker fixes its own rejection** — Was: a worker shut down as soon as it parked, so a pre-merge rejection or `request_changes` found no live worker and the supervisor had to spawn a fresh one and transfer the branch. Now: the worker stays live and idle until its task merges, closes or is cancelled; a rejection wakes that same worker on its own branch, and it shuts down at close as before. It still takes no new task while parked.
