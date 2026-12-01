### Fixed — Factory

- **Active supervisor stays live between calls** — Was: a supervisor making only MCP calls could read as not live, so merge and train actions refused and armed merge retries stopped. Now: any MCP call from the registered caller refreshes its heartbeat.
