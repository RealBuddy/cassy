## Core Concepts

When a Cassy source delivery adds a gate code, task close checks the target and active peer delivery branches for competing allocations before it parks. The worker can choose another code and push again without waiting for a peer to land.
