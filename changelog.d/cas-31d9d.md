### Fixed — Factory

- **Quiet pending close verification** — The progress watchdog waits for a task's active verification dispatch before relaying its held close to the supervisor. Other tasks' close gates still relay.
