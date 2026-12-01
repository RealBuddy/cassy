### Fixed — Factory

- **Consistent account evidence across concurrent spawns** — Concurrent spawn requests previously ran separate login probes, so one could select an account while another reported it unavailable and listed its alias again (GH #2590). Requests now share one login observation per account folder, reuse definite answers for up to 30 seconds, and refresh when local login files change. Spawn notices show each account once with the source, timestamp and age of the login or quota evidence. Account-selection policy is unchanged.
