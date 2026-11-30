## Core Concepts

When a parked delivery returns to its worker for conflict repair or rejected review findings, Cassy removes the exact delivery PR from GitHub's merge queue and disables auto-merge before reopening the task. A failed release leaves the delivery parked for retry. The worker can push its repair and deliver the new tip through `worktree_merge`.

When a peer review store cannot resolve the task repository on its host, it records the skipped PR release and its reason, then returns the task for changes.
