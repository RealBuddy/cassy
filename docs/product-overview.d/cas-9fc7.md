## Core Concepts

- **Supervisor clears itself near its context budget** - the automatic handoff and clear start at 90% of the supervisor's context budget (the lower of 80% of the reported window and `factory.supervisor_wake_input_budget`), at the next idle boundary, instead of only after a turn crosses the budget. The supervisor's `<cas-state>` block has six fields and no longer shows the supervisor's own context usage.
