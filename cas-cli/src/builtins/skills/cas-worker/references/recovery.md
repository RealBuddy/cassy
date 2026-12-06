# Recovery — Rejections and Interrupted Work

Read for a rejection, blocked work, interruption or branch transition.

## MERGE REQUIRED

1. The supervisor owns the merge venue, so never open or merge a PR yourself.
   Fix what the exact error names; never bypass close with `status=closed` or
   an invented verification record.

### While the merge is pending

- Wait on an event reminder, never a timed poll. For `local_merge`, one
  `branch_contained_in` reminder for the delivered SHA and target is that event.
- Check ancestry (`git merge-base --is-ancestor <tip> <target>`) once per
  supervisor message, never in a self-reminder loop.
- When the supervisor says it owns the merge, cancel reminders
  (`coordination action=remind_cancel`) and stay idle until it messages you.

## Queued successor and branch reuse

Cassy may already have started a queued successor on its task branch; continue
it. Checkpoint dirty work before changing history. Merge the target
into a parked delivery or a branch with an active completion receipt or review;
never rebase those reviewed tips. A pushed checkpoint on an owned InProgress
task is not a park, even when commit-time branch/anchor capture exists. After an
explicit supervisor sync request, checkpoint first, rebase onto its named target,
and push with `--force-with-lease=refs/heads/<branch>:<observed-checkpoint-sha>`.
H-40 checks task ownership, recorded start ancestry and delivery/review state;
unknown state refuses. A stale lease refuses rather than replacing a peer push. A fresh task whose checkout
still holds an earlier PR starts on `factory/<name>-<task>` from the target and
leaves the earlier branch alone.

## Blockers and review waits

1. Wait for the reply and record its decision. For approved work in the same
   scope, run `task action=start id=<task-id>` directly from Blocked; omit
   `status=open`. Start resumes the worker without replacing an existing exact
   delivery/verification proof. Keep supplemental findings in progress notes.
   If the approval requires changing reviewed scope or proof, ask the supervisor
   to recover that proof cycle before making those changes; workers cannot
   invalidate it. Mark model action you did not observe NOT VERIFIED.

## Verification-required close

The refusal says whether Cassy already delivered the dispatch; send only the
blocker it names, if any. To wait, set `status=blocked` with exactly this
blocker note, which stays quiet (any other text wakes the supervisor as a real
blocker):
`Verification required: exact dispatch <dispatch-id> must record a verdict before close.`
Start no other task meanwhile; after five minutes without a needed response,
read task state and send one follow-up.

## Universal denial or connectivity failure

If every MCP call is denied or fails, keep the error, inspect `.mcp.json` and the
`cas serve` process, and report it; a stale runtime may need a respawn. Never
edit SQLite or change identity or environment to bypass a denial. A
workspace-path denial means using the worktree, task artifacts directory or
harness scratchpad. A recurring "fixed" CAS bug is a runtime/source mismatch to
report before filing a duplicate.

## Interrupted assignment or checkout

- Reassignment or stand-down: checkpoint authorized work, push unless
  local_merge, note done and remaining work with the SHA, and stop editing.
- Conflict: checkpoint before rebasing onto the supervisor's named branch;
  resolve owned conflicts and escalate unowned ones with files and hashes.
- Failure outside your diff: run the same check on the base when permitted and
  report which side failed. Rust checks/tests follow [discipline.md](discipline.md).
- Missing submodule: inspect the main checkout's copy first; never silently
  change dependencies.
