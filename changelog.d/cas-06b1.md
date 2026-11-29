### Changed — MCP tools

- **Compact status answers** — Worker status, reminder lists, epic status and GC reports now default to summaries below 1,500 bytes with a full-detail command. Task show and notes lead with status, owner, source branch and next action while preserving full reads and byte paging.
- **Worker continuity after supervisor restart** — Compact worker status preserves each surviving worker's prior factory session when its registration moves to the restarted supervisor.
- **Actionable compact status** — Default worker status keeps task and inbox state, provider limits, worktree paths, supervisor epics and worker death recovery. Epic summaries retain the target branch, merge verdict and stacked landing order.
