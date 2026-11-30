### Changed — Factory

- **Fewer supervisor wakes for one merge** — A second approval of the same delivery candidate (same task, tip, target and review context) no longer wakes the supervisor; an approval after the target or review context changes still does. While an automatic merge waits on pending CI with its retry armed, the hold is state: red or stopped CI wakes, and the landing is a receipt. A candidate-preparation hold still wakes once per approved candidate.
- **Routine receipts are state** — A spawn cancelled by the supervisor's own shutdown, an unkeyed spawn-base warning, a rapid-response window that closed with nothing skipped, and a worker's startup target-seed provenance no longer wake their recipient. `inbox_poll` still reads each one.
- **Wake lines are read only at the start of a line** — A message handle quoted mid-sentence (`… it said wake: status from w (msg 9) · state below`) is no longer taken for a machine wake, so an operator turn that quotes one stays the operator's.
- **Codex snapshot only when it is used** — A selection whose supervisor rows all arrive whole no longer renders the Codex state snapshot.
