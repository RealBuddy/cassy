### Fixed — Factory

- **Disk-pressure cleanup handles older project databases** — Mixed-version projects no longer block reclamation when an older database lacks the review dispatch field. The sweep still protects evidence referenced by live tasks across projects.
