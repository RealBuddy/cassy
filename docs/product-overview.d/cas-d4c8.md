## Core Concepts

- **Parked workers free their slot** - the worker census counts a worker whose only task awaits a merge verdict apart from live workers, so it fills no slot of `factory.max_workers` and spawn admission ignores it. `worker_status` appends "N parked awaiting merge" to the capacity line. When the task bounces back to in-progress the worker counts again; its resume is never refused.
