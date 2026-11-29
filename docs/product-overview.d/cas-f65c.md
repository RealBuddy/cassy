## Core Concepts

- **Unattended staffing** — When the supervisor stays silent with ready epic work and free worker capacity, the watchdog re-wakes it on its normal cadence, even with no worker live or with the focused epic waiting on the operator. After the third unanswered wake, the daemon queues one fresh worker per highest-priority ready task itself, within the worker cap. Supervisor activity hands staffing back to the supervisor.
