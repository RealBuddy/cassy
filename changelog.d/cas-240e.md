### Fixed — Factory

- **A returned delivery's start refusal names the way onto its branch** — Was:
  a reassigned worker left on a returned task's recorded delivery branch, or on
  its own earlier per-task branch, was told to cut a fresh branch from the
  target, which drops the reviewed tip (GH #2844). Now: the refusal names
  `task action=transfer adopt_branch=true` for that task, which moves the worker
  onto its own per-task branch at the recorded tip. Start still accepts no
  foreign branch.
