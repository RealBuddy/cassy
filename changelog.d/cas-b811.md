### Fixed — Factory close

- **A reviewed correction that merged now closes its task** — Was: when a worker pushed a correction after parking, pre-merge review approved the corrected lane and the merge landed it, yet close refused with MERGE REQUIRED [G-65] because the task still pointed at the earlier parked commit, so the merged delivery stayed stuck awaiting merge. Now: close accepts the reviewed, landed delivery when the parked commit is part of it; an anchor outside the reviewed source, or a landing that differs from the reviewed tree, still refuses.
