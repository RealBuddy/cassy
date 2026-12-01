## Core Concepts

- **Supervisor stall wakes** - an idle supervisor is woken only for the focused epic's exit steps: merging a ready delivery, closing an already-merged one, or assembling the epic. Ready or open tasks alone never wake it and the daemon never staffs them on its own; this replaces the earlier supervisor idle-staffing nudges.
