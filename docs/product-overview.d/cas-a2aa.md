## Core Concepts

- **Gate-run merge hold** — A merge into a branch whose open PR into the default branch has a gate run in flight on its head (or a QA walk bound to that head) is queued rather than pushed, because a push would cancel that run. When the run finishes, the factory daemon lands every queued merge for that branch in one pass, each through its normal gates. A supervisor `worktree_merge` with `supervisor_override=true` and a `reason` merges immediately. If GitHub cannot be read, nothing is held.
