---
name: cas-servers
description: Use when starting, inspecting, or stopping a long-lived local server, watcher, API stub, preview, or Playwright webServer.
metadata:
  managed_by: cas
---

# Long-running servers go through the registry

## Rules

1. **Always pass `task_id`.** An unattributed server is the thing this registry exists to end.
2. **Stop what you started**, especially anything `shared=true`. `server_stop` before you
   close your task, or name it explicitly in your handoff.
3. **One-shot commands do not belong here.** Builds, tests, migrations, scripts that exit on
   their own — run them normally and wait for them.

## Not for

- Commands that finish by themselves (`npm run build`, `cargo test`, `pytest`).
- Anything you need the output of *right now* — the registry captures output to a log
  rather than returning it.
- Background work that is really a task: use a factory worker, not a server.
