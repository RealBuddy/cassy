### Fixed — Factory

- **Repair queued deliveries without a manual dequeue** — Returning a delivery for changes now removes its PR from the merge queue and disables auto-merge before waking its worker. Failed GitHub operations retain the parked delivery for retry; the repaired tip is queued through `worktree_merge`.
