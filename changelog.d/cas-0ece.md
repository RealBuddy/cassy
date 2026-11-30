### Fixed — Factory Accounts

- **Exhausted verification accounts** — Automatic verification retries the same dispatch on another eligible account when a provider reports exhausted credits or usage. If none are available, Cassy asks the supervisor once. Automatic worker spawns no longer inherit a known exhausted account.
