## Core Concepts

- **Worker status and reminders** — `factory action=worker_status id=<name-or-id>` returns one worker's liveness. Fleet status omits workers dead for over an hour, and `full=true` includes them. A reminder registered with `remind_event=task_closed` fires on the same completion event as `task_completed`.
- **Acceptance criteria in self-review** — Worker self-review includes checklist coverage advisories before the worker parks the delivery.
