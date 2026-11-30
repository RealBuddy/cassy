### Fixed — Factory

- **Stranded parked deliveries surface** — Was: a parked delivery whose epic branch was deleted from origin, or whose release train had already landed on the trunk, sat unmerged with no notice. Now: the supervisor gets one notice that lists each stranded delivery with its retarget command.
- **Retargeting a blast-radius task** — Was: `task update` refused any change to a blast-radius task with no proof targets, including `proof_scope_fix target_branch`. Now: the update goes through, and the missing proof targets stay advisory, as they are at create.
- **Build route under a dead assignee** — Was: a cross-machine build route stayed in force while the task's assignee was a dead worker, so spawns kept routing to a departed peer. Now: the route expires when the peer has departed and the assignee has no live registration.
