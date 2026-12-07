### Fixed — Cloud task sync

- **A delivery parked on another machine reaches the lead even after a concurrent target fix** — Was: when the lead corrected a task's target in the same minute a peer parked it, the lead skipped the park as a stale lifecycle write, kept the task Open with no parked branch, and `worktree_merge` could only say "retry after sync", so the delivery sat unmergeable. Now: the park wins the task's state on both machines and the lead's target correction is kept; if a sync still leaves the lead behind, the refusal names `cas cloud sync` and `cas cloud conflicts`.
