### Fixed — Worker capacity

- **Workers parked awaiting merge no longer fill worker slots** — Was: workers whose only task sat awaiting a merge verdict counted toward `factory.max_workers`, so spawns were refused with "limit reached" while those workers sat idle. Now: they are counted apart and fill no slot, `worker_status` shows them as "N parked awaiting merge", and a worker whose task bounces back counts again.
