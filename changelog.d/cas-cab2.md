### Fixed — Factory

- **A recycled worker can find a supervisor decision it was only handed** — Was:
  a supervisor reply that reached a worker's terminal just before a restart,
  but was never confirmed shown, appeared nowhere in the worker's resume brief,
  and a plain inbox check came back empty, so the worker could re-ask or
  proceed without it. Now: the resume brief lists those messages by id (never
  their text, up to 8) with the exact `inbox_poll notification_id=<id>` read
  that returns the body.
