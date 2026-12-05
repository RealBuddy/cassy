### Fixed — QA

- **Reused walk captures are refused** — `cas qa ledger check` now rejects a schema-2 ledger whose graded steps cite the same screenshot bytes, even from different file paths, so one frame can no longer grade two steps.
