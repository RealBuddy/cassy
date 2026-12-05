## Core Concepts

- **Supervisor stall wakes** - the idle-factory wake (no worker running, a startable task waiting, a worker slot free) stays silent while the operator holds the next move: an open operator question, standby or a project hold. A supervisor reminder due within the stall interval also silences it, as it silences every other stall wake. This replaces the earlier rule that the supervisor's own reminders never silence it.
