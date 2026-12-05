### Fixed — Sync

- **A re-parked task replaces a close the other machine never applied** — Was: a task closed on one machine stayed Closed there when the other machine started and parked it again, and every later update from that machine was refused as an unproven reopen. Now: the second machine's park after the close replaces it and keeps its own branch anchor, and an older close can no longer end that park.
