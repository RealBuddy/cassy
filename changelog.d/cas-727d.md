### Fixed — Factory merge

- **Reuse the receipt for a slow merge** — Identical in-flight tracked merge requests share a receipt. Confirmed publication appears in the receipt before close follow-up, so supervisors can check the landed commit without resubmitting the merge.
