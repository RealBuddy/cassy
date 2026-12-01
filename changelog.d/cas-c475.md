### Fixed — Factory

- **A slow test receipt record answers a receipt, not UNKNOWN** — Was: a supervisor `record_test_receipt` that outlasted the 55-second response budget failed with "mutation outcome UNKNOWN", and a retry could record the receipt again. Now: it answers `IN_PROGRESS` with a durable receipt file that settles to `COMMITTED` or `NOT_COMMITTED`, the task gets a note when it finishes, and an identical retry returns that receipt instead of recording again.
