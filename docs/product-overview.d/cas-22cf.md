## Core Concepts

- **Workers live until their task closes** — A factory worker that parks a delivery stays live and idle until the task merges, closes or is cancelled. A merge conflict or the supervisor’s `request_changes` wakes the same worker on its own branch so it can fix the delivery and park again. A verifier rejection reaches the worker through the supervisor’s `request_changes`. The worker takes no other task while parked.
