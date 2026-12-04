### Fixed — Factory

- **A supervisor notice's wake line names what happened** — Was: a merge outcome, pre-merge verification or candidate-ready notice woke the supervisor with "message from supervisor-notice:N", so each one needed an inbox read to learn its kind and task. Now: the wake line carries the notice kind, the task it names and the first clause of its outcome (at most 120 characters); a notice naming no task shows its kind and outcome.
