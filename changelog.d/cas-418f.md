### Fixed — Scorecard

- **`cas ledger backfill` finishes at its default 30 days** — Was: one worker turn with hundreds of separate tool calls carried a tool timeline too large for a ledger row; the store refused it on every retry, so the backfill stopped with "historical turn writes are pending" and only a shorter `--days` window got past it. Now: that turn is recorded with its tool time left unsplit, so the backfill completes. A store that genuinely refuses writes still stops the backfill with the same error.
