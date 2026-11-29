### Added — Scorecard

- **Scorecard tallies supervisor slips per project per week** — Was: a verifier rejecting a delivery the supervisor had already moved to merge, a red-CI override that later proved wrong, and the operator repeating an ask all cost time the scorecard never counted. Now: `cas scorecard` lists, per project and week (Monday UTC), how many of each happened, the task or ask behind them and the minutes lost, from stored rows. An unreadable prompt record shows as unknown, never zero.
