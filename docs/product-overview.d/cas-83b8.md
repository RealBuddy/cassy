## Core Concepts

- **Recycled workers resume their task** - a worker recycled by a context checkpoint boots into the work it still holds: a Claude replacement's launch prompt names the task to restart and the saved HANDOFF.md, and a Codex replacement receives the same brief through the readiness-gated queue. A second recycle request for a worker whose replacement is already launching is absorbed: it stops nothing, reports no failure and keeps the worker's task assignment.
