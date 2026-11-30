## Core Concepts

While a task-scoped worker spawn is unresolved or still launching, retries with the same arguments return its original receipt. Once the spawn settles, an identical unkeyed request can staff the task again, subject to normal assignment checks. Supply a `request_id` and reuse it with the same arguments to reconcile a specific dispatch even after it settles.
