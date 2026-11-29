### Fixed — Coordination

- **An urgent interrupt with `blocker=true` and a `task_id` binds to that task** — Was: `coordination action=message urgent=true blocker=true task_id=<id>` read the `cas-blocker` tag CAS appends as the task id and refused with "task cas-blocker does not exist", so no interrupt was sent. Now: the supplied `task_id` is the binding for a single-worker target, and CAS envelope tag names are never read as task ids.
