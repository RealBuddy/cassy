### Fixed — Factory daemon

- **Blocked tasks stop holding the store writer every tick** — Was: each
  refresh tick reconciled every worker-assigned blocked task on the store
  writer, about 48 ms each on a 7,500-task store (450 ms on a cold daemon), so
  quiet ticks held the writer for seconds. Now: a blocked task is reconciled
  when it first blocks, when its row changes, and at most every 30 seconds
  otherwise, so deadlines its row does not show still fire.
