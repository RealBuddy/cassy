## Core Concepts

### Bounded tool reads

`factory action=worker_status`, `factory action=epic_status id=<epic>` and `factory action=gc_report` default to summaries under 1,500 bytes. `coordination action=remind_list` uses the same budget. Each answer includes its `full=true` command; full views retain the complete existing detail. Explicit worker `summary_mode=true` retains the fast diagnostic view, and `detail=true` retains deferred relay inspection. GC JSON and inventory pages remain available.

Task show and notes keep their 2,000-byte default budget and lead with status, assignee, recorded source branch and next action. `full=true` and UTF-8 byte cursors remain lossless. The coordination schema publishes the reminder full-detail flag.

Compact worker status also retains prior factory session labels for workers carried forward after a supervisor restart. Those labels use the same scoped, deduplicated worker registrations as the roster count.

Default worker status uses the same recovery and state collection as the full view, including stale worker cleanup and orphan task recovery. Compact rows retain assignments, inbox depth, usage limits and reset times, clone paths and supervisor epic attribution. Epic summaries retain the integration target, merge verdict and stacked landing order.
