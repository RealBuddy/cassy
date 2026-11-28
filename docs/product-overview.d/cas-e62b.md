## Core Concepts

### Claude supervisor state snapshots

Claude supervisors receive one bounded `<cas-state>` block through UserPromptSubmit, PostToolUse fallback or the MCP response appendix. Its seven fields show open asks, merge holds/conflicts, unresolved CI alerts, worker counts, train state, the next reminder and observed context usage. A shared locked hash receipt suppresses unchanged blocks and resets at SessionStart and PreCompact. Displaying an ask does not resolve it: a linked reply or a task action that resolves its blocker does. Operator messages and blockers retain their full bodies; typed wakes carry message handles; legacy untyped mail retains its full body. The separate Stop no-wake-source notice is removed. Legacy digest delivery remains compatible until the state delivery class is available.

CI reds stay listed until a recorded later green on their branch or train, or closure of the delivery at its alerted tip. Snapshot and receipt failures show a bounded `state: unavailable` diagnostic; a separate reset generation forces refresh even when the previous receipt cannot be deleted.
