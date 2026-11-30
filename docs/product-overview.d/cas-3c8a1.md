## Core Concepts

When a live worker loses its Cassy MCP channel after listing its tools, the factory sends its supervisor one recovery notice for the outage. The supervisor can reconnect the channel in the worker pane or use a checkpointed recycle. Reconnecting in the same live pane keeps the worker's identity and active task lease.
