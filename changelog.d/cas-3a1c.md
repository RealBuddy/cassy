### Fixed — Factory

- **A worker's own completion reminder wakes it** — When a worker sets a `ci_completed` (or other completion) reminder for itself, a green result now wakes its idle pane. These reminders were previously stored as quiet state, so green tips waited hours to be parked.
