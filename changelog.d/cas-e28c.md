### Fixed — Factory delivery

- **A published child delivery closes and recovers after its epic branch is deleted** — Was: once an epic's pull request merged and `epic/<name>` was deleted, closing or recovering a child delivery whose commit was already on the trunk blamed an unreadable lane (or a commit "not an ancestor of epic/<name>") even though the lane and receipt were intact. Now: close and recover measure the delivery against the trunk that already carries it, and a deleted target that does not carry the delivery is named with the retarget command.
