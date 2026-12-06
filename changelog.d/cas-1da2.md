### Changed — Factory daemon

- **Writer-hold warnings name the QueueSelect hop and the lock wait** — Was:
  both QueueSelect writer hops logged as one "QueueSelect" label, and a hold
  past 1 s gave only its total, so a wait on another process's write lock looked
  like slow work. Now: the hops log as "QueueSelect rows" and "QueueSelect
  replies", and the warning adds `acquire_wait_ms` (time inside `BEGIN IMMEDIATE`)
  and `work_ms` (the rest) beside `elapsed_ms`.
