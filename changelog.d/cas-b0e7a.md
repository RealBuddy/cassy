### Fixed — Supervisor state line

- **State line lists only live asks and repairs** — Was: an ask the supervisor acknowledged without a reply, a blocked relay for a cancelled or closed task, and a re-parked delivery with a stale repair flag stayed listed. Now: an explicit acknowledgement settles the ask, a terminal task resolves its blocked relay, and "changes requested" shows only while the delivery sits at the rejected tip.
