### Changed — Factory

- **Claude supervisor state** — Turn and tool boundaries share a compact state snapshot with persistent open asks, merge holds, CI alerts, worker counts, train state and the next reminder. Unchanged snapshots stay quiet; session resets refresh them. Operator messages and blockers retain their full text. The Stop hook no longer emits the separate no-wake-source reminder.
