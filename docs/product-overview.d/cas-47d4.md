## Core Concepts

- **Supervisor stall wakes** - besides the focused epic's exit steps, an idle supervisor is woken when no worker is running, a task a worker could start is waiting, and a worker slot is free. The wake repeats every ten minutes, is not silenced by the supervisor's own reminders, and an open operator question or a project hold still silences it. This narrows the rule that ready tasks alone never wake the supervisor.
