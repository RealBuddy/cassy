### Fixed — Factory

- **Delivered or queued work no longer reappears as ready** — A task that recorded only its start, with its branch already on the target or in an open or queued PR, is omitted from ready and available lists and the idle-supervisor nudge. Spawning onto it names the delivery instead of resetting the assignee.
