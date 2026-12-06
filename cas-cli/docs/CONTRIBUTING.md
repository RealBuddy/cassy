# Contributing to Cassy

## Managed Slack file replies

Never retry an uncertain reply with a new request ID.

## Approval registry stamps

Never pick a new gate code by hand: `cas gates next --task <id>` reserves the next free one.

Delivery-stage registry declarations use `gate[CODE stage integrity]: Title` or
`gate[CODE stage as-of]: Title`. The generator rejects an absent or unknown
classification at park, close-after-merge, epic-close, merge-admission and
train-merge stages. Integrity covers current identity, content, ancestry,
authority and concurrent publication; review, proof and quality requirements
use as-of policy. Other stages keep their existing declarations.

## Native Codex verifier identity

Use the daemon-owned verifier, which reviews close and candidate dispatches;
retrying the close or merge that opened a dispatch starts one replacement. A native child that observes its
parent's identity returns that evidence without recording a verdict, including
`status=error`. A registered supervisor may record a verdict directly, with
`supervisor_direct` provenance, only on mechanical evidence (counts, receipts,
logs, CI results).

## Selected-session stores and live phase freshness

Bridge and hub session routes resolve the selected session's `project_dir`
with `find_cas_root_ignoring_env`. A process-wide `CAS_ROOT` can belong to the
project that launched a multi-project hub, so it cannot select another session's
stores. This applies to inbox peek/poll/ack/count, ping, activity, messages,
status and SSE, and artifact URLs. The bridge's explicit `--cas-root` is a
fallback only when session metadata has no resolvable project; without either,
resolution fails. This is a shared session-store policy, not a phase-only override.

## Coordination messages and reminders

Worker `target=supervisor` routing and its diagnostics use the same registry
snapshot and heartbeat liveness policy. A registered but unavailable owner
does not fall through to another supervisor. Multiple live pane names are
ambiguous; same-name restart rows retain successor ordering. Session metadata
cannot select a supervisor stamped to another factory session.
An unresolved message returns `rule_id=worker_supervisor_unresolved`, a
`reason` (`owner_unavailable`, `ambiguous_owner`, `no_session_owner` or
`no_factory_session`) and supervisor rows with status, session, heartbeat and
`live`. Restore the owner or repair the binding before retrying.

An authenticated worker sends `coordination action=message target=supervisor
kind=respawn task_id=<task> summary="Context checkpoint" message="<return contract>"`
after committing/pushing and writing `HANDOFF.md` in its task artifact directory.
This typed status queues the existing `recycle_worker` path with the worker's
recorded recipe and task bindings. The director processes the recycle; its
supervisor copy is a quiet receipt. Requests are limited to one per worker and
factory session every ten minutes, persisted across replacement and daemon
restart. Recycle's existing unsaved-work and recipe refusals still apply.
The replacement's resume brief links its saved `HANDOFF.md` when present.
Ordinary `kind=status` messages, including prose saying `need: respawn`, retain
their action-wake behavior. This authenticated worker contract is MCP-only;
the external `cas factory message --kind` CLI remains for Commander turns.

Supervisor follow-ups about a worker's current InProgress or Blocked task remain
conversation, including `kind=answer` and messages with an explicit `task_id`.
They do not assign work again or replace the recorded delivery start. Ownership
matches the worker's registered name or id; messaging cannot take another
worker's task. Fresh assignments retain their normal stale-task checks.

Agent-facing message provenance and pointer wakes stamp the current render time
in the host's local timezone (`TZ` when set), in twelve-hour form with a zone
(for example `6:36 AM ET`). Queue age and first/replay provenance remain separate.
Supervisor clock times and ETAs require a clock read or measured start that turn.

`cas factory message --session <name> --project-dir <project>` uses the
destination session's store and queue session, even from another factory's
shell with inherited `CAS_ROOT` and `CAS_FACTORY_SESSION`. Either selector
can be used alone. Explicit `--project-dir` and `--cas-root` must resolve to
the selected session's store; conflicts fail before enqueueing. The success
line and JSON `session` field name the session written to the queue.

An external CLI message to the selected supervisor is inbox-only. The
recipient can read it at the next hook or inbox poll. For a wake, send
`coordination action=message` through an authenticated MCP session that
can address the recipient. The CLI reports this route in JSON as
`delivery_mode: "inbox_only"` and `wake_route: "authenticated_coordination"`.
With `--wait-ack`, a successful enqueue still exits zero. JSON includes
`transport_observed`, and `ack_event_id` appears when the CLI found a
matching transport event. The terminal receipt also reports when the wait
expired without observing transport. Recipient acknowledgement is separate.

Planning recall at task creation and worker spawn requires matching content terms;
weak incidental matches stay silent. Each recalled item and operation lesson is
shown at most once in a harness session. Spawn lessons tagged for a harness are
shown only when that harness is selected. Upkeep advisories at close remain in
the immutable receipt details and task notes.

Worker-owned reminders end on shutdown or a terminal bound task, including
cross-session and suspended waits. Supervisor-owned cross-session event watches
retain their completion semantics. A supervisor-stalled prompt requires the
configured interval of observed actionable idle time, readable worker holds,
current open tasks, and the existing pinned-epic assignment boundary.
With no focused epic it does not propose the project's open backlog. Explicit
worker queues continue independently; idle workers do not authorize new scope.

Authenticated messages directed to a supervisor wake its idle pane, including
peer field reports with no `kind`. The first message opens a fixed burst window
(`factory.supervisor_message_debounce_secs`, default 20 seconds, range 0–300).
Messages selected together share one body-bearing PTY turn, with each message's
identity and delivery receipt preserved. Task-bound action envelopes retain
individual stale-task revalidation. Busy panes, tool calls and drafts defer.

`kind=receipt`, pure acknowledgements such as “thanks, received”, broadcasts and
`wake=false` do not start turns; their bodies remain readable at the next turn.
A rolling sender/recipient cap (`factory.supervisor_message_wakes_per_hour`,
default 6) holds further status wakes and places a readable notice in the inbox.
Held senders receive one deduplicated notice with the earliest cap retry time;
peer feedback is persisted to the existing outbox for automatic delivery.
Substantive linked replies, asks, answers and blockers bypass the cap and debounce.
Explicit quiet and receipt intent remains quiet. Other senders retain their own budget. Restarting the daemon retains
the ledger and cap. Use `coordination action=message_status notification_id=<id>`
for wakes in the last hour, measured turns, median input+output tokens per woken
turn and maximum observed start latency. Claude/Codex usage is matched to the
message id in the harness transcript; missing, truncated or unfinished evidence
reads `unmeasured`. Claude input includes cache reads and writes; Codex usage is
the cumulative input/output delta across that turn. Transport alone never proves
that a model started or consumed tokens.

At each newly recorded supervisor turn, `supervisor_auto_clear` reads the
latest call's input occupancy, including cache reads/writes once. Its threshold
is 80% of the harness-reported `model_context_window`, capped by
`factory.supervisor_wake_input_budget` (default 300,000; 0 disables). Claude
transcripts omit the window, so `cas statusline --with-session` records
`context_window.context_window_size` per supervisor session under
`supervisor-auto-clear/windows/`. Without a reported window, only that
configured per-call cap applies; capacity is never inferred from a model name. Cumulative wake billing cannot trigger a clear.
If the wake ledger exceeds the cap while the latest call is below the context
threshold, the supervisor inbox gets one quiet line with both measurements.
It acts only at an idle
boundary: the turn has ended, no newer turn is running, no delivery-target
lock is held, no `release-repair` task is open, and
no operator ask or operator message is waiting. Otherwise it defers to a later
turn end. It saves a role-supervisor handoff memory from the session-end lane
snapshot (with a JSON receipt under `supervisor-handoffs/`). The auto-clear
projection includes only in-progress and awaiting-merge tasks, active/idle
workers, recent operator decisions and pending actor/kind/task/age summaries.
It caps each section at 100 receipt rows, reports omissions, and bounds the
injected sections separately. Full histories remain in their stores. It gives the
supervisor one turn to save judgement as a handoff, merges that under the
facts, and queues the context-reset control to the supervisor pane. When the
new transcript records the `/clear`, it queues the handoff to the new session.
Codex saves the same handoff and restarts only its supervisor pane; SessionStart
restores that handoff while the factory and workers continue running.

Codex's user hook layer drains pending factory mail through `UserPromptSubmit`.
Both Codex hook layers also surface mail after Cassy MCP tool calls. Supervisor
wakes resolve the registered supervisor harness, account and project rollout;
unbound Codex sessions require recipient ownership evidence, as the mirror does.
An idle rollout releases the short wake rule; an outstanding tool call still
holds delivery. Startup envelopes tell Codex to call Cassy MCP tools directly
and use only discovered callable names inside `functions.exec`.

When the MCP daemon opens a pre-merge candidate dispatch, it launches the
existing task verifier on the standard harness route. The registered child
uses the same sealed capability and verification gate as a manually launched
verifier. Its prompt includes the immutable candidate path, task criteria,
parent plan and task notes, including receipts and adversarial review notes.
The subprocess returns verdict arguments; only the daemon submits them with
the bound task/dispatch identity. No bearer is exposed to the harness.

Approval continues the normal merge admission and leaves a quiet one-line
receipt. A train queue reservation retains control of that continuation.
Rejection, a supervisor question, timeout or a failed review transport wakes
the owning supervisor with findings; none grants a merge override. Review
prompts, verdict output and harness diagnostics live under
`.cas/verification-runs/<dispatch>/<attempt>/`. Automatic reviews use the existing
account-aware launch resolver, including registered named profiles when the
default home is logged out. Failed harness notices include up to eight stderr
lines from the final 2 KiB and the full diagnostic log path. If a harness stops
without a verdict before expiry, one transaction consumes its sealed authority,
returns only that child's exact current claim to Pending, and records the
redacted reason in a structured verification retry event. Retry the same
`factory action=worktree_merge` once: one replacement claims the same dispatch
and candidate. Earlier attempts keep separate output/log paths. A stale child,
settled task, completed verdict or expired/reassigned claim cannot be reset.
A manually claimed dispatch remains with its verifier. Non-daemon callers retain the existing manual handoff.

A nontransactional task merge records a recovery intent before Git changes and
an immutable observation afterward. Once that observation is durable, advisory
CI finishes the intent without requesting automatic close when reconciling a
published merge. Green published merges retain it only while close or verification
dispatch still needs recovery. A repeated merge after completion returns
`Already contained`, even if a peer advanced the target.

While holding the target merge lock, the pending check (including first-use
schema installation), intent write, observation write and intent clear each
share a two-second bound across their SQLite busy waits and retries. Thus these
four operations contribute at most eight seconds of deliberate contention
waiting per request, rather than three independent roughly 32-second retry
windows. Git commands and close/verification work have their own execution
bounds; eight seconds is not a wall-clock timeout for the entire merge. A
persistence failure reports the existing exact-merge retry action, preserving
unfinished recovery state.

Worker-idle merge notices wait for completed CI on the delivery's exact tip
and a successful refresh of its integration target. Parked deliveries retry
each minute, including when the director snapshot is unchanged. Pending CI
stays silent; ten minutes with no CI answer produces one "CI unknown" decision
notice. Failed target fetches defer the notice. Each task, delivery tip and CI
conclusion produces one notice per running factory; unrelated integration
commits do not create another. A red conclusion asks for a supervisor decision
instead of instructing an unconditional merge.

Batch QA (`qa.mode=batch`) is the built-in default for fresh projects and machines.
Set `qa.mode=per_task` explicitly to require per-delivery gates. QA keys resolve
from project `.cas/config.toml`, then user `~/.cas/config.toml`, then built-in defaults.
Unmerged user-facing deliveries park with evidence deferred and no automatic
per-task QA pass. A registered supervisor records the shared published ledger
with `verification action=batch_receipt`; each listed delivery must be contained
in that task's configured target. See [batch QA](../../docs/qa/batch-qa.md).
Once per release, after the fix-diff re-review, build an exact epic-tip candidate,
walk its batch matrix and publish the ledger. Record `verification action=batch_receipt`,
then close those deliveries.

Message bodies default to 1,200 characters, or 2,500 for blocker and merge
requests; task note bodies default to 1,500. These limits are configurable via
`factory.message_max_chars`, `factory.message_max_chars_escalation` and
`factory.note_max_chars`. An over-limit supervisor message to an agent spills
to an artifact. Messages to `operator` or `commander:<label>` are refused when
over the limit; publish the longer content as an artifact and send its reference.

External event reminders require `cross_session=true` and a JSON `remind_filter`:

| Event | Filter example |
| --- | --- |
| `branch_contained_in` | `{"commit":"<sha-or-ref>","target_branch":"main"}` |
| `tag_exists` | `{"tag":"v1.0.0"}` |
| `ci_completed` | `{"sha":"<full-40-character-sha>","workflow":"CI"}` |

For branch containment, `branch_tip`, `branch` and `sha` are aliases of `commit`;
`target` is an alias of `target_branch`. Creation and execution both select the
first nonempty string without internal whitespace, in that order. A malformed
preferred field does not hide a usable alias. Remote target spellings such as
`origin/main` normalize to `main`. For CI reminders, `workflow` is optional;
omit it to wait for all runs for that full SHA. Local events such as
`task_completed` accept subset filters, for example `{"task_id":"cas-1234"}`.

`remind_ttl_secs` defaults to 3,600 seconds for time and local-event reminders,
and 604,800 seconds (7 days) for external events. Explicit `0` means no expiry.

Parked deliveries automatically create task-bound, durable supervisor-owned
`ci_completed` (full SHA and `CI` workflow) and `branch_contained_in` wakes.
Merge requests reuse those watches; pending-CI merge retries also arm the CI
SHA they actually await. No manual reminder is needed for these phases.
CI completion receipts retain run ID and attempt, so the existing GitHub poll
can re-arm a rerun on the same SHA, including one completed between polls.
The dry-run poll only observes re-arming candidates. A missing delivery wake
raises `DELIVERY_WAKE_MISSING` during the next progress-watchdog cycle and is
excluded from worker-stall/operator-page timing until its watch is repaired.
Automatic delivery watches retire when the task closes; manually requested
cross-session reminders retain their existing explicit opt-in behavior.

Supervisor stall notices use the full `epic_status` delivery containment
computation. A parked delivery already contained in its target, including a
rewritten or intentionally evolved delivery, gets an "awaiting worker close"
notice instead of another merge demand. That notice is deduplicated per delivery
and target across later epic commits and supervisor turns. Genuinely unmerged
deliveries retain the merge reminder. Containment proofs run off the daemon
loop and are cached by delivery metadata and local/origin tips; unknown proofs
are retried rather than cached as merged.

Worker quiet detection also counts authenticated MCP calls when they enter the
server, and scoped dirty-file edits or commits in the registered worker checkout.
MCP activity emits at most one event per server-bound worker every 30 seconds,
with the throttle checked in memory before store access. This interval is much
shorter than the default 300-second quiet threshold; concurrent calls share the
same reservation and failed writes can retry.
Confirmed authenticated Supervisor and Director roles are cached per immutable
server core, so their calls skip further activity-related store reads. Standard
bootstrap roles, missing sessions and inactive workers remain retryable; a
Standard row corrected to Worker starts recording activity on the same core.
Heartbeat and registration calls remain telemetry, so heartbeat alone cannot
hide a quiet worker. Call activity uses the server's immutable registered actor;
request fields naming another worker do not credit that worker. Open harness
tool calls and live worker-owned child processes continue to count as activity;
unrelated process trees and persistent MCP sidecars do not.

Claude MCP responses append factory mail only when the call's tool-use id
belongs to the registered parent's top-level transcript. Subagent and untagged
Claude calls preserve the parent mailbox. Transport handoff remains provisional:
the parent's next turn can surface the body without an explicit poll. Overflow
notes name the unread message id and summary; the next eligible turn or tool
boundary retries bodies that did not fit. `message_status` reports
`recipient_receipt` separately for transport handoff and rendered context.

Delivery status and watchdog notices share the recorded `delivery_attempts`
and `next_attempt_at`; a completed handoff has no pending transport retry.
Status uses the watchdog's capped escalation threshold and cites the persisted
`channel_stalled_notice_id` when further notices are paused. Elapsed time alone
does not prove that an alert was sent. Missing message-specific receipt remains
unconfirmed, even when other worker activity is visible; it does not establish
that no turn started or justify recovery on its own.

Abandoned queue messages report `undelivered` in the `message_status` header
and JSON `legacy_status`, even though their queue rows are processed. A sender
notice preserves the wake-gate refusal when one was recorded. Authenticated
messages whose sender has ended use the existing local supervisor fallback;
that supervisor receives each original source, summary and complete body.
Each sweep emits at most three full-body recovery notices per recipient and
one folded reference list for the rest. Each listed `notification_id` names a
recipient-owned card: an explicit `inbox_poll notification_id=<id>` hydrates its
retained abandoned original after the usual recipient/session checks. Cards
stay out of automatic drains and unread counts. Recovery notices do not fold
into the routine ended-worker digest. Large originals remain readable through
`inbox_poll`.
Recovery rows require daemon origin, the delivery-watchdog source and their
recovery dedupe marker; assignment checks in daemon delivery, inbox poll and
turn-start hooks use the same store predicate to treat these bodies as history.
A caller-supplied watchdog name cannot claim that exemption. Recovery rows use
the queue delivery and hook lane. The director's separate event-generated
prompts have no queue provenance; their ordinary stale-assignment recheck
continues to refuse closed work.

For delivery diagnosis, the `prompt_queue` and its receipt tables live in the
project's `.cas/cas.db`. Open it read-only to avoid creating a misleading empty
database at a guessed path. Writable prompt-queue opens remove a regular empty
`.cas/prompt_queue.db` artifact when it has no SQLite recovery sidecars; nonempty
files, symlinks and sidecar-backed artifacts remain untouched for investigation.
Read-only queue opens never perform this cleanup.

Lifecycle latency diagnosis must separate supervisor-bound quiet `lifecycle:` progress notices
from wake-eligible `lifecycle-wake:` action events. Quiet notices wait for the
recipient's next hook or inbox poll; that policy is not a directed-message
latency guarantee. For either class, measure enqueue-to-transport and
enqueue-to-recipient-surfacing separately. A `hook_surfaced` receipt proves
injection into recipient context, not that the model read or acted on the event.
Do not drain another recipient's queue to measure delivery.

The lifecycle `[delayed Nm; held: cause]` summary appears at recipient drain
after nine minutes. It reports queue age and the last recorded hold, such as
a busy pane, debounce or rate limit. `message_status` retains that cause in
`holding_detail` after transport and hook acknowledgment; its current pending
reason/detail and confirmation receipts keep their separate meanings. The
marker says `cause unrecorded` when no hold was recorded, including historical
rows. This is not a history of holds or their durations, and does not prove
compliance with the directed-message probe's 2 s p95 / 10 s normal-transport
maximum. Preserve a bounded read-only metadata capture before retention removes
the evidence, and state unknown causes explicitly.

The GH #1393 follow-up captured five real rows on October 29, 2026 with
`cas 3.88.0 (b0bff67)`: two wake-eligible lifecycle transports took 2.608 s and
43.344 s, two quiet lifecycle notices took 333.700 s and 70.409 s, and one
directed status took 3.025 s. All five had recipient hook-surfacing receipts.
This convenience sample does not establish a p95 or a general SLO verdict;
the 43.344 s wake sample exceeds the probe's normal-transport maximum for that
row. The final records do not establish its earlier holding cause. The original
29-minute incident was on another machine/session and was not reproduced or
explained by this capture. Portable metadata and the executed read-only capture
script are task artifacts `art-e2253955` and `art-12f49e76` on `cas-67bb`.

Cross-project task ownership inspection self-execs the internal
`--internal-task-ownership-probe` route before ordinary CLI startup. Raw database,
WAL and shared-memory reads, immutable SQLite and checkpoint-lock queries run in
those fresh processes, preserving the caller's POSIX locks. Two probe phases
retain the WAL/main fingerprint comparison and checkpoint-race checks; retries
share a ten-second deadline per store. Helper failures, malformed responses and
active checkpointers leave ownership unproven. This route is internal; retention
and simulator callers continue using `KnownProjects`.

`cas doctor` inspects legacy `prompt_queue` columns without initializing the
queue or recording migration detections. If required health-check columns are
missing, its schema finding names them and points to `cas update --schema-only`.
That explicit migration reuses the queue's canonical additive DDL on the
migration transaction's connection, preserving messages, receipts and outboxes.
Before adding lifecycle columns, it copies legacy processed-row identities and
timestamps into reserved compatibility metadata in the same transaction. It
does not change original messages, acknowledgements, receipts or outboxes.
Runtime queue initialization later hydrates delivery stage/time only for those
unchanged candidates, consuming stale candidates too; later `mark_processed`
calls do not become transport evidence. The repair itself does not run runtime
acknowledgement demotion or lifecycle hydration. A store that has never created
a prompt queue keeps it absent. Run `cas doctor` again
after repair to measure communication, relay and retry health.

A parked task can merge its pushed delivery while its worker checkout holds
uncommitted work for a later task. With `cleanup=false`, `worktree_merge` checks
that the local source and a fresh origin fetch both equal the parked anchor,
then merges that immutable commit in an isolated checkout. Its receipt names
the pushed ref and states that the worker checkout was left untouched.
Unpushed or mismatched tips retain the dirty-checkout refusal; cleanup requests
retain the existing protection against deleting uncommitted work.

When a parked delivery hits a content conflict, Cassy returns it Open to its
assignee through `request_changes`, invalidating the old delivery proof and
recording `merge_conflicted`, the conflicting paths and the attempted target tip.
The worker receives one notice and can start, resolve and re-deliver directly.
Target drift and pre-existing checkout residue keep their existing recovery paths.

Factory daemon startup validates both Unix socket pathnames against the target
ABI before logs, processes or agent registration: Linux has 108 address bytes,
macOS 104, including the terminating NUL. An oversized HOME/session path is
refused with its byte count and a shorter-path remedy. A daemon also refuses an
inherited CAS_ROOT that does not belong to its declared project; canonical and
worktree aliases of that project's store remain valid. For an isolated QA rig,
initialize its own project and clear inherited CAS_ROOT before starting it.

Task park no longer runs journey registry or documentation upkeep gates
(cas-4b33): deliveries add per-task fragments, the `journey-catalog` fast row
lints them, and release prep compiles them; see
[documentation upkeep](../../docs/qa/docs-upkeep.md).

A supervisor message to a blocked worker records ownership of that wait when
sent with `kind=answer`, `in_reply_to` the worker's blocker message, or as a
legacy direct message without a kind or reply reference. A supervisor decision
note also records ownership using its activity event ID. An unbound message
must identify a single blocked task assigned to that worker; a task-bound
answer cannot clear another task. Typed status pings and replies to ordinary
status leave blocker alerts armed.
Repeated idle and blocked alerts stay quiet while the assignee, supervisor,
structured hold reason and blocker question remain unchanged, including a
verification rejection followed by the same block. A new blocker question
starts a fresh five-minute deadline; a new hold re-arms alerts, and an explicit
Open transition clears the answer. Existing
queued alerts remain readable without waking the supervisor again. The receipt
and question fingerprint are maintained by authenticated coordination messages
and supervisor decision notes, not hand-written execution-state patches.

For Claude supervisors in Teams factories, an authenticated action event whose
complete framed payload fits the hook budget travels in one PTY turn, with its
queue id and body inline. No Teams pointer or relay copy is written. A busy
pane, in-flight tool call or dirty composer holds the event in the durable
queue for a later wake or the recipient's next hook/poll. Progress FYIs such as
`task_started` remain quiet and readable at that boundary. The same authenticated
wake classes still decide which events can start a turn. Worker pointer delivery
and oversized full-body Teams delivery retain their existing paths. A transport
write is provisional; only the existing per-recipient rendering/poll receipts
retire a body from the unread view. Already-held Teams copies retain their
legacy wake recovery; timed pointer-to-body fallback applies to workers.
Fired reminders use the same path and pane/tool/composer vetoes; a recent
completed checkpoint plus continuing heartbeats does not postpone an idle
supervisor's reminder. Self reminders that exhaust a wake budget stay readable
and retry after the existing park interval, without inter-agent abandonment or
unread escalation. Only a retired supervisor target can transfer its reminder to
a replacement supervisor. A missing or retired worker target leaves its reminder pending until
that exact target is available; a worker reminder reaches a supervisor only when
the worker selected that target. Delegated reminders retain the issuing worker
as sender. Supervisor self-reminders retain self-addressing on takeover; original
owner and target IDs stay in the durable reminder record.

A worker's undelivered typed status/ready messages coalesce into one pending
wake, carrying earlier bodies with their original notification ids and summaries.
The fold is bounded at 8,000 bytes. An earlier row that does not fit stays pending
independently and can be delivered after a newer row; delivery order is not a
chronological guarantee. Use each body's original label to identify it. A fold
keeps the strongest wake intent among its messages, including absorbed identical
bodies; a fold containing only acknowledgements or explicit quiet messages waits
for the next turn.

Recipient drains revalidate typed lifecycle relays against the task's current
terminal state before recording surfacing or spending the hook body budget.
Supervisor assignment messages retain their explicit `task_id`, or the worker's
unambiguous current assignment, in a durable task binding. When the sole current
task has started, an assignment clause naming another task binds that next task,
even before its assignee is updated. Binding and merge selection query only the
recipient's tasks in the relevant statuses. A previous task's close receipt or a
caller-supplied `<cas-assignment>` tag cannot change the server binding. A stale
assignment send returns an explicit refusal naming its task and status and a
`pass task_id=<id>` hint, including a withdrawal during the sender's first-delivery
wait.
An obsolete relay is retained with `superseded_stale`, its task/status reason
and a terminal-task reconciliation acknowledgement. Hooks, named wakes, inbox
polls and repeats of earlier polls share this atomic guard; notification ids
are never interpreted as task ids. Current terminal reports and payloads with
no positive terminal-task evidence remain eligible.
The same atomic boundary expires verification-dispatch handoffs after their
RFC3339 deadline or when their task is terminal. CI red-run and worker-attention
snapshots expire after one hour, or sooner with positive terminal-task evidence.
CI resolves a task from an explicit task id or an unambiguous local task branch /
parked branch; it performs no Git or network lookup. Fresh alerts on unknown or
shared branches remain eligible. Age/deadline expiry works without a task table;
malformed envelopes and human messages retain normal delivery semantics.
Expired rows keep their history, acknowledgement and `superseded_stale` reason.

Exhausting a supervisor message's wake budget stops active wakes while keeping
its body readable at the next hook or inbox poll. The delivery detail identifies
the notification and task when available, and reports the failed wake. Merge
requests, typed status messages and blockers stay actionable until a separate
premise check proves them obsolete. Missing task state permits delivery; it
does not prove expiry. Positively stale lifecycle relays retain their withdrawal
notice, and undelivered worker-death relays retain their dedicated failure report.


## Claude factory launch options

Claude agents receive their factory identity as `--name` when the installed
CLI advertises that exact option. By default, Claude workers use a private, mode-0600 MCP
configuration containing only `cas`, together with `--mcp-config` and
`--strict-mcp-config`. The existing project CAS definition is retained when
present; otherwise Cassy supplies `cas serve`. Supervisor MCP discovery keeps
its normal scopes. Native hooks, account selection and Teams settings still
apply. Project files are left intact, and supervisor-only environment denials
also apply to the generated CAS definition.

In the default `cas_only` mode, workers refuse to start if strict MCP flags are unsupported, the project root
is missing, configuration cannot be provisioned, or `supervisor_only_mcp`
denies `cas`. Upgrade Claude or correct the reported project configuration
before retrying. Tasks needing other native MCP servers should go through the
supervisor or the configured Cassy proxy, or use the project opt-out below.

Claude settings apply to initial, dynamic and recycled Claude agents:

```toml
[factory.claude]
worker_mcp = "cas_only" # Default; choose "inherit" for native MCP discovery.
remote_control = false # Opt in for the supervisor only; workers stay network-quiet.
# fallback_model = "sonnet" # Explicit overload fallback for both roles.
```

Use `cas config set factory.claude.worker_mcp inherit` to let this project's
Claude workers load their native project/user MCP scopes. With no configured
denials, `inherit` emits neither strict/config flags nor a private MCP JSON
file and does not require strict-MCP CLI support. Restore the default with
`cas config set factory.claude.worker_mcp cas_only`.
If `supervisor_only_mcp` or `supervisor_only_env` contains any entries,
`inherit` refuses before discovery: use `cas_only`, or clear the denial policy.
Credential grants alone do not prevent inheritance. Supervisors and Codex
keep their existing MCP behavior under either value; hooks, account selection,
Teams and worker credential protections still apply. Invalid values are refused
by both config commands and TOML loading.

`factory.claude.worker_sandbox` (default `shadow`) controls macOS Claude workers'
OS sandbox (cas-3751a):

- **`shadow`:** the worker settings carry a generated `sandbox` block, which
  `cas-mux` completes at launch with the checkout's exact git paths. While the
  sandbox enforces, the stage-A text guards record would-deny facts for Bash
  instead of refusing it (`cas gates report`, column `shadowed`). Only the
  write-containment guards are shadowed (H-22, H-28, H-29, and H-33 for the
  secret names the profile denies), because the profile is a write and network
  allowlist and its corpus proves write escapes. H-11, H-12, H-14 and H-16 keep
  denying at the hook in every mode: no profile rule covers a role-environment
  change, an operator-only `cas` action, the checkout's own `.cas/config.*`, or
  a pattern kill of another worker's process (cas-cd6b).
- **Grants (cas-f157):** besides the checkout, git paths, the capped runner's
  `CAS_ROOT` directories and the operator's effective write roots, the profile
  grants only the worker's current tasks' artifact directories
  (`<artifacts_root>/<project-key>/<task-id>`) and the checkout's own scratch
  (its private temporary directory and a relocated Cargo target). The settings
  are regenerated at every spawn and recycle. Starting a task the running
  profile does not grant queues one recycle of that worker, and a queue
  boundary restarts a sandboxed worker before its successor starts.
- **Live QA walks (GH #2387):** the profile denies binding or connecting to
  loopback ports. A worker whose current tasks include one labelled `qa`,
  `qa-pass` or `qa-walk` gets `network.allowLocalBinding`, so it can serve the
  build under test. Starting such a task relaunches the worker, and the next
  task's relaunch drops the grant. Account homes such as `CODEX_HOME` stay
  read-only: a second harness keeps its state in a directory under the task's
  artifact directory.
- **`off`:** workers launch without the sandbox, and those guards enforce.

Linux workers and supervisors are not sandboxed. The corpus test
`worker_sandbox::tests::bypass_corpus_is_blocked_through_the_generated_profile`
runs only when a named capped run passes `CAS_SRT_BIN=<sandbox-runtime srt>`;
otherwise it skips with a reason.

If the macOS worker sandbox refuses a required fixture, use the [bounded
supervisor proof and receipt route](#worker-checks-targeted-tests-and-merge-queue-integration)
at the clean delivery tip. If pre-push fast rows hit the sandbox, resolve the
push base from the authoritative task-bound branch and live remote ref. The
registered supervisor runs `bash scripts/release-gate.sh --fast-rows --base <base>`
at that exact clean tip in the same Git common directory. The worker
then pushes its own ref explicitly with `git push origin <owned-branch>` (no
`-u`). Do not copy receipts, bypass checks or weaken the sandbox.

Use `cas config set factory.claude.remote_control true` to opt in, and
`cas config set factory.claude.fallback_model sonnet` to choose a fallback.
An empty fallback value clears it. Explicitly requested unsupported flags
produce a launch error; model availability and remote access are resolved by
Claude. Capability detection shares one successful `claude --help` capture
per factory process; restart the factory after changing the installed CLI.

Dynamic system-prompt exclusion remains deferred pending a controlled cache,
cost and context-correctness comparison. This change claims no startup-time,
token or cost improvement.

## Factory launch diagnostics

Starting a new factory writes `~/.cas/logs/factory/<session>/launch.log` after
the attach decision and launch preflight. Attaching to a running factory reuses
that session without creating a new log directory or running launch-only checks.

Refused launches with `--name` append to that session's `launch.log`. Unnamed
refusals append to one stable project file, `<CAS_ROOT>/<logging.log_dir>/factory-launch.log`
(by default `.cas/logs/factory-launch.log`), without reserving a session name.
Before a project store exists, unnamed refusals use `~/.cas/logs/factory-launch.log`
and leave the project's `.cas` absent so `cas init` can initialize it normally.
A refused launch prints its log path alongside its original reason. Repeated
refusals append dated records at the same path.

`launch.log` also identifies the project's runtime tracing file, using the
resolved CAS root and `logging.log_dir` from its configuration. These files use
the local date (`cas-YYYY-MM-DD.log`) and rotate daily. If file logging is
disabled, the launch record says so.

The session's `daemon.log` captures daemon stderr and can be empty or sparse
while runtime tracing is active. Preflight diagnostics live in `launch.log`;
an empty `daemon.log` does not indicate that preflight passed or tracing stopped.

## Epic lanes shared across hosts

With `CAS_PUSH_EPIC_BRANCH` disabled, epic creation keeps the Git lane local;
sharing the task through Cloud does not transfer its ref. Task deliverables
retain the originating host and branch so a peer's missing-lane spawn refusal
names that host and prints `git push origin <epic-branch>` to run there before
retrying. First focus or spawn on the source host still publishes the lane.
The peer never reconstructs the lane from trunk. On the originating host, a
missing lane gets known-tip recovery advice instead of an impossible push.
Commands occupy their own plain line; synced host labels have control characters
removed. Adopting an existing published lane does not invent an origin host. Missing legacy provenance
produces a neutral unavailable-lane message; failed origin verification and
previously published refs retain their separate refusal paths.

## Factory cloud client (disabled by default)

The factory daemon ships with a live-stream WebSocket client
(`cas-cli/src/ui/factory/daemon/cloud_client.rs`) that pushes factory state,
events, and pane output to a Phoenix-framework endpoint
(`/socket/websocket`). That endpoint is **not** implemented on the current
cloud backend (petra-stella-cloud is Next.js on Vercel, which can't host
long-lived Phoenix channels) and the feature it fronts — the Hetzner Slack
bridge / web terminal — is paused (see `project_claude_code_account_banned`).

Re-enable only when a Phoenix-capable backend is reachable. The REST-based
cloud syncer (`cas-cli/src/cloud/syncer/`) is independent of this flag and
always runs when logged in.

### Retained dependency failures

Use `cas cloud queue --verbose` (or `--json --verbose`) to inspect the item ID,
team, route, endpoint payload and `last_reason`. A
`dependency_endpoint_foreign`, `dependency_endpoint_moved`,
`dependency_endpoint_deleted` or `dependency_endpoint_unavailable` park retains
the local dependency; a low pending count does not mean that graph was delivered.
Compare endpoint `origin_project` and scope with the project's canonical ID and
registered aliases. Never relabel a genuinely foreign task to make sync pass.
Repair provenance only when ownership is established; restore a missing endpoint
only when it is valid to do so. Scoped pulls revalidate these parks against a
complete task and dependency inventory on the normal reconciliation interval.
To request another inventory immediately after a repair, use
`cas cloud queue --retry --ids <item-id>`, then `cas cloud pull` and
`cas cloud push`.
`--retry-reason <code>` can additionally restrict those selected items. Retrying
preserves the payload and last diagnostic and does not reset neighboring items.
Pending local task edits, deletes, moves, quarantines and remote tombstones
continue to prevent unsafe repair.

## Canonical install path

Cassy must be installed to **one** location: `~/.local/bin/cas`. Any other
location (`/usr/local/bin`, `/usr/bin`, `~/.cargo/bin`) creates silent
duplicates: PATH-order changes (interactive zsh vs. a systemd service, or a
subagent invoking `cas` via absolute path) can promote a stale copy and
silently reintroduce fixed bugs.

- If you previously installed via `cargo install cas` or a distro package,
  remove those copies so only `~/.local/bin/cas` remains.

## Adding Features

**Friction ledger event**: Emit from the code path that observed the fact, through `cas-cli/src/quality_ledger.rs`, after that path has succeeded. Emission fails open and never changes the action it measures. The natural key names the fact, so a retry collapses to one row. Payload fields are metrics, enums and slugs (scope A); free text goes in `local_note`, which has no wire field. An escape is a bug labelled `found-in:vX.Y.Z`, optionally `missed-by:<stage>`.

**New CLI command**: Add variant to `Commands` enum in `cas-cli/src/cli/mod.rs`, create handler file in `cli/`. Prefer a dedicated integration test file at `tests/<feature>_test.rs` (e.g. `team_sync_test.rs`, `memory_share_test.rs`, `team_memories_e2e_test.rs`) over piling into `cli_test.rs` — isolated files surface regressions per-feature and keep compile times down. Shared fixtures (UUIDs, Cli/CloudConfig builders) go in `cas-cli/tests/common/mod.rs`; include via `mod common;` at the top of each test file.

### cas-src close surfaces

Before claiming a change done, workers must add one pre-close task-note line for every applicable surface (and state `not applicable` for the rest): builtin skill/agent → Claude + Codex + Grok mirrors (`cas-8921`); MCP tool → CLI parity, docs, dispatch; hook/gate → `config_gen` + `.codex/hooks.json`; migration → bootstrap/reconciliation and typed doctor status checks (`cas-96f9`/m232); behavior contract → grep sibling old-contract tests (`cas-2327`/`cas-bc13`); state transition → reverse states; user-visible behavior → release-notes impact. This compact walk prevents a tested path from silently missing its sibling surfaces.

### Verification tiers and the spawn threshold

Close measures the delivered diff from the task's recorded start to its anchor and records the tier as a task note. `lifecycle/review_tier.rs` owns the path rules for verification and QA, and the highest tier any path reaches applies.

| Tier | Paths | Verification | QA |
| --- | --- | --- | --- |
| 0 | `docs/**` except `docs/design`, `docs/review` and the QA catalog, Markdown outside `src/` that does not instruct agents, the changelog, `hub-web/e2e/**`, `**/tests/**` | No independent verifier; CI and mechanical close gates still run | No journeys and no ledger row |
| 1 | Everything else, including skills, agents and an unmeasurable diff | One pre-merge verifier, including in `qa.mode=batch` | The impacted journeys |
| 2 | Hooks and guards, `.github/workflows/**`, `scripts/release*`, merge-queue and close-gate code | Its own pre-merge verifier plus an adversarial probe | An `Adversarial probe:` row in the task ledger, or a passing test the park receipt names that exercises a refusal or negative case, in batch mode too |

A missing assignment, expired heartbeat or retired worker never waives required
verification, including a no-code task carrying external proof. Close reports a
named assignee absent from the registry as no longer registered. A live supervisor
may explicitly request `supervisor_override=true` with a close reason when no
current proof cycle or unresolved legacy verdict prevents it; the waiver records
a durable `Skipped` row. Active and resolved dispatches retain their exact
verdict authority, including an error requiring recovery. For a non-epic task
not yet parked, an expired task-only dispatch requests a fresh pending review
on the next close, even if ordinary verification configuration changed. It
never grants approval. A no-code report can supply a corrected portable
`external_ref` inline on that close; its reference and fresh dispatch are saved
together. A no-code spike, or a no-code task with a demo statement, is a
covered report. `task/lifecycle/report_proof.rs` holds its typed proof
(`ReportProof`: the proof reference and the sorted id and SHA-256 of each
committed artifact) and the one gate, `require_report_verdict`, which close,
`task update status=closed`, pre-merge preparation and release close call
before any exemption. Coverage is sticky: the stored task, the edited task or a
latest dispatch carrying `reviewed_proof` (migration m302) each make it
covered. The gate returns Bound, carrying the dispatch and verdict it read, only for
the latest dispatch, resolved, with an Approved non-legacy verdict whose
recorded proof equals the current one; it holds on an active dispatch with an
equal proof, carrying that proof so a replacement for an expired dispatch
records it too, and asks for a new review otherwise. It follows the project's
verification setting whatever the worker harness, and a close replayed on a
Closed or Cancelled task returns before it. The gate only reads, so
release preview calls it on a read-only connection (`read_report_verdict`): a
dispatch whose recorded proof differs, or an active one that recorded none, is
returned with Mint and retired by close, pre-merge preparation and the release
parent (`ReportGate::retire_stale`,
`invalidate_verification_dispatch_for_proof_drift`). Every read error and every
inventory warning refuses with G-68. A covered close ignores
published-delivery recovery, the shipped-timeout waiver, `supervisor_override`,
rapid-response sampling, the mechanical tier, the release verdict and light
depth, and reuses the gate's dispatch and verdict instead of reading them
again. Before each Closed write, close, `task update status=closed` and release
apply reread the row and refuse unless the same dispatch, verdict and proof
still bind it and no other writer edited the reference
(`ReportGate::recheck`); merge admission applies the same check in
`Approval::validate_for_merge`. The automatic verifier is handed the recorded
reference and artifacts; a recorded artifact that is revoked, missing from the
committed list, listed or fetched with another digest or downloaded with a
checksum or size mismatch stops the launch with
`verifier_dispatch_proof_drift`, retires the dispatch and names the retry that
mints a new one, while a fetch error retries the same dispatch. A report
dispatch with no recorded proof stops with `verifier_dispatch_report_proof_missing`.
The verifier retires it without a verdict and tells the caller to reconnect or
restart the Cassy MCP session on the installed binary before retrying the close.
A revocation
Cloud reports during a fetch is recorded on the receiving machine, so the next
proof omits that artifact. Approval carry
never revives a retired report dispatch. Negative-result, evidence-only and
decision closes, the operator recovery decision, the web human close and
turning verification off stay outside the gate, epics are not covered, and
mechanical no-code chores are exempt. Active cycles remain immutable, and receipt-bound delivery or epic
timeout recovery still requires the existing supervisor path. Measured Tier 0,
light-depth and other existing policy exemptions remain explicit in close output;
identity availability is reported separately from the exemption actually applied.

Factory deliveries requiring a task verifier prepare a disposable candidate before publication. Candidate preparation binds to the fetched published `origin/<target>` tip, including when the local target carries an unpublished merge; a local-only repository uses its local target. Rolling back an unpublished local merge therefore cannot invalidate a review of an unchanged delivery when the published target advances. The merge queue still checks CI for interactions with other deliveries. The same required verifier runs outside the target lock; PASS publishes the reviewed delivery content and close consumes that approval, with no post-merge verifier or worker close retry. FAIL or an unresolved verdict holds only that delivery. Before mutation, Cassy revalidates the source, target base, task/epic/spec plan, evidence and policy; a changed candidate cannot reuse an old PASS. Unrelated sibling target advances retain approval only when the shared repository-proof overlap rule finds no reviewed-file change and the recomputed delivery content is unchanged. The changelog, changelog.d/ and hub-web/dist/ use the shared append-only/generated exemption. The immutable mapping binds the original candidate and actual landed commit; a failed push restores its actual first parent, retaining admitted siblings. A rejected reviewed push restores only its own local merge and preserves unrelated operator edits. Source cleanup and the immutable landing mapping follow confirmed publication. Candidate preparation time is recorded once per task. Completion receipts accept an unpublished source and bind the same candidate atomically with the delivery dispatch. Outside the eligible hotfix fast lane, Tier zero and batch tier one exemptions above are unchanged. Eligible lane deliveries take their own pre-merge verifier; their trusted post-merge receipt replaces batch QA/release waiting, never that approval. Ineligible deliveries retain the normal batch verdict gate.

A server-bound task verifier may finish a pre-merge review after its dispatch
work deadline, including a TimedOut dispatch, when the same source, candidate
tree, plan and proof remain current and no newer dispatch supersedes it. The
record transaction rechecks that exact boundary and consumes the original
one-time handoff. The original deadline remains in the audit; it drives missing
verdict alerts and recovery, not the validity of completed work. Raw bearer
capabilities and unbound handoffs retain their expiry rules. Official server
credentials keep the existing hard 30-minute lifetime, independently of the
10-minute dispatch work deadline; expired credentials always refuse. Changed
or superseded candidates cannot reuse late authority.

A merge queue need not publish the synthetic premerge candidate commit itself.
Close validates that candidate's immutable task/proof and exact target/source
parents, requires the bound delivery source in the authoritative target history,
and reverse-checks the complete binary source-versus-reviewed-base patch in an
isolated index at the first first-parent target commit containing that source.
Source ancestry is still checked against the current target. Later ordinary
edits, including edits to the same lines, do not revoke the landed approval;
a merge that dropped delivery content and another task's candidate still refuse.
Commit subjects and messages locate candidate metadata but grant no authority.

A confirmed publication shares a portable approval through the existing project
peer mailbox. The daemon checks the Cloud-stamped sender against the project
supervisor registry, matches the task/source/candidate/landing, and atomically
imports a peer-attested dispatch and verdict into the receiving store. Repository
paths are rebound locally; acknowledging or retiring a prompt never removes the
proof. Generic verification writes cannot claim peer authority, and replay cannot
replace an existing cycle or revive a reopened delivery. Publication sharing is best-effort: a failed peer never changes confirmed
publication, other peers are still attempted, and the task records the failure.
A later publication retry can recover its abandoned outbox send with the same
logical identity. Receipts must explicitly say approved. Permanent refusals
(malformed, unauthorized, stale, closed or an existing local proof cycle) are
acknowledged as rejected; only transient store, sync, registry or transport
availability failures remain unacknowledged for retry.


An existing dispatch or verdict keeps its authority, and the `force-verifier` label keeps a verifier on Tier 0.

Delivery approvals and lane CI remain required before merge; the merge queue proves the landing tree on `main`. Release preparation uses green main. Batch QA remains separate evidence; its ledger cannot approve code.

Verifier improvements stay in the verdict; verifiers never file or request tasks. A supervisor staffs a follow-up for a reproduced defect affecting someone today, carrying `repro` and `affected` plus severity, reach and journey. Code-read findings remain theoretical P4 backlog, except theoretical money/data loss on a declared main journey is P2. Visible main-journey failures rank ahead of those hypotheses. `cas qa polish --epic <id>` lists an epic's warning findings by file at release prep, for one polish task per release or none. After a release's scope freeze, findings go to the next board unless they lose data, hide state or hurt someone today.

`task action=create` records finding provenance and derives priority from severity × reach. A follow-up from a finding, meaning an explicit `finding_origin`, a caller that is a verifier or holds a QA task, or text naming a finding, carries the `from-finding` label and a note recording origin, `repro` and `affected`. Missing runtime evidence is retained as theoretical backlog instead of refusing intake. Main reach requires a project-declared main journey and durable nonempty reproduction evidence; caller labels alone cannot attest it. A P0/P1 bug that an operator or supervisor observed directly need not infer an origin from finding-like text, and `finding_origin=none` declares that such text is not a finding; reviewers cannot use it. `qa_record` also retains theoretical pre-existing findings as backlog follow-ups with their triage axes. `lifecycle/review_loop.rs` counts labeled follow-ups against the epic's last 10 completed verifications and QA rounds. With at least 5 reviews, at 0.5 or more the supervisor gets one notice for that epic. `epic_status` shows the ratio whenever the epic has a completed review.

After an exact task dispatch is approved, Cassy closes eligible merged deliveries
through the ordinary close gates. Remaining close recovery, including no-code
worker deliveries, belongs to that dispatch's supervisor; a durable recovery
notice names the task and exact dispatch once. The supervisor runs `task
action=close` after resolving any independent hold, without `supervisor_override`.
Workers never retry close after approval, including when an older runtime queues
such a retry. Replaying the same supervisor verdict repairs the recovery notice
without adding another verdict. Changed repository proof still invalidates the
approval and requires a fresh dispatch.

A parked delivery integrated through an outside PR may have no Cassy review
cycle. Containment and green CI never supply that review. A live registered
supervisor can use `verification action=add task_id=<id> dispatch_id=null
status=approved|rejected summary="<review evidence>"` directly. Null requests authenticated dispatch
inference; Cassy verifies the declared target still
contains the immutable delivery and binds the verdict to that integrated tree,
including any PR follow-up commits. An unmerged delivery still needs the normal
candidate, and an existing dispatch retains its authority. Ordinary task notes
cannot approve either path. After approval, retry ordinary close; other close
and QA gates remain in force. G-70 also names the explicit, audited historical
close override when that is the supervisor's chosen recovery.

### Evidence-only task close

Close reasons claiming third-party or future proof must cite a receipt beside
each claim, or say `deferred to <stage>`.
Relative paths resolve from the task's worker checkout, falling back to the
owning project; `~/` expands to the caller's home. Use a qualified path such as
`./receipt.log`, and backticks for paths containing spaces.

Successful QA reports, ledgers and release drafts intentionally retained outside
integration can close through the MCP task tool with `action=close`
and `evidence_only=true`.

After approving a worker's fresh delivery branch, a live registered supervisor
can run `task action=rebind_branch id=<task> branch=<factory-branch> reason="<approval>"`.
Use the caller harness's normal tool prefix. The task must be unparked and keep
its assignee and declared target; use `request_changes` first for a parked delivery.
After an approved `proof_scope_fix` retarget, retained branch/anchor history does
not prevent recovery while Blocked. The worker can prepare a clean
`factory/<worker>-<task>-r2` branch at the corrected target with its delivery;
the supervisor rebinds it, then the worker resumes, pushes the fresh branch and
parks normally. Blocked commit capture before a successful first park is also
recoverable. Pending review, merge authority and an unretired prior park still
refuse rebinding; neither history nor active proof may be overwritten.
The assigned worker must have the existing replacement branch checked out cleanly
in its registered repository. Canonical worker branches, the worker's per-task
branch, and that per-task branch with a recovery suffix are supported. Cassy
derives the base from the unchanged target and refuses foreign task history;
callers cannot supply a base that hides commits. The old branch/base/observed tip,
new binding, approving supervisor and reason are recorded together. A missing
old ref is recorded as unavailable. After a history rewrite, rebinding the same
branch name refreshes its obsolete base or unreachable anchor with the same audit.
After a target correction, an empty replacement at the new target is also
accepted when the same assignee's original branch still equals its recorded
start base and the task has no parked branch or current/historical delivery
anchors. Start preserves the old binding until this supervisor approval;
neither branch needs a placeholder commit.
Repeating an unchanged binding leaves its base and audit unchanged. Rebinding does
not change Git, assignment, leases or claims,
and it does not waive proof, merge, QA or verification. The worker closes normally;
the supervisor merges the recorded branch with an explicit task id.

For a gone worker's parked delivery, spawn a replacement with the task id (or
transfer the task to a fresh worker with `adopt_branch=true`). Spawn preassignment
force-releases the stale holder while retaining its start as evidence. Restore
the delivery on the replacement's own task branch in its clean registered
checkout, then start the task. For a transfer that remains parked, use
`request_changes` before starting. The supervisor can now approve that branch with
`rebind_branch`, even though the recorded start names the prior assignee. Rebind
validates the current assignee, lease, repository and task history and records the
prior owner, base, tip and anchor in its audit. The replacement can continue and
close to park; merge its new recorded branch with the task id to finish delivery.
An adoption still refuses a receiver carrying unrelated unmerged work; preserve
that work and use a fresh checkout rather than moving it into this task.

CAS measures the recorded delivery anchor (or the assigned worker branch before
parking) against the fresh integration target. Every unmerged commit must touch
only regular, non-executable evidence formats under `docs/` or `artifacts/`:
Markdown, text, HTML, PDF, SVG, images, JSON, CSV/TSV, logs or YAML. Source changes,
code renamed into docs, reverted code, symlinks and submodules are refused.
Measurement is bounded to 256 commits and fails closed when Git cannot prove it.
The artifact must exist beneath this project's configured task artifacts directory;
local paths and secret-shaped values are forbidden in the portable PR/branch reference.

The successful `evidence_only` terminal outcome counts completed report delivery,
requires no parent-epic code integration, and logs supervisor identity, rationale,
base SHA, delivery SHA and measured paths. Reopening clears the structured receipt.
Ordinary closes keep the merge gate; measured negative
experiments retain their separate `negative_result=true` outcome.

### Factory worker MCP and credential access

Declare resources that stay on the supervisor in `.cas/config.toml`:

```toml
[factory]
supervisor_only_mcp = ["vercel", "neon"]
supervisor_only_env = ["VERCEL_TOKEN", "NEON_API_KEY"]
```

Both lists default to empty and appear in `cas config list`. Server names are
exact.

Operator-authenticated CLIs and connector tools are refused to workers at the
pre-tool hook (GH #1219). `factory.worker_denied_clis` (defaults `vercel`, `neonctl`) names
executables a worker's shell may not run, matched on basename through wrappers
(`env`, `sudo`, `timeout`, `sh -c`, `eval`, `npx`, `pnpm dlx`, paths).
`factory.worker_denied_mcp_tools` (defaults `*vercel*`, `*neon*`) holds case-insensitive
tool-name patterns, also applied to each `server.tool` an `mcp_execute`
dispatches. The refusal sends the worker to the supervisor with
`blocker=true`; supervisors are unaffected. Both keys are operator-only, and
an empty list disables its check. These denials override project proxy credential grants and read-only
server declarations for every worker harness. The supervisor's configuration
and environment are preserved. Spawn diagnostics record denied names only.

An explicit Claude `config_dir` can opt in to selected account connectors while
keeping `--strict-mcp-config`. The account owner provisions a regular file at
`<config_dir>/cassy-worker-connectors.json` (after `~` expansion), for example:

```json
{
  "mcpServers": {
    "claude.ai Gmail": {
      "type": "claudeai-proxy",
      "url": "https://<exact-upstream-from-this-account>/mcp",
      "id": "<exact-connector-id-from-this-account>"
    }
  }
}
```

Copy the exact connector name, URL and ID from this account's authorized MCP
status metadata; the example values are placeholders. The manifest is an
operator grant of the listed connectors, so keep it owner-only. It accepts
those three descriptor fields plus optional native `toolPermissions` (a map of
tool names to `allow`, `ask` or `blocked`), HTTPS URLs without embedded credentials or
query strings, and names beginning with `claude.ai` followed by a space.
Other transports, fields, symlinks and
files over 64 KiB are invalid. When a manifest is missing or invalid, the
`spawn_workers` response names its path and reports that the worker will use
strict CAS-only MCP. Configured supervisor-only connectors
and deployment connectors Vercel/Neon are omitted. Claude's managed restrictions
and connector-disable settings still apply; the manifest cannot override them.
When the account has organization tool controls, provision their exact native
`toolPermissions` map too and refresh it when those controls change. Cassy
preserves supplied ceilings; a status export without that metadata does not
prove the account's tool restrictions are preserved.

Only an explicit account parameter reads this file. Host/requester account
inheritance, default workers, supervisors and Codex do not import it. Cassy
copies no credentials and fetches no connector metadata; Claude authenticates
using the selected account. Operator verification must confirm tool discovery
on the actual Claude version and absence of denied/other-account tools before
relying on this path. A visible connector does not enforce read-only use.

Deployment and production operations needing denied resources run through the
supervisor. Workers never source an interactive shell to obtain operator
credentials. Existing explicit project grants and the operator-provisioned
read-only GitHub token remain available unless denied here; this policy adds
no credentials to any harness.

### Factory worker account selection

`cas accounts rename` and `cas accounts remove` refuse accounts held by readable
process environments or registered agents. On macOS, idle Apple system shells
(`/bin/zsh`, `/bin/bash`, `/bin/sh`) can hide their exported `CLAUDE_CONFIG_DIR`,
`CLAUDE_SECURESTORAGE_CONFIG_DIR` or `CODEX_HOME` from process inspection. This is a
known macOS guard limitation; close shells that export the account's selector before
renaming or removing it.
A later launch from a stale shell can recreate the old profile folder. Readable
Claude/Codex descendants of these shells and registered agents remain checked;
an unrelated opaque shell does not block every account mutation.

## Testing

### Task start cancellation

Fence-file removal belongs only to offline GC after explicit quiescence.
Prevent every operation from holding or reopening these files throughout
collection. Verify that no live process uses an older fence protocol, or reload
every `cas serve`, hub and pinned session on the persistent-fence build before
collecting. Prevent older executables from starting again during collection.
Age, an idle agent row or a file version marker is not proof. There is no
automatic online fence-file GC; retained files are intentional compatibility
state.

Windows claim fencing has not been exercised and remains an implementation
limitation. The generation recheck in `lock_task_claim_release_with` reads the
path through a second handle after taking the exclusive whole-file lock.
Windows mandatory locking can reject that read even without an old process or
external cleanup. Persistent files and restarting sessions do not resolve this
second-handle problem. A Windows fix must preserve path-identity validation as
well as read through the locked handle; reading that handle alone would miss a
replaced path. No Windows asset is built by the release workflow today.

On a fence acquisition error, acquisition reports PEERS NOT CHECKED and continues
with the local lease, synchronous release preserves the Cloud claim, and a
pending release stays queued for retry. Windows cross-process claim exclusion
is therefore **not verified**; do not rely on this advisory fallback for it.

If the peer budget expires just after start cancels a pending release, Cloud
acquisition can still be unavailable. Start reports PEERS NOT CHECKED and takes
the local lease; normal claim renewal reacquires the missing Cloud mirror. The
cancellation protects the new local holder from the old release and is retained
in this advisory fallback.

### Task lease release

`task action=release` lets a live registered supervisor release a worker's
lease and records the supervisor identity in lease history. Other callers
may release only their own lease; `force=true` does not grant that authority.
Releasing an InProgress task returns it to Open and clears its assignee.
AwaitingMerge retains its delivery state, including when no active lease remains.

### Branch-only target correction

`task action=update target_branch=<branch>` preserves the task's repository
binding or defaults a legacy targetless task to the current project repository.
The corrected branch is validated, so a deleted old epic branch can be repaired.
The same default applies to supervisor `proof_scope_fix=true` corrections.
An unchanged correction leaves the proof cycle intact and reports the last
recorded close rejection for that task, including pre-close hook failures.
Retry `task action=close` to refresh the current gate before correcting scope
again; historical diagnostics do not replace a fresh close attempt.

### Server-list MCP contract

`factory action=server_list` reports verified running servers by default.
Use `status=stopped`, `status=dead`, `status=unverified`, or `status=all` to
inspect history or entries whose process identity cannot be verified.
`task_id` filters by exact owning task; `owner` accepts an exact worker name
or registered agent ID. Filters combine. `limit` defaults to 20, must be
positive, and is capped at 50. Each server occupies one line of at most 512
bytes; long fields and port lists are abbreviated. A truncation notice gives
the number of matching entries. The legacy coordination route uses the same
filters and limits. Regression coverage lives in `server_registry_mcp_test`
and the service's `server_ops_tests`; no new CLI command is introduced.

### Task branch adoption

For an inherited factory delivery, the supervisor runs `task action=transfer
id=<task-id> to_agent=<worker> adopt_branch=true supervisor_override=true`
from its own context. Cassy adopts the task's recorded delivery on
`factory/<receiver>-<task-id>` in the receiver's registered worktree, then
updates its assignment while retaining that delivery tip as the anchor. Commit
there; the isolation guard still rejects the old owner on that branch.

If reboot cleanup cleared the assignee, adoption uses the task's recorded source
branch. A source present only in the local `origin` tracking refs is also usable;
the transfer does not require reassigning the departed worker first.

The receiver must have a clean isolated worktree in the task's repository,
with its own HEAD able to fast-forward to the delivery or already containing
it. A HEAD or existing receiver task branch ahead of the delivery is retained
only when the integration target also contains it; commits outside that target
are refused. Push deliveries use the origin target ref when present; local
merges use the local target. If the receiver is already on this task's exact
source branch, adoption copies the recorded tip without moving the source,
even when that source has advanced. An existing receiver task branch ahead of
the recorded tip still needs the same integration proof.
No worker checkout is needed first. Dirty worktrees, divergent receiver
branches, unrelated foreign branches and other repositories are refused before
assignment or lease changes. The original branch is preserved as handoff
history. Omitting `adopt_branch` keeps the existing assignment-only transfer
behavior.

### Ordered worker task queues

`factory action=spawn_workers task_id=<id> branch=origin/develop` checks the
requested branch against the task's effective persisted target before queueing.
For `task_ids`, it checks the first task, which controls the initial spawn base.
`develop`, `origin/develop`, `refs/heads/develop` and
`refs/remotes/origin/develop` name the same target. A disagreement returns
`spawn_target_mismatch` with the task, requested branch and effective target;
it changes neither the task nor the spawn queue. Persist the intended correction
with `task action=update id=<id> target_branch=develop`, then retry. A
`spawn_brief` supplies instructions but cannot retarget a task. Omitting
`branch` keeps target selection under the task's existing authority.

Queue one worker's work with `factory action=spawn_workers count=1 task_ids=["cas-a","cas-b"]`.
Use either `task_id` or `task_ids`; a batch-level task list belongs to one worker.
Ordered spawns default to `isolate=true`; explicit `isolate=false` is refused.
An existing worker also needs its own registered factory checkout for queue assignment.
The first task controls the spawn base. Provisioning durably binds the queue
by factory session and worker name. Registration selects its first eligible task;
a head blocked, closed or assigned elsewhere during boot cannot strand the tail.

For an existing worker, `task action=update assignee=<worker> task_ids=["cas-b","cas-c"]`
replaces pending work. If `id` is supplied, it must name the first entry. This
form accepts queue fields only; apply title/status/other task edits separately.
An idle worker starts the first eligible entry immediately. Future entries
stay unassigned until selected.

Inspect with `factory action=worker_queue id=<worker>`; `worker_status` also
shows the current task, ordered pending tasks and last queue decision. Replace
or reorder with `factory action=worker_queue id=<worker> task_ids=["cas-c","cas-b"]`.
Clear pending work with `task_ids=[]`. Add `expected_generation=<revision>` to
reject a stale queue replacement. Queue edits require the worker's live owning
supervisor in the same factory session; they preserve the current execution.

A successful close or park releases the preceding lease, then starts the next
eligible task through the normal start gates as that worker. It cuts the next
task's branch from its own declared target and preserves the previous delivery
ref. Repeated closes cannot consume another entry. An execution that becomes
blocked keeps its current slot until it resumes, closes or parks. Reassigned, missing,
terminal, blocked, foreign-leased and hard-start-gated entries are skipped with a
durable note. A checkout/start failure retains the selected entry and records a
deferred reason. The daemon reconciles durable cursors off its control loop,
retrying after lock contention, restart or an unavailable brief recipient.
Inspect and resolve the deferred cause; no repeated close is required.
Queue dispatch never changes process identity or environment variables.
The single-active-task start gate applies while a worker has a current,
reserved or pending queue entry; workers without a queue retain their existing
start API behaviour.

If delivery A is returned while queued successor B is running, checkpoint B's
unfinished changes, then run `task action=update id=B status=blocked`. This
releases B's lease and preserves its current queue slot. Switch to A's recorded
delivery branch (shown by `task action=show id=A full=true`), then run
`task action=start id=A`. Correct and re-deliver A on that branch. After A closes
or parks, switch back to B's recorded branch, run
`task action=update id=B status=open`, then `task action=start id=B`. Pending
work stays behind held B throughout recovery; B does not need an unfinished park.

### MCP mutation timeout receipts

The MCP response budget is 55 seconds; timeout diagnostics report the measured
elapsed time and budget separately. Message enqueues and task writes carry
request-scoped commit evidence. A timeout after an observed commit reports
`COMMITTED`; message receipts include `notification_id`. `UNKNOWN` means this
request's commit was not confirmed. Re-query state before retrying either case.
The error's structured data includes `mutation_outcome`, `notification_id`,
`elapsed_ms` and `budget_ms`. A read-only `search action=search` deadline
reports `mutation_outcome=NOT_APPLICABLE` without write-reconciliation advice.
Its `timings` field and tracing retain inclusive `search_index_open`,
`search_task_load`, `search_task_refresh` and `search_lookup` measurements;
`+` marks a stage still running. Even exact task-ID queries currently load all
canonical tasks and reconcile the task index before lookup, with a full task
rewrite on the first request in each server process. `include_source` applies
to code search, not this context search action.

Registration handlers run on the blocking pool because synchronous startup
and store work cannot be cancelled by aborting an async task. When `register`
or `session_start` outlives the response budget, the answer reports
`IN_PROGRESS` (or `COMMITTED` when its write was observed), with a
`continuation_id`. The handler continues and records a durable
`registration_outcome` notice in the caller's inbox, carrying the same ID,
requested session and final mutation outcome. Do not retry while it is running.

Factory merge and task-close handlers run synchronous Git/store work on the
blocking pool. Once publication or the checked Closed/AwaitingMerge disposition
commits, the response adds no post-commit grace: it names that outcome while
close follow-up, dispatch and notes finish in the background. A merge with
`task_id` shares one receipt across identical requests while the attempt is
active, including across local MCP backends. The early reply gives
`receipt_id` and `receipt_path` within the merge's five-second response
budget. Read that JSON file for the outcome. Confirmed publication records
the commit and push state before task close. The receipt later includes the
handler result, close outcome, and phase timings. If the backend disappears
before it saves an outcome, the next identical request marks the abandoned
receipt `interrupted` without starting another merge. If the outcome is
`UNKNOWN`, check the current target and task before retrying.

A committed park
is still awaiting merge. Gate/audit writes alone do not certify a close, and a
close still evaluating gates reports `IN_PROGRESS` at its deadline. Retained
closes return a normal, non-error MCP result with structured `mutation_outcome`,
`continuation_id`, `task_id`, `elapsed_ms`, `budget_ms` and `timings`. Only a
checked Closed/AwaitingMerge disposition reports `COMMITTED`; intermediate
writes remain `IN_PROGRESS`. Read `task action=show id=<task_id>` instead of
retrying the close. The final `CLOSE_OUTCOME` task note carries the same
continuation identity, including a late refusal or successful park.
Receipts and tracing include
inclusive merge-tree, push, close-gate, dispatch and note timings; `+` means a
phase is still running and zero means no measured work in that phase yet.

Background task closes hold backend retirement until their `CLOSE_OUTCOME`
note is saved, including final inclusive phase timings. A locked local journal
under `.cas/close-continuations/` owns each pending outcome. Cancellation records
an unknown outcome and wakes the supervisor; daemon startup and heartbeats
recover unlocked journals after process loss. Recovery retries note/notice
persistence with the same continuation identity, never the close mutation.

Worker close execution holds a process-shared lock before the handler starts,
through post-park publication and its outcome writer. Shutdown and recycle
acquire the exclusive side at admission and again at actual teardown; force
cannot discard a pending close. A refusal leaves the worker's bindings and
live mail intact. A post-park owner-publication error carries
`code=park_publication_failed`; its journal retains a retry of `publish_ready`
for daemon recovery, bound to that delivery cycle, branch and tip. Superseded
deliveries retire that retry without publishing a newer delivery or closing
again. The original failure and any recovery outcome each have a stable
continuation identity.

Optional resource notifications and factory recall have bounded response waits.
Late recall output is retained for the next successful response, including mail
already consumed by the background reader. Message delivery remains asynchronous;
use `coordination action=message_status` to inspect handoff and recipient evidence.

For a gated message, status distinguishes a **held inbox** (a successful Teams
write; surfaces at the next tool call or turn start without expiring while the
recipient remains in the session) from a **delivery retry** (no held handoff
recorded; transport failures spend the retry budget). A protected operator draft,
pending submit or settling urgent inject is a recoverable readiness hold: it
spends neither transport retries nor re-nudges and is re-offered when the pane
becomes input-ready, with a two-minute durable recheck as a restart fallback.
Default status and doctor warnings allow pending relays sixty seconds to arrive;
explicit detailed status also lists fresh holds and their blocking cause.
A fresh transport reservation clears any older inbox deferral before injecting,
so a worker that changes harness cannot have its PTY delivery replayed by a hook.
The actual primary channel decides whether a handoff can be held: a missing
Teams folder falls back to PTY and never receives a new inbox deferral stamp.
Status checks the deferral, current transport claim and absence of completed
transport in one database snapshot; a stale marker alone cannot imply a hold.
If the deferral stamp cannot be saved, the Teams copy remains available at the
turn boundary and Cassy queues one supervisor warning per affected message.

Abandonment digests keep the first batch within the hook's message budget by
showing whole IDs plus an omitted-ID count. The episode's `+N more` trailer
counts abandoned messages, including every message in a later folded batch.
Full delivery state remains on each original message for `message_status`.

Integration tests are in `cas-cli/tests/`. Key test files:

- `cli_test.rs` — CLI command integration tests
- `mcp_tools_test.rs` — MCP tool handler tests
- `mcp_protocol_test.rs` — MCP protocol compliance
- `factory_server_test.rs` — Factory WebSocket server tests
- `distributed_factory_test.rs` — Multi-agent factory tests
- `proptest_test.rs` — Property-based tests
- `e2e_test.rs` / `e2e/` — End-to-end tests
- `team_sync_test.rs` — `cas cloud sync` team-queue drain path
- `memory_share_test.rs` — `cas memory share|unshare` CLI behavior
- `team_memories_e2e_test.rs` — end-to-end team-memories flow (share → push → pull)
- `artifact_publish_test.rs` — `cas artifact publish` path guard, size ceiling, and the assertion that a signed upload URL never reaches disk or stdout

### Terminal output gate

Anything a command prints for a person (`cas doctor`, `cas update`, `cas factory status`, a
table, a progress line, an error) is designed under the `cas-cli-craft` builtin skill and gated by
`scripts/terminal-qa.mjs`: it runs the command in a pty at 80 and 120 columns on the dark, light
and both Solarized palettes plus piped, `NO_COLOR` and `LC_ALL=C` runs, and fails on wrapped rows,
split tokens, colour under 3:1 (marks) or 4.5:1 (text), truncation with no escape flag, glyphs on a
C locale, SGR under `NO_COLOR`, redraws in a pipe, and a `--json` stream that is not one document.
BSD/macOS and util-linux `script` are supported. Empty captures fail; unavailable runners
exit 2 without retaining a PASS receipt. Diagnostic stderr is captured and checked, while
JSON stdout stays separate. Expected nonzero command exits do not fail rendering QA.

```bash
node scripts/terminal-qa.mjs --label cas-doctor --escape-flag --verbose --json-flag --json -- cas doctor
node --test scripts/terminal-qa.test.mjs   # the gate's own suite (planted-defect fixtures)
```

Paste the `terminal-qa: PASS …` receipt line into the pre-close note; briefs and captures for the
shipped commands live in `docs/design/cli/`.

Dev dependencies include: `insta` (snapshot testing), `wiremock` (HTTP mocking), `rstest` (parametrized tests), `proptest` (property-based), `criterion` (benchmarks), `cas-tui-test` (TUI testing).

## Git hook authority and checkout moves

Review the old configuration and any existing hook files, and save a backup
before changing authority. Never unset `core.hooksPath` to make a warning go
away, or point the main checkout at a worker's `hooks-cas-guard` directory.
Dependency-generated hooks such as `.husky/_` belong to that project's setup;
doctor does not install dependencies or disable them.

**Workers need their own private guards.** Factory spawn and reuse call
`TeamsManager::install_worker_pre_commit_hook`, which installs the commit guard
and refreshes an older push guard in `<worker-git-dir>/hooks-cas-guard`, retaining
its existing project-hook chain and `--worktree` scope. Installing a new Cassy
binary alone does not refresh already running workers. The supervisor must
coordinate a safe spawn/reuse after the new runtime is active, then inspect the
effective worker pre-push hook for delegation and prove a rejected push against
a disposable remote. Existing 3.62 private guards may still enforce ownership
while lacking the fast-row delegate; inspect them rather than assuming absence.
Do not copy those guards into the main checkout. A hook-install warning during
spawn/reuse means enforcement is not proven.

## Cloud request correlation

DNS/connect/TLS/TTFB boundaries remain unknown: ureq exposes no boundary to
this wrapper. Body reading and decoding share one measurement; elapsed to
headers also includes unobserved transport work. The unchanged ureq 2.12.1
synchronous resolver has no DNS deadline (`src/stream.rs:364–365`).

One ID means one **explicit application dispatch**, never one wire attempt.
Pinned ureq 2.12.1 (`src/unit.rs:264–274,300–305`) may retry a recycled
connection's failed prelude, or a closed recycled connection for an eligible
idempotent empty-body request, reusing its Unit and headers. Convenience
`ureq::get/post` constructs a fresh Agent (`src/lib.rs:513–540`), but redirects
and SDK behavior are still opaque here. No retry, timeout, redirect, auth,
status, body or ownership policy changes. No automatic claim replay: losing a
response does not establish rollback; mutation outcome remains unknown until
authoritative owner-scoped reconciliation. These receipts do not attribute
previous incidents or establish deployed Cloud instrumentation.

## Epic design-review staffing pause

A report counts when its task type is `bug`, priority is P0 or P1, and its
labels include exactly `stakeholder-reported`. Use that label only for a defect
reported by a customer, operator, or other stakeholder; internal review findings
do not count unless a stakeholder also reported the defect. Report time is the
task's `created_at`, so adding the label later does not reset its age. Closed
reports count too. Reports belong to each ancestor epic through parent-child
links; unrelated epics and non-epic tasks remain available.

## Advisory merge-queue health

See the [branch-protection health policy](../../docs/branch-protection/README.md#2-merge-queue)
for setup, doctor and release-preflight diagnostics and manual repair.

## Build, assembly and CI policy

Tool and CLI status text follows [Status words and their evidence](../../docs/status-words.md).
Name cached or recorded state as such; a successful mutation does not establish
that its follow-up, release publication, or installation on another host completed.

This section moved here from the repository `CLAUDE.md`, where it loaded into every session.

### Commands

`cas hub restart` validates its plaintext bind address before restarting a
supervised service or stopping a detached hub. A refused `--bind` keeps the
existing hub's PID and listener available.

```bash
cargo build                          # Dev build
cargo build --release                # Release build (LTO, strip)
cargo build --profile release-fast   # Fast release (thin LTO, 16 codegen units)
cargo check -p cas --lib --tests     # Compile feedback, no test linking/runs
scripts/run-scoped-tests.sh -p cas --lib module_name
scripts/run-scoped-tests.sh -p cas --test integration_cli cli_test::
cargo nextest run -p cas             # Full suite: final-tree integration gate
cargo test -p cas --doc              # Doctests (nextest does not support them)
cargo bench --bench code_indexing    # Benchmarks
make test-release-panic              # Verify A2/A3/B3 panic isolation under release profiles
```

The integration suites link through ten explicit Cargo harnesses. Use the
source suite's module prefix to select its tests; the six standalone release
and fixture targets keep their names. See [integration harnesses](../tests/integration/README.md)
for the inventory and per-test process isolation rules.

Hub/doctor/status fixtures that inject a private `HOME` and `PATH` set
`CAS_TEST_HUB_PATH` to the desired candidate PATH. Hub discovery then uses
only those supplied absolute entries (plus Claude's native slots under that HOME), without a login
shell or fixed host directories. Lib tests set this candidate input rather
than mutating process-global PATH. This narrows discovery; minimum-version
verification still applies. A fake Claude used to test missing profiles must
answer `--version` with a compatible version before its normal auth payload.

Install the standard local runner once with `cargo install cargo-nextest` (or
`make -C cas-cli install-tools`). `scripts/run-scoped-tests.sh` defaults to
nextest and rejects a silent zero-test success.

### Worker checks, targeted tests and merge-queue integration

Receipts retain the tested commit, runner and identities. Park reads those
receipts as advice; missing coverage never refuses. Fix or delete flaky tests
instead of retrying them. No failing-first receipt or test-first execution note
is required; never stage a red baseline for proof.

### macOS worker sandbox

If the macOS worker sandbox refuses a required fixture, the registered supervisor proves it at the
clean delivery tip. If pre-push fast rows hit the sandbox, resolve the push base from the
authoritative task-bound branch and live remote ref. The supervisor runs
`bash scripts/release-gate.sh --fast-rows --base <base>` at that exact clean tip in the same Git
common directory. Confirm the real receipt matches the tip and base and any required web proof
exists. The worker then pushes its own ref explicitly with `git push origin <owned-branch>` (no
`-u`). Do not copy receipts, bypass checks or weaken the sandbox.

### Build guard thresholds

| Config key | Default | Meaning |
| --- | --- | --- |
| `factory.build_guard.max_load_ratio` | `1.0` | Positive finite load/CPU ceiling if both CPU PSI and native CPU sampling are unavailable |
| `factory.build_guard.max_cpu_pressure_percent` | `90.0` | Maximum Linux CPU PSI `some avg10` or macOS measured CPU utilisation, 0–100% |
| `factory.build_guard.max_memory_pressure_percent` | `10.0` | Maximum memory `some avg60` with an `avg10` fallback, 0–100% |
| `factory.build_guard.min_available_memory_gib` | `2` | Minimum available GiB; 0 disables this floor |

For example, `cas config set factory.build_guard.max_load_ratio 1.5` changes the
fallback threshold. PSI limits and `factory.max_concurrent_builders` still apply.
Invalid hand-edited thresholds use defaults. A backgrounded (detached)
worker command that meets a capacity refusal queues: it prints
`Waiting for build admission` with its measured reason once, holds no builder
slot while waiting, re-checks admission every 10 seconds and starts when admitted.
Its one completion wake names the log holding the result and receipt. It stops waiting if its
worker is gone; a producer killed while queued is reported once by the daemon's
detached-run scan. A foreground command is refused at once and names the exact
backgrounded command that queues.
Registered workers retain their InProgress task and lease during capacity
waiting. Each refusal updates one durable worker/task/lease-generation episode,
with its original start and current cause. worker_status
shows that episode once. Higher-priority queue waits never wake the supervisor.
Disk-watermark waits share one pressure notice per factory session after 20
minutes, listing waiting workers and reclaimable target caches. The background
reminder scan persists the pressure snapshot and updates it only when the
waiting set or reclaimable bytes change; incomplete inventories report an
unknown total. A resolved pressure episode can recur. Other resource refusals
retain their one-notice-per-worker escalation after 20 minutes. Notice wakes
follow normal supervisor readiness policy and retain the task's active state. A delivered explicit assistance
message consumes that episode's automatic notice even after a gap longer than
four minutes between retries. A stale retry stops reserving queue position;
the live task lease still preserves its original wait age and notice state.
Workers cannot change priority on any non-terminal task, including Open and
AwaitingMerge; reopening does not grant permission to promote it. Priority
updates refuse when caller authority cannot be read. Successful admission clears
the wait, and a changed task/lease invalidates it. Capacity waiting never changes task
status; genuine blocked/yielded tasks retain their existing semantics.
`force=true` only overrides the existing spawn-time soft check, never capped
worker slot locks.

On Linux, the capped runner launches each build in a dedicated
`systemd-run --user --scope` with `MemoryHigh`, keeping compiler reclaim separate
from the supervisor and daemon. `factory.worker_memory_high_gib` sets the limit
in GiB; default `0` divides half of total RAM by `max_concurrent_builders`, bounded
to 256 MiB..16 GiB per build (8 GiB on a 64 GiB host with four builders).
Unavailable user scopes and other platforms log a fallback and run unscoped.
Only scope startup failures fall back; a failed build is never rerun unscoped.
Scope launches disable systemd's argument expansion so embedded proof scripts
reach Bash and Python unchanged. A bounded version probe omits the unsupported
switch on systemd older than 254, whose scopes already pass arguments literally.
Daemon startup also tries to give its inherited interactive cgroup (including
the supervisor) at least 256 MiB of low-memory protection, preserving stronger operator
settings. Missing controllers or user-manager permissions leave startup working.

Task verifiers use the same budget. Run `cas factory verifier-test
--cas-root <root> --task-id <task-id> --dispatch-id <dispatch-id>
--head <bound head SHA> -- nextest run -p <crate> [--lib|--test <harness>]
-E 'test(name)'`. Omit `--dispatch-id` when no dispatch exists. The helper
creates a managed detached checkout, resolves Zig, seeds a private Cargo target
and runs through the existing counted builder slot, PSI and capacity checks.

For a supervisor walk or source review, create the same disposable checkout:

```bash
cas factory scratch-checkout --cas-root <root> --task-id <task-id> --head <full SHA>
```

Use the printed absolute path as the review directory. Add `--dispatch-id` when
reviewing a dispatch. With `factory.scratch_root` configured, the managed home
is `<scratch_root>/<project-key>/verify/<task-id>/<run>/repo`; otherwise it is
`<root>/review-scratch/<task-id>/<run>/repo`. Each run has a private ownership
record and exclusive lease; retries reuse the same task/dispatch/full-head
checkout, so admission refusals cannot multiply source trees. Changed source
or ownership refuses reuse; no existing ad-hoc directory is adopted.
Publish durable proof outside that disposable home, in the task artifact root.

`gc_report` includes managed review checkout status and flags unmanaged scratch
root siblings of at least 1 GiB (apparent file bytes) as review-only. The
unmanaged scan stops at that threshold and reports a lower bound, not a full
recursive total.
`gc_cleanup force=true dry_run=false` reclaims a managed review target as soon as
the dispatch resolves, times out or is invalidated, or a task is Closed/Cancelled,
provided no Pending/Claimed dispatch remains for that task.
Verdict recording and task close await only a guarded atomic rename into private
trash; measurement and deletion run in the background under the build-lane lock.
The collector also reclaims other eligible checkouts' `repo/target` under those
same guards. GC and disk-pressure admission recover interrupted trash, including
legacy trash missing its marker when the private parent owner validates. Deletion
removes the target first, then its marker, then the empty trash directory, so a
process exit leaves recoverable state. Cleanup reports deletion as deferred when
the project collector lock is busy or unavailable. Each pass visits at most 16 checkouts.
The small source checkout and Git registration retain the two-hour idle grace period.
`REVIEW_SCRATCH_STATUS_JSON` reports total and per-checkout `reclaimable_bytes`; a
young terminal checkout contributes its disposable target bytes, not its source bytes.
The default human report also shows that total. Both review and target-cache
reports count queued trash as `pending_reclaim_bytes`, never as already freed space.
Successful checkout reuse refreshes `last_used_at`; older records without that
field use creation time. It
checks leases and native process evidence (open files, cwd, mappings and argv),
rechecks terminal ownership, and retains any checkout with edited tracked files
or untracked files, even if local Git configuration hides untracked status.
Existing checkouts use non-force `git worktree remove`, which also refuses
concurrent source edits; ignored build output is disposable. Force is permitted
only to remove a registration whose checkout directory is already gone. It then
deletes the disposable home. Unknown/malformed ownership,
changed heads, another repository's registration, live or unverifiable users,
and pending/claimed dispatches are retained. Young source checkouts are retained. Force alone remains a preview for this tier.
These rules make interrupted verifier/supervisor output collectable without
relying on an agent remembering to remove a large checkout.

Shell redirection opens logs before the runner checks that commit. Use a
Git-ignored `target/worker-check.log` or the task's artifacts directory; create
the parent directory first. In-repo logs that Git does not ignore are refused
by the hook. The clean-head gate still rejects source changes.
Capped-run rewrites append to the log even when the command uses `>`, preserving
earlier attempts and refusals. Slot admission and release records include UTC,
slot index, process ID and lock root; use those records to audit concurrency.
`released` is logged immediately before unlock, so an `admitted` record for
that slot always follows the prior `released` record. Locking and close-on-exec
behavior are unchanged.
A reused log's creation time does not identify a later retry's admission time.

Workers may also run exactly
`cargo nextest run -p <crate> [--lib|--test <harness>] -E 'test(module::name)'`.
An omitted target selects `--lib`; `--test` must name one explicit harness from
`scripts/cas-test-targets.py`. Select exactly one package and a mandatory
positive named-test filter (`test(name)` or `test(=name)`, joined by `|`/`&`).
Empty/all(), regex/glob, negated and binary-wide selectors are refused, as are
unapproved environment prefixes, compound commands, repeated packages and broader flags.
Named tests may carry literal assignments for `HOME`, `CARGO_HOME`, `RUSTUP_HOME`,
`CI`, Git author/committer name/email and Git global/system configuration inputs.
`env -u NAME` (also `--unset`) removes those same allowed inputs. Quoted literal
paths are supported; shell expansions are not. The hook transports these as
child-only metadata through the capped runner and detached execution. Admission,
tool discovery and receipt ownership keep the inherited environment; only the
final test child receives the requested values. Identity, PATH, target-directory,
compiler and builder-limit overrides remain refused. This does not admit
environment prefixes on compile-only checks.

JavaScript integration fixtures can declare a child-only loopback database URL
through `cas factory worker-check --cas-root "$CAS_ROOT" --test-env
'LEGAL_TEST_DATABASE_URL=postgresql://postgres@127.0.0.1:5432/test' -- jest
path/to/integration.test.ts`. Supported names are `TEST_DATABASE_URL` and
`*_TEST_DATABASE_URL`; the value must use `postgres` or `postgresql`, name
`localhost` or a literal loopback IP, and contain no password, query or fragment.
The exact value reaches discovery and each capped test child, including detached
runs. It never changes Cassy's parent environment or admission identity. Ambient
environment inputs continue to be inherited.

For a credential-free CI reproduction, first create a private config directory.
The hook also accepts this complete fixed profile before a named nextest command
(use an existing, literal absolute path without shell expansion):

```bash
env -u NEON_API_KEY -u NEON_TOKEN -u VERCEL_TOKEN -u VERCEL_API_TOKEN XDG_CONFIG_HOME=/absolute/private-config cargo nextest run -p cas --lib -E 'test(module::name)' > target/worker-tests.log 2>&1 &
```

The hook carries this as runner metadata, including detached execution. The
runner removes those four credentials and sets XDG only on the final Cargo/test
child, after Cassy credential bootstrap and normal builder admission. Parent
identity, private targets, memory limits and clean-tip receipts remain in force.
Other environment wrappers, partial profiles, identity/build overrides and shell
substitutions remain refused; this profile is for targeted tests, not checks.

The same capped runner invokes the shared `run-verified-tests.sh` zero-test
guard, forces the private target, and records only successful nonzero counts
against an unchanged clean commit: `test: PASS <sha> <package> <filter> <count>`.
The bounded nextest discovery guard requires `python3` on PATH, including in
projects using the embedded runner without this repository's scripts. It forwards
TERM/INT/HUP to its owned Cargo process group and bounds cleanup after stdout EOF.
On Unix, named tests and their guard processes run with private links to resolved
Rust tools first on PATH. Rustup proxies are resolved to concrete toolchain
executables, and the selected Cargo invocation uses that private link; this
prevents rustup from restoring `$CARGO_HOME/bin` when it dispatches. A PATH
directory containing `cas`, `codex` or `claude` files is replaced in place by a
private mirror of its other entries, without those binaries or rustup proxies, so
neighbours such as Homebrew `git` keep their precedence over `/usr/bin`. Other
entries, including local build-tool and Homebrew directories, retain their order
so tools such as mold, node, protoc and newer Bash remain available. Compile-only checks
retain their ordinary PATH. The runner prints the PATH setup cost for measurement.

Harness fixtures must supply their own fake executables. The shared
`test_env_guard::fake_cas_on_path()` returns a private no-op Cassy
stand-in and a PATH value; pass `fixture.path()` through `Command.env` and retain
the fixture until all children exit. For a PTY fixture, re-execute the selected
test in that private child before calling `Pty::spawn`: its preflight reads
ambient PATH, so `PtyConfig.env` alone is insufficient. The helper does not
mutate process-global PATH. This is for the PTY preflight and harmless hook calls;
tests of Cassy behavior must use the built binary. The same guard source is
compiled by cas, cas-pty and cas-mux. To deliberately test an installed host
harness, set `CAS_WORKER_TEST_ALLOW_HOST_PATH` to a nonempty, single-line reason
for that invocation. The runner prints the reason and stores it in the test
receipt (`host_path_opt_out`); an empty reason refuses instead of silently
relaxing the rule. Do not use this opt-out to repair an incomplete fixture.

#### Operator live headful mode (macOS)

From an operator terminal in a clean isolated worktree, combine
`CAS_HEADFUL_E2E=1` with a reasoned `CAS_WORKER_TEST_ALLOW_HOST_PATH` opt-in.
Use a candidate `cas` binary containing this runner change and retain the real
`HOME`, XDG environment, `CLAUDE_CONFIG_DIR`, secure-storage selector and any
Claude/Anthropic credentials. Do not use `--isolated-test-env`. For example,
replace the two absolute paths with the candidate binary and main project's
`.cas` directory:

```bash
env CAS_HEADFUL_E2E=1 CAS_WORKER_TEST_ALLOW_HOST_PATH='operator live headful credential proof' /absolute/candidate/cas factory worker-check --cas-root /absolute/project/.cas -- nextest run -p cas --test e2e_test -E 'test(=e2e::factory_tui_headful::factory_tui_headful_reuse_window)' > target/headful-live.log 2>&1
```

This mode accepts only that exact test selection on macOS. It keeps clean-HEAD,
private-target, builder-slot, load/memory admission, nonzero-test and receipt
checks, inherits host PATH and credentials, and prints successful test output
immediately. It works with `--detach` too, retaining those environment opt-ins.
The factory's operator-only ancestry guard remains active: an agent terminal
cannot supply live proof, even with both environment opt-ins.

Read the complete log, not just nextest's passed count. Without explicit opt-in,
headful selection reports `NOT EXERCISED`. Missing or failing `claude --version`
fails as `headful dependency unavailable`; a selected account whose
`claude auth status --json` does not confirm `loggedIn=true` fails as
`headful authentication failed`. Auth output and credentials are never printed.
Worker-registration failures after that preflight are distinct and do not prove
credential loss. Actual success prints `headful live: PASS` only after three
worker replies and reuse of the same Terminal window. Preserve the log with
the tested SHA and macOS version for the task's platform proof.

In the Cassy source repository, every named run first executes the fixed cheap
guards: `test_support::lib_test_process_env_mutation_is_isolated`,
`config::mod_tests::serialized_factory_fields_have_registry_entries_cas_f7b9`,
and `scripts/check-test-shape.py --changed-since <task-target-base>`. Guard tests
run separately from the requested selection, so their passes cannot hide a
zero-match requested filter. The runner prints `guards: PASS` with the separate
guard count and elapsed seconds; the `test: PASS` count remains the requested
selection's count. Both invocations share the builder slot, private target and
memory scope. Other repositories retain their existing named-test behavior.

The same preflight compares removed string literals overlapping changed hunks
against tracked test references and prints `Worker changed-string warning:
<file>:<line> test <name>` with the matched literal or fragment. Multiline SQL
schemas stay whole; Rust SQL fixture setup is excluded while actual assertion
macros remain eligible. Unchanged tests can still assert a changed contract.
Run or update the named assertions before push. This is a warning heuristic,
not a complete dependency analysis. The diff
uses the active task's integration target, with configured epic/default-branch
fallbacks for standalone runs; pushing the worker branch never clears it.
Failed retries invalidate that scope's receipt; close imports all matching
exact-delivery receipts. Targeted receipts complement full-suite assembly proof.

Each check runs once (operator decisions D1–D3, cas-eac2). A factory worker's
pre-push hook runs the no-build fast rows (`scripts/fast-rows-pre-push.sh`) and
writes a PASS receipt for the pushed tip; a missing tool fails the push. The
range is the lane's own work: a first push compares with its task target, and a
re-push after merging newer target commits compares with the target merge-base
instead of the replaced tip, so a train's dist rebuild is never owed by a lane
(cas-10de). Failed
attempts print a retained log directory under the Git common directory's
`cas/fast-rows/<sha>.logs.*`, containing `gate.log`, detailed row logs and timings.
Each attempt has its own directory so a later push preserves the original failure.
Factory pushes run these fast rows in `Scoped Validation (fast)`; the merge
queue does not add another fast-row run. CI is authoritative for these checks;
local PASS receipts are reusable pre-push feedback, never a park requirement.
A factory push selects Rust tests the way a main push does: the suite build
runs `scripts/ci-test-impact.py lane --phase suite` against the push base and
the hosted shards run that selection (cas-ceca). The slim lane's own-test
impact jobs and their base-failure attribution no longer run, so a test that
already fails on the base also fails the factory push.
The merge queue calls `full-validation.yml` and its reusable `ci.yml` graph:
advisory preflight, one job for script/CI tiers, Commander web and the Slack bridge,
changed-web journeys in two shards and the Rust archive with up to six
disjoint shards (cas-6758). Every selected producer, the default-feature
queue check and repair-publication step must pass. The outer `Fast Validation`
context passes only when the graph succeeds. Complete native logs and repair
issues preserve the first failure without retries or test exclusions.

Each job publishes an exact-tree receipt through `.github/actions/full-gate-job`
and `scripts/full-gate-receipts.py`. Requeues may reuse only a completed producer
workflow's successful job with the same tree, job identity, effective selection,
workflow/actions and runner inputs. Missing, failed, expired or mismatched proof
executes normally. Archive consumers require the original producer artifact.
The full-set collector still requires every selected job and repair publication;
a per-job receipt alone never authorizes release publication.

Scoped PR jobs can opt in to `.github/actions/full-gate-job` reuse with
`pr-inputs`, a JSON array of literal paths covering every repository input.
Bind any other effective inputs through `binding`. Use it for hosted jobs on
same-repository PRs whose inputs can be compared and whose consumers only need
the check result. The receipt also binds the PR base, workflow and action bytes,
and runner image. CI verifies the prior run's successful job and receipt against
that job's checkout and the new tip.
The Commander web and Slack bridge jobs use this path. The current scoped
validation check still requires success from each selected job.

The full suite runs once on the landing tree in the merge queue. Ordinary
lane CI and pre-merge verification remain delivery gates.

Factory pushes start in `.github/workflows/lane.yml` (cas-32e9), also named
`CI`. Its one job calls `ci.yml`, so a factory push runs the same build-once
pipeline as a main push (cas-ceca): the suite archive on the soundwave heavy
slot, the hosted shards and journeys, then the `Fast Validation` fan-in. A
newer push to the branch cancels its older run (`lane-<ref>` concurrency).
`scripts/heavy-suite-archive.sh` keeps main first on the one heavy slot: a
factory run takes the slot only when no main, queue or factory run holds it;
a main push ignores factory holders and waits a longer pickup grace, and a
factory build on the slot yields (stops and reports `yielded`) when a main
heavy job queues, so its own run finishes hosted. `worktree_merge` admits a
factory code delivery only on green checks at its tip and names the failing
job when red. A green factory push publishes the same exact-tree marker as
the merge queue, so main CI reuses its receipts when the merged tree is
identical. The lane light slots (3 to 8) stay off; `lane.yml` has no pull
request trigger, and `scripts/ci_tiers/test-policy.py` pins the routing.

The normal epic close follows the green queue landing. In downstream repositories
without a merge queue, epic close requires successful required CI checks on the
refreshed exact default-branch SHA, or a supervisor `ASSEMBLY_PROOF` for that SHA.
CI authority comes from GitHub branch-protection required contexts and app IDs;
unavailable metadata, unprotected branches and empty requirements refuse CI proof.
Job names need no Cassy-specific vocabulary. Completed post-merge skips count only
when that exact merge has two parents, its full Git tree equals its second
parent's tree (including workflow/config), every source check succeeded, all
required checks are covered, and each skipped target check has a successful
source check with the same name/app identity. The target also needs a successful
check. Changed trees, missing tests, pending, failed, cancelled and budget-blocked
checks refuse. The receipt records merge SHA, source SHA, tree and required check
identities; no ancestor search or new test run is performed. Where the
epic close gate accepts a local `ASSEMBLY_PROOF`, it covers the Rust build and
suite only; it does not replace the queue's path to `main` or require a
journey receipt.

Workers may run the capped compile checks and named targeted tests described
above, but the full Rust build and suite run in the merge queue. Child closes
reference the epic integration proof. For a delivery targeting the default
branch directly, close can reuse the queue's full-suite proof without a
supervisor-run scoped `--proof`. Cassy discovers the run through the tree
artifact for its recorded published landing; a close reason can instead cite
`merge_group_run=<id>`. Both paths verify completed successful repository CI,
the live Fast Validation artifact, and the exact tested tree's first-parent
landing containing the delivery. An ordinary close needs no override. Missing,
expired or mismatched queue evidence retains the scoped-proof requirement;
declared-risk, content, CI and QA gates still apply. Non-Rust suites retain
their own task checks; a documentation-only change proves its documentation
acceptance check.

The opt-in assembly command runs the gate's `ci-script-tests` row:
`make -C cas-cli test-ci-tiers`, with factory identity and inherited make
dry-run/ignore-error modes removed. A failing script suite retains its output
and stops assembly before either Rust suite. The full release gate runs this
same mandatory row beside its build rows; a failure aborts the gate and
cancels the build and Rust suite rows still running. The short `--fast-rows`
lane checks run only `ci-script-tests-changed`: the tier entries whose script
or subject (`scripts/<stem>.*` for `scripts/test-<stem>.*`) the lane changed.
Entries that take over 20 seconds alone are reported as deferred to the full
row. A changed `hub-web/package.json` runs the one named worker-memory weight
assertion (0.001 s) rather than the full worker-memory suite.

The provisioned script cohort in `scripts/ci-script-tests-for-diff.py` runs
inside the existing scoped validation jobs in `ci.yml`.
The shared `run-script-suite-tests` action installs only selected suites'
dependencies; unrelated inputs run no suite, Node setup, pip or npm install.
These suites are deferred out of the bounded fast rows, then included in the
exhaustive `test-ci-tiers` assembly target. Visual QA uses the locked web
Playwright package; the PDF renderer checks receive pinned PyMuPDF. The terminal
PTY suite reuses the CLI already built by full-lane preflight, with no additional
Rust build. Script-only contexts log its missing source binary explicitly;
native Codex cases likewise report explicit skips when Codex is unavailable.

The queue's CI tooling tier uses the same Makefile catalog through
`ci-script-tests-for-diff.py --all --scope-base <comparison-base>`. Its five
visual-QA tool fixture suites run only when their registered inputs change;
other commands still run. Dependency provisioning shares that selection.
An unavailable base runs every fixture, and the local assembly Make target
remains exhaustive. The codemap receipt test uses a tiny isolated Git repository
and a process fixture for the CI policy checker, whose own tier entry retains
the real policy tests.

Fast rows include the no-build checks below. The factory pre-push hook, or lane
CI for a pull request, selects each row when its inputs change; the merge queue
runs its required fast-row job on the final tree:

- `journey-catalog`: `journeys-for-diff.py --check`, so every catalog step
  still matches a `test.step` title in its journey spec.
- `builtin-skill-limits`: skill description, size and line limits checked on
  the exact `include_str!` catalog bytes, mirroring the Rust tests.
- `migration-registry`: every migration file is declared, registered and
  listed in id order.

`builtin-doc-hygiene` checks private operator-data leakage. Vocabulary and
contract-phrase requirements do not gate delivery or releases.

`scripts/test-fast-release-rows.py` holds a fixture for each fast-row failure:

- `test-shape`: integration tests under `cas-cli/tests` and `crates/*/tests`
  may not use `env!("CARGO_BIN_EXE_<name>")`, which is a build-host path that
  archive shards lack.
- `version-literals`: fast mode also refuses the next patch, minor and major
  version in the lane's added lines, comments included. The release gate
  scans for the bumped version. Pre-existing next-version literals, including
  unchanged lines in touched files, are printed as a NOTE.
- `markdown-lint`: the changed-Markdown lint runs with the CI config and pin.
- `test-env` and `fixture-paths-src`: the environment failures.
- `builtin-projections-src`: the no-build half of `builtin-projections`. It
  checks that the root task-verifier projection matches its embedded body.
- `workflow-job-graph`: a delivery that changes `.github/workflows/*.yml`
  fails when a job is gone or a step now belongs to another job (a deleted job
  header absorbs its steps into the job above), unless the delivery's
  `changelog.d` fragment declares it with `<!-- ci-jobs-removed: <job> -->` or
  `<!-- ci-steps-moved: <job> -->` (the job the steps left; `<file>.yml:<job>`
  scopes either to one workflow). It also runs the pinned actionlint with
  `.github/actionlint.yaml`; `CAS_ACTIONLINT` names another binary.
- `gate-audit`: a push that changes `cas-cli/src`, `crates` or `scripts` runs
  `cas gates audit`, the scan `gates::registry_tests` runs, with no test build.
  It prints the same `file:line` gaps for an uncoded authority refusal or an
  unclassified bypass flag. The row uses `CAS_BIN`, else a `cas` on PATH that
  answers `gates audit --help`; with none it skips with a note and CI runs the
  registry test.

A failed row prints `FIX <row>: …` so lane CI or the merge queue identifies the
row to repair.

The `call-shapes` row is the only implementation of the MCP call-shape lint
(cas-043b). It runs `scripts/check-call-shapes.py` over shipped builtins and
runtime Rust templates, using the committed `scripts/mcp-call-surface.json`.
`mcp_action_surface_test::call_shape_surface_snapshot_matches_the_published_surface`
keeps that snapshot equal to the live surface. On drift the test prints the
`cp` command that refreshes the snapshot.

Release scripts used from macOS source `scripts/release-portable.sh` for
timestamp parsing and canonical paths. The timestamp helper retains GNU date
results on Linux and falls back to Python for timezone-qualified ISO values
on BSD hosts, including offsets and fractional seconds. The path helper
resolves symlinks and missing trailing components without GNU `realpath -m`
or `readlink -f`. Receipt paths and their worktree use the same canonical
form before containment checks. `scripts/test-release-portable.py` exercises
the report stage with GNU date and path commands unavailable. Provisioning
and persistent Actions cache maintenance remain Linux-only and explicitly
require GNU tools and Linux kernel interfaces.

When memory permits, the script tier overlaps the native nextest precompile
and archive producer compile. Both producer phases finish and the script tier
passes before native full-workspace tests run, followed by the archive consumer.
The two test consumers remain sequential: nextest groups apply within one
process, and host ports and hub processes may be shared between suites. Native
and clone builds use separate Cargo targets; each row has separate logs and
gate scratch directories. The plain clone and archive remap remain outside
disposable roots and every `.cas` ancestor. Archive extraction stays on disk
with `--extract-to`; only disposable test temp directories and fixture HOMEs
use the native temp filesystem. Missing-wrapper, empty Cargo home, reduced
PATH and the component-output snapshot exclusion remain archive requirements.

Assembly reads Linux `MemAvailable`, or macOS `hw.memsize` and `vm_stat`
free/inactive/speculative pages, before admitting producers and each consumer.
`CAS_RELEASE_GATE_ASSEMBLY_BUILD_JOBS` sets a per-producer job ceiling; the
default shares available cores equally, and memory may lower it further.
`CAS_RELEASE_GATE_ASSEMBLY_RESERVE_GIB` overrides the reserve; its default is
the larger of 25% of physical RAM and 8 GiB. Both knobs accept positive integers.
The producer budget uses 8 GiB for the large cas compile/link unit, rounded up
from soundwave's measured 7,293,348 KiB maximum RSS (serial proof `7e4c6f50`,
head `abd6817b5`), plus an assumed 256 MiB per dependency job and 2 GiB for
scripts. A shared host/user linker pool bounds both producers, budgeted at
2.1 GiB per link. Soundwave's 2026-10-05 incremental relink sampler
(`.cas/perf-98a0/link-rss.log`, 0.5s samples) measured 2,190,228 KiB maximum
`ld.mold` RSS (2.089 GiB), with `rustc` peaking at 4,775,752 KiB (4.555 GiB).
The cold-proof 8 GiB producer bound remains because incremental code generation
does not establish the cold peak. Link admission rechecks memory while holding
an atomic admission lock. The live slot count is
`clamp(floor((MemAvailable - reserve - 2 GiB) / 2.1 GiB), 1, maximum)`,
where `CAS_RELEASE_GATE_ASSEMBLY_LINK_JOBS` sets the maximum (default 8,
positive integer). A count of 1 still waits if one link cannot fit. All active
leases count, including higher slots after memory shrinks or a different cap
is chosen. Queued children reserve a full estimate before starting; the pool
is host/user-wide under `/var/tmp`, independent of producer `TMPDIR`.
Every memory-sampled attempt records capacity and occupancy; every admission
records its slot. `execution.link_jobs` is the configured maximum, while
`link_slots` in each admission is the fresh capacity. Each invocation records
`peak_waited_driver_rss_bytes` in `link-rss.jsonl`: `wait4` RSS for the exact
waited driver, excluding unwaited workers and unrelated children. The same
invocation also records `peak_mold_worker_rss_bytes` (largest observed single
`mold`/`ld.mold` worker) and `peak_process_tree_rss_bytes` (largest sampled sum
of the driver and its observed descendants). Sampling runs every 100 ms using
Linux `/proc/*/stat` or macOS `ps`; observed descendants stay attributed by PID
and start identity after reparenting. The worker peak includes its PID, start
identity and sample timestamp for comparison with a synchronized external
sampler. Tree sums may double-count shared pages, and short-lived workers that
fork and reparent between samples may be missed. These are sampled lower
bounds, not a complete whole-link high-water mark. `rss_sampling_status`,
errors, sample count and bounded post-driver drain report incomplete evidence;
no samples produce null values rather than a fabricated zero peak. A zero
worker peak with samples means no named mold worker was observed.
The added observations do not change native linker flags, process groups,
leases, admission estimates or the memory reserve guard. `estimate_exceeded`
still checks the waited driver; `sampled_tree_estimate_exceeded` is observational.
The external 2.1 GiB estimate above still sizes links pending same-link native
assembly calibration. The producer start budget reserves one link; additional
links require fresh pool admission.
Supervisor memory/PSI samples must validate the estimates on each host.
Insufficient concurrent capacity selects sequential legs with a fresh memory
admission before each phase. `CAS_RELEASE_GATE_ASSEMBLY_MEMORY_WAIT_SECS`
(default 600) bounds memory/slot waits and compile pauses;
`CAS_RELEASE_GATE_ASSEMBLY_MEMORY_POLL_SECS` (default 1 for guards, 2 for phase
admission) controls resampling. Both accept positive integers. Each refusal and
later admission is recorded, including on timeout. The compile guard pauses the
producer process group within 2 GiB of the reserve and resumes once 4 GiB is
available above it; a deadline or observed reserve breach aborts the producer
and prevents PASS. It records every sample and pause/resume in
`compile-memory.jsonl`; the assembly receipt includes both guard and link logs.
Native linker selection, Cargo target rustflags, explicit environment flags and
the worker job ceiling are preserved. Immutable helper paths keep clone-path
changes out of the shared Cargo dependency fingerprint. Configurations using
`cfg(...)` target rustflags must supply explicit native flags for this guard.
Missing memory probes fail admission. Consumers have a fresh
thread ceiling using an assumed 4 GiB base plus 256 MiB per test thread, and
never overlap a producer. These are admission estimates, not OS memory limits.

The gate prints a reuse hit for both suite rows or a `MISS assembly key=…`
reason. Environment misses from new receipts also name the first changed
variable; receipts store only per-variable hashes. `CAS_RELEASE_ARTIFACTS_ROOT`
and `CAS_RELEASE_RECEIPTS_RUN_DIR` are output locations and do not invalidate
proof. Compiler flags, HOME, PATH, local environment/config files and the
resolved Zig binary remain inputs.

The environment fingerprint includes every variable passed to the test rows by
default, including unknown `CAS_*` variables. Assembly first removes the exact
harness/session names in `scripts/assembly-proof.py`'s `IDENTITY` set from both
the test environment and the fingerprint: factory/agent/session identity,
`CAS_ROOT`, `CAS_CLONE_PATH`, `AI_AGENT`, `CLAUDECODE`,
`CLAUDE_CODE_CHILD_SESSION`, `CAS_FACTORY_MODE`, `CAS_FACTORY_SUPERVISOR_CLI`
and `CAS_FACTORY_WORKER_CLI`. It also removes the `HARNESS_NOISE` names
(terminal, login-session, ssh-agent, interactive-editor, agent-harness and
factory worker-spawn settings), every `CLAUDE_*` and `CODEX_*` variable, and
credentials (`*_TOKEN`, `*_API_KEY`, `*_SECRET`, `*_PASSWORD`), each with a
recorded reason (cas-398c). A factory shell, the factory daemon's background
proof and a scrubbed release shell can therefore share one proof, so `--cut`
reuses the daemon's proof of the same code input. Each receipt's
`environment_policy` lists the included names and every excluded name with its
reason; a miss names the differing included variable.

Row proofs (cas-398c) extend the same key to `release-binary-isa` and
`macos-check`, which depend only on the code input, toolchain and target.
After a green integration run, the factory daemon calls
`assembly-proof.py prove-rows` on the integration tip (deferred when the build
guard reports the host busy; a newer merge cancels it). Each receipt, under
`.cas/merge-sweeps/row-proofs/`, is keyed on the proof inputs plus the row,
its target and a digest of the row's tools (cargo and `rustc -Vv`, plus
cargo-zigbuild and objdump for the ISA audit; Zig is keyed by its bytes). A full gate
runs `assembly-proof.py check-row` before the row cache: a hit records the row
`REUSED` with its source SHA, and a miss prints the differing key and runs the
row as before. `--only` and a no-reuse full gate never consume a row proof.
A `release-binary-isa` hit, from either source, counts only while
`scripts/release-binary-artifact.py verify` finds this tree's audited archive
(cas-c096); without it the row rebuilds in its persistent release target
(`<main checkout>/.cas/release-binary/target`). Releases no longer ship this
archive: since cas-f95b the merge queue's build ships (see Steps to cut a
release).
There is no blanket `CAS_FACTORY_*` exclusion: build controls such as
`CAS_FACTORY_CARGO_BUILD_JOBS`, test safety controls such as
`CAS_TEST_PROTECTED_DBS`, and compiler flags such as `RUSTFLAGS` remain inputs.
The explicit `VOLATILE` set excludes shell bookkeeping, build/output locations
and `CAS_RELEASE_ENV_FILE` (the publisher's env-file locator); values loaded
from that file still count under their own names. Release gate/train
orchestration variables are also excluded. Zig is keyed by binary contents
instead of its worktree path; ignored local environment/config files are keyed
by contents too. New exclusions require confirming that they cannot change the
compiled candidate or test behavior.

Since 3.54.0 (cas-fd0a) the factory daemon runs no suite, gate or journey
evaluation after a merge: the rolling integration sweep, background epic gate
and the integration-recover command are retired. The merge queue run on the
epic PR is the integration proof.

All gate suite children use `scripts/release-test-env.sh`: it removes harness
identity, train/gate control namespaces and receipt destinations, provides a
clean temporary HOME and disables global Git configuration. Cargo and Rustup
locations remain explicit. The parent retains its orchestration environment;
validated host memory admission and compiler linker resource context survive
so nested suites and linkers remain admitted without inheriting release knobs.

Manual assembly commands need no exported scratch base or Zig (cas-9f61).
`scripts/release_env.py` resolves both for every release tool (assembly-proof,
lane compile, the release gate and the release train). Its scratch base is on
the checkout filesystem, outside `/tmp`, `/var/tmp`, `/private/tmp`,
`/private/var/tmp`, the configured `TMPDIR`, and every `.cas` ancestor. Candidates
in order: an exported `CAS_RELEASE_GATE_HOME_DIR`; `<staging.scratch_root>/cas-release-gate`;
`<mount>/cas/scratch/cas-release-gate`; `<mount>/cas-release-gate/base`
(for example `/home/cas-release-gate/base`); the platform default; and
`cas-release-gate` beside the checkout. The plain clone must be outside Cassy's
disposable roots so discovery and update tests exercise durable projects.
Assembly refuses an unsafe or missing base before tool probing or either suite
and names the provisioning command. Zig resolves from `ZIG`, then the
checkout's `.context/zig`, the main checkout's, then `PATH`. Both resolve
every time; nothing is persisted. `python3 scripts/release_env.py doctor`
checks Zig, scratch per filesystem, the toolchain, the env file, `gh auth` and
the merge-queue query in seconds, with one fix command per gap.

The script tier must pass, and both Rust contexts must report nonzero passed
tests, before an atomic PASS is written
under the shared `.cas/merge-sweeps/assembly-proofs/` directory. The receipt
records the tested Git tree, script-tier status/tree/log, each Rust context's
tree and pass count, per-leg and compile-phase intervals and CPU timings,
memory scheduling decisions and serial fallback reasons, toolchain,
environment and archive size. Full Cassy integration sweeps and the train's
assembly stage use this same command; retries cite the existing receipt.

Before the pipeline lands, `--cut --resume` compares the integration tip/base
with the input recorded by assemble. A changed integration input archives the
old stage receipts and reruns assemble, prep, ledger and every later stage.
Release prose, journey-evaluation reports, member-version bumps and the
generated ledger are replayed onto the new tested tip; source edits block
automatic replay. A rebase conflict
restores the checkout and prints a named blocker with a recovery command.
After a valid pipeline/publish receipt exists, resume finishes that landed
release without adopting a newer integration tip.

A release cut assembles from `main` (`--assemble --from-main`), so its code
input is one the merge queue already proved. Assemble runs
`python3 scripts/assembly-proof.py reuse-merge-queue <release-worktree>`: it
walks the release checkout's first parents while the code input is unchanged
(release prose, journey reports, member-version bumps and the ledger keep it)
and accepts the first commit whose exact tree has a successful `merge_group`
run of `.github/workflows/ci.yml` that published
`merge-queue-validated-tree-<tree>`. It writes a receipt under
`.cas/merge-sweeps/merge-queue-proofs/` and records
`integration_proof.source=merge-queue` in `assemble.integration.json`. No local
suite runs. A miss names its cause (a code change since the queue run, no
successful run, an expired artifact, GitHub unavailable, or
`CAS_RELEASE_TRAIN_MERGE_QUEUE_REUSE=0`) and assemble runs the two-context
proof fresh once, recording `integration_proof.source=assembly`.

The from-main full gate still reuses no row cache, sweep receipt or row proof
(cas-846f), and refuses `--reuse` and `--only`. It reuses only the recorded
integration proof, through `CAS_RELEASE_GATE_INTEGRATION_PROOF`. A
`merge-queue` proof stands for the rows the queue ran: `hub-web-tests`,
`hub-web-dist-drift`, `hub-web-visual-qa`, `fixture-paths`, `nextest` and
`archive-mode`; the gate runs `ci-script-tests` and `doctests` itself (cas-4d76). The gate's offline
`assembly-proof.py check-merge-queue` revalidates the receipt: same repository
and code input, under 24 hours old, the queue-proved commit's tree and code
input, and that commit an ancestor of HEAD. An `assembly` proof stands for its
three rows (`ci-script-tests`, `nextest`, `archive-mode`). The queue no longer
proves `macos-check`; the standalone gate runs its own macOS proof. Every other
row runs fresh, including the version-delta rows: `workspace-tests` (the compile check of
the bumped manifests and lock), `release-binary-isa`, `builtin-projections`,
`snapshot-portability`, `version-literals` and `changelog-and-versions`. A
receipt miss prints `MISS merge-queue key=…` and runs that row fresh.

The first full release gate of a sweep-backed assembly automatically reuses its
nextest and archive-mode rows from a matching receipt. `--only` remains a fresh diagnostic. Receipts
expire after 24 hours; dirty checkouts, changed code/manifests/scripts/workflows,
toolchain or test environment cause a miss. The changelog, release prose under
`docs/release-notes/` and `docs/release-reports/`, and Markdown under
`docs/qa/journey-evaluations/` are excluded from the code-input hash; embedded
Rust documentation fixtures remain inputs.
The prep stage's workspace-member `[package]` version values and corresponding
source-less member `[[package]]` lock versions are normalized. The generated
`cas-cli/src/builtins/reference-history.json` ledger is excluded; its source
references and generator remain inputs. Every other manifest or lock byte,
including dependency and non-member versions, still requires a new proof.
The helper uses Python 3.11's standard-library TOML parser.

Gate evidence: PR #655/run 33430464567; PR #657/run 33435093275.

The gate runs independent rows concurrently. The 3.51.1 gate ran its rows one
after another for 29 minutes; its longest row, `release-binary-isa`, took about
10 minutes. Each row in `scripts/release-gate.sh` declares the resources it
needs:

- `cpu`: it builds or checks Rust. At most one such row runs per eight cores,
  and never fewer than two.
- `mem=<GiB>`: its estimated peak. Admission uses the assembly proof's memory
  budget, which is MemAvailable minus the reserve and the taste lane. With no
  heavy row running, one row is always admitted.
- `excl=host-tests`: it runs test binaries or script fixtures, so only one such
  row runs at a time, because they share host ports, hub processes and tmpfs.
- `excl=hub-web`: it uses `hub-web/node_modules`.
- `writes-tree`: it rewrites an input that `cas` embeds at compile time:
  `hub-web/dist` or the reference-history ledger. Such a row runs alone, so
  every other row's reuse lookup and cache receipt see a stable tree.
- `abort`: its failure cancels every running row after it in canonical order.
  Every row before it still runs and reports.

The receipt and `timing.tsv` keep canonical row order. Scheduling events go to
`schedule.tsv` in the row log directory. `CAS_RELEASE_GATE_PARALLEL=1` restores
sequential execution. `scripts/test-release-gate.sh --replay-timing
<timing.tsv> [scale]` replays a real gate's row durations through the fixture
at the given speed-up, and reports the gate's wall time against its longest
row.

Every train stage has a time budget in `scripts/release-stage-budgets.json`.
Loosening a budget is a reviewed change. `release-metrics.py` compares each
completed stage in `stage-events.tsv` with its budget, and writes the results
to `release-latency.receipt` as `STAGE_SECS`, `STAGE_BUDGETS` and
`BUDGET_BREACHES`. The first measured stage, `commit-to-main`, covers the
tasks merged since the previous release tag. Each task is timed from its last
park (`Task awaiting merge` in `.cas/cas.db`) before its epic merge, to the
main commit that landed that merge. The receipt's `COMMIT_TO_MAIN` holds the
task count, the median and the worst task, and the worst task is the value
budgeted. When a stage is over budget:

- `cas release report` marks its Pipeline latency subsection (under Evidence and scope) FAILED and names the
  stage. The section also shows each stage's times from the previous five
  release receipts.
- post-publication files one P0 task in the budget file's epic, through
  `cas serve`. A marker in the run directory keeps a resumed stage from filing
  it twice.

### Release delivery completion

After user-facing changes reach `main`, a source merge is not the delivery
completion receipt. The existing release train's `--host-update` stage also
runs `scripts/release-completion.py`; `--cut` requires its PASS before finishing,
including when an external host-update stage is used or a previous stage-done
marker exists. No additional CI lane is involved.

`delivery-completion.json` binds the bumped runtime manifest/version, previous
release tag, complete commit interval through the landed SHA, refreshed
`origin/main`, exact successful publication workflow, and published asset
digests. The gate downloads the host's release archive, installs its binary into
an empty temporary home, checks its version and clean build commit, and compares
its bytes with the updated host binary. Existing host, hub and refresh convergence
proof is also required. A later merge on `main`, a stale same-version build,
missing publication, or a deferred update fails completion. The main ref is
checked again after installation. Failure replaces any earlier PASS receipt.

Set `CAS_RELEASE_TRAIN_ANNOUNCEMENT_EMBARGO` to the operator's explicit reason to
hold announcements. The cut records it in `announcement-embargo.txt`, keeps
announce/report/receipts pending, and continues runtime publication and install
proof. Standalone announce/report also honor it. Omission on resume preserves
the embargo; explicitly setting it to an empty string lifts it. Resume then
finishes the pending announcement evidence without republishing the runtime.
An embargo never waives the publication or install requirement.

### Supervisor proof targets

Run `python3 scripts/assembly-proof.py prove <epic-worktree>` for an opt-in
assembly diagnostic (for example, after a merge-queue failure).
Native and archive-clone producers each use their own `<worktree>/target`;
`CARGO_TARGET_DIR` inherited from a different lane is replaced. For a scoped
check, use `python3 scripts/proof_target.py run <worktree> -- cargo check --workspace --tests`.
The scoped test wrapper applies the same target isolation. Command-line
`--target-dir` overrides are refused, and every proof log records the source
worktree, HEAD and target path. A target whose recorded source root differs is
refused, including symlinked targets.

The immutable `.cas/build-cache/current` snapshot seeds compiled dependencies
with hardlinks where supported. Cargo freshness metadata is copied privately;
workspace fingerprints/artifacts, incremental state and Cargo locks are never
seeded. Workspace freshness is also discarded when adopting a legacy target or
changing HEAD, so old source mtimes cannot bless another tree's exports.

### Worker build caches

On soundwave, opaque `systemd --user` evidence makes adoption refuse. The
supervisor must remove the reported legacy cache by hand in a quiet window,
after confirming no Cargo process is running and no cache lease is held. It was
29 GB at discovery; use the inventory receipt for its current byte count.
Never silently adopt or delete an unknown cache to bypass the liveness check.

#### Scratch root for worker build output

Local sccache 0.10.0 does not produce cross-worktree Rust hits because absolute
checkout paths remain in its cache keys (measured 0/45 hits even with
`--remap-path-prefix`). Supervisor and CI builds keep sccache enabled for when
[upstream path normalization](https://github.com/mozilla/sccache/pull/2678)
lands; hardlink seeding is the current cross-worktree mechanism. Capped worker
builds reuse their private Cargo target without a compiler-cache daemon.

### CI-load policy

Standing operator policy: factory/* pushes and epic-targeted PRs run
import/dependency-selected tests in Scoped Validation. Protected-default PRs run
the required Fast Validation admission lane and an advisory macOS notice. The release
merge queue runs the complete workspace suite on its synthetic tree once. Only
at this queue stage, `scripts/ci-queue-flakes.py run` executes each native shard
once with retries disabled. Every nonzero exit fails the shard, including cleanup
errors after a passing test summary. The queue never excludes tests based on
issue labels. Native reports and original output remain in the shard artifacts.

The hosted Full-set gate's repair-publication step reads those artifacts and creates or
updates one `priority:p0`, `flaky` repair issue per failed native test identity in
the configured route (`Richards-LLC/cassy` here). The issue names the test, links
the run and failure output, and carries a fix-or-delete deadline on the next
working day (Monday through Friday, UTC date). Later observations preserve the
original deadline. Normal issue intake creates and staffs the repair task ahead
of feature work. If its owner deletes the test, the task must record the behaviour
it covered. CI never deletes source or changes the evaluated tree.

Only the hosted Full-set gate job has issues-write and contents-write; shard
and test jobs never receive writable credentials. Its atomic
`heads/cas-queue-flake-publication-lock` ref serializes issue updates across runs.
After a lost create response it reads the acknowledged issue instead of creating
a duplicate. A cancelled publisher can leave this lock; confirm the owning run
(named in its commit) has finished before deleting the ref and reconciling its
retained receipts. Successful exact-tree job reuse carries no new failure
observations. Legacy job receipts containing recovered failures are not reused.
Each native shard's first result still independently gates Fast Validation.
Local script tests exercise runner and HTTP fixtures without creating live issues.

When the queue's successful tree is pushed unchanged to main, the main-push Fast Validation lane
reuses that receipt and names the validating run. There is no `macOS Check`
job (cas-04c3 removed it from the queue; cas-4d76 deleted it). Release
Prebuild's `build-macos` is the pre-publish macOS proof;
its queue builds are non-required and publication still requires packaged-asset
audits (see the [release-flow map](../../docs/ci/release-fast-publication.md)).
Direct pushes, bypass merges, receipt lookup failures, and changed trees still
run every lane. The non-required full/heavy tier (Build Benchmark and both Panic
Isolation profiles) runs only on schedules or manual dispatches—never factory/*,
epic/*, tags, or pull requests. Test Compile Guard is the workspace compile check
for queue entries, whose suites run only the affected tests, and Fast Validation
requires it there. A main push compiles cas once: its suite archive holds every
workspace test target (cas-4d76). Keep this policy pinned by
`scripts/test-ci-test-tiers.sh`, rather than relying on convention.
[Change-scoped CI](../../docs/ci/test-impact.md) describes selection, additive
failure history, count/time receipts and full-suite recall measurements. Docs-only
diffs (paths under `docs/` or Markdown files outside embedded
`cas-cli/src/` content) on pull-request, push, and merge-group events route
only to the `Docs Lint` job; it runs Markdown lint, validates any changed
release-note drafts, and checks that generated AGENTS.md files are current.
The required Fast Validation context remains present and skips its full work
for that class; the advisory macOS job is skipped. Mixed and
code diffs keep the full required tier.

### Build profiles and the binary

The MCP server is always included because factory agents depend on `cas serve`; the optional `mcp-proxy` feature is enabled by default. Binary is `cas` (lib + bin in `cas-cli/`). Build script embeds git hash and build date.

## Skill & Rule Sync

Built-in skills ship to every project, so they carry no cas-src-only procedure. This repository's own factory guidance (release prebuild, worker build-cache refresh, the assembly gate command, cargo triage) lives in [docs/factory/cas-src-factory-notes.md](../../docs/factory/cas-src-factory-notes.md) and [docs/factory/cas-src-worker-notes.md](../../docs/factory/cas-src-worker-notes.md).

### Editing supervisor or worker guidance: the SessionStart budget is a hard constraint

The body is for rules that apply every session; everything else is one named
command away.

### Builtin skill references

`finish` is a shared builtin skill; Claude Code exposes it as `/finish`, and the
other harnesses receive the same `SKILL.md`. It needs no personal HOME seed.
Update also refreshes finish in named Claude/Codex accounts. The shared bases
(`~/.cas/claude-base`, `~/.cas/codex-base`), which every account's `skills`
links to, receive the full builtin set. The exact old cas-f4ea command seed is
removed in favor of the skill wherever it was installed: Claude
`commands/finish.md`, Codex `prompts/finish.md`, OpenCode
`~/.config/opencode/commands/finish.md` and the Grok personal skill
(`SKILL.md` plus `references/finish.md`). Removal is by exact bytes, so an
edited copy stays.
Finish is installed once per harness, at user level, so its picker lists `/finish`
once. Project sync for Claude, Codex and Grok installs no finish and removes an
earlier managed project copy when its bytes prove it is Cassy's (cas-fcdb).
OpenCode has no user-level skill tree, so its project copy stays.
A customized Claude `commands/finish.md` blocks builtin installation: Cassy leaves both
entrypoints untouched and skips installing its finish skill for that profile.
An existing customized finish `SKILL.md` is preserved, even when it retains
`managed_by: cas`. Delete the custom entrypoint and rerun `cas update` to accept
the builtin. Other builtin skills keep their existing ownership policy.

For Codex, a personal `~/.agents/skills/finish/SKILL.md` takes precedence over
Cassy's default, named-account and shared-base copies. Update skips
installing another finish and removes an earlier Cassy copy only when its hash
matches the recorded baseline or a shipped version. Customized copies and
symlinks are preserved; if both entrypoints exist, update warns with both paths
so the operator can choose which to keep. Named-account/shared-base finish
updates and preservations appear in human output and JSON `finish_accounts`;
account-discovery failures appear in `account_discovery_warnings` and do not
abort default-profile or shared-base refresh.

Every file in a managed builtin skill directory other than its `SKILL.md` (references, scripts, examples, templates) is owned by that skill and synced with a baseline ledger: a destination that differs from both the recorded baseline and every version Cassy has shipped is preserved as a local customization (and surfaced in a SessionStart banner). The set of "versions Cassy has shipped" is the embedded `cas-cli/src/builtins/reference-history.json`. The ledger keeps deleted files too: sync prunes an installed file Cassy no longer ships only when its content proves it is Cassy's (a shipped hash, the recorded baseline, or `managed_by: cas`). Retired managed agents are pruned the same way, and `cas doctor` reports installed-vs-catalog drift as `host install parity`.

Builtin Markdown that only applies in this repository (Cargo and nextest
shapes, `CONTRIBUTING`, `scripts/journey-eval.sh`, `scripts/assembly-proof.py`,
hub-web, the merge queue) sits between whole-line (optionally indented) `<!-- cas-src:begin -->` and
`<!-- cas-src:end -->` markers, optionally split by `<!-- cas-src:else -->`
with a project-neutral replacement. Sync renders the cas-src branch only into
this checkout's harness dirs; every other target, including the personal dirs
that outrank project skills, gets the neutral branch. Markers never reach an
installed file, and the history ledger records both renders.

Lanes never hand-merge the ledger (cas-fb11). `.gitattributes` marks it `merge=cas-generated`, so a merge keeps the target's copy without a conflict, and `scripts/regenerate-generated-artifacts.sh <pre-merge-head> <merged-head>` reruns the generator on the merged history and commits the result. Cassy's merge runs that script. After a manual `git merge`, run it yourself; run `python3 scripts/cas-merge-drivers.py install` once per clone first. The committed ledger then equals a fresh generator run, which the release gate's `builtin-projections` row checks. `scripts/test-regenerate-generated-artifacts.py` merges two lanes that both add builtin history.

## Releasing

### Version policy

- **Patch** (x.y.Z): Bug fixes, doc updates, performance improvements.
- **Minor** (x.Y.0): New features, new CLI commands, new MCP tools.
- **Major** (X.0.0): Breaking changes — cloud protocol changes, CLI flag removals, MCP tool schema changes.

### Breaking changes

These require a major version bump:

- Cloud sync protocol changes (push/pull shape, endpoint paths)
- CLI flag or subcommand removals/renames
- MCP tool parameter schema changes (field renames, type changes)
- Migration format changes that break older DBs without a migration path

### Steps to cut a release

One command cuts a release (cas-f95b). The version bump rides in the epic PR,
the merge queue proves the exact tree that ships and builds it once, and the
version change landing on `main` publishes it with no agent in between.
Platform support: macOS: compile-checked and launch-tested; suite runs on Linux.

1. On the epic branch, after closeout is complete (one full review, one batch fix,
   fix-diff re-review, one QA round), check the release entries: each
   delivery's `changelog.d/<task-id>.md` fragment plus anything still under
   `## [Unreleased]` in the changelog (Keep a Changelog format). Deliveries
   write fragments, not the changelog, because GitHub's merge queue ignores
   the local `cas-changelog` merge driver and conflicts two insertions at the
   top of the section (cas-f2be).
2. Run `scripts/release.sh --next-version`. It prints the next version (one
   minor step above `main`) and the release-notes draft path
   `docs/release-notes/<date>-v<x.y.z>-slack.md`. Write the Slack draft using
   `docs/release-notes/RUBRIC.md`. When cutting from `main`, pass `--notes <file>`.
   On a release branch, the printed path also works without `--notes`.
   The script replaces `{{VERSION}}` in the draft with the release version.
3. Run `scripts/release.sh` (in the background with a log: it watches the PR
   until it merges). A prepared branch keeps the `main` commit it was cut from
   and merges a newer `main` only on a conflict or with `--merge-main`. It bumps the
   release crates and `Cargo.lock`, runs `npm ci && npm run build` in `hub-web`
   so the committed embedded Commander bundle carries that version, folds the
   `changelog.d/` fragments and `[Unreleased]` into `## [x.y.z] - <date>` and
   deletes the folded fragments, names the draft, commits `release: vx.y.z`, pushes,
   opens the PR to `main`, waits for its Scoped Validation run to go green,
   and only then enables auto-merge. When another release lands first it
   merges it, takes the next version and re-enables auto-merge itself. Exit 5
   is a red PR CI, reported once with the failing tests (the PR never entered
   the queue); exit 4 is a code conflict with `main`; exit 3 is a merge-queue
   ejection. Repair, push, then rerun the command.
4. Hotfix: branch from `main`, commit the fix and its changelog fragment,
   then `scripts/release.sh --hotfix` (the next patch version). It takes the
   same PR, queue and workflow path.
   Release admission requires `maximumEntriesToMerge=1` and `ALLGREEN` on the
   target queue; five or more builds can still run concurrently. The singleton
   landing prevents another PR from changing the prebuilt release tree.

5. The merge-queue run also runs `release-prebuild.yml` for a PR that changes
   the version: Linux `release-fast` and macOS ARM64 (LTO off) start at
   enqueue, in parallel with the tests. Linux is always hosted; macOS uses the
   self-hosted Mac release runner when its probe starts within 90 seconds,
   otherwise hosted `macos-26`. They are not required checks, and the queue
   lands its tested merge commit as `main`.
6. `release.yml` runs when the version change reaches `main`. It adopts the
   queue run's archives by commit or tree id (`find-release-prebuild.sh`) and
   builds them only when none exist. The Linux build always runs on a hosted
   runner. Its prebuild ISA-audits the packaged Linux executable once and
   uploads that executable's SHA-256 beside the archive; `release.yml` checks
   the shipped executable against that digest and runs only the operator launch
   smoke. The packaged macOS archive gets the signature check and launch smoke.
   It then creates the annotated
   tag `vx.y.z` and the GitHub release (`release-publish.sh`), whose notes end
   with the release timer, and dispatches the install-path proof.
   After publication, a separate `deploy-hub` job uploads that tag's
   `hub-web/dist` to Vercel `cas-hub-static` in `richards-llc`, without a
   rebuild. It discovers the current deployment through the live domain,
   skips an unchanged dist tree, verifies anonymous bytes before promotion
   and on the domain afterward, and restores the previous deployment if
   promotion or verification fails. The `hub-deployment.json` release asset
   records the source tag/commit/tree, deployment IDs, verification times
   and outcome; failed checks also retain a workflow artifact. Authentication
   uses the repo secret `VERCEL_HUB_TOKEN`, passed through the CLI environment.
   This job cannot delay main or release publication. If it fails after
   publication, rerun the failed job; do not republish the existing release.
7. The supervisor host installs on publish: `scripts/install-on-publish.sh
   --install` sets up a systemd user timer on Linux or a LaunchAgent on
   macOS once per host. While the user session is active, every minute it
   compares the latest release with `cas --version`, runs
   `cas update --yes --version x.y.z` when it is newer, and completes the
   release timer in the notes after verifying the installed version: PR
   opened to the first host's actual installation, the one latency figure.
   Publication reconciliation runs after that version check. Pending older
   publications retain per-version receipts and retry after the latest install,
   with one bounded older publication retry per tick.
   Installed post-release notices stop after ten attempts (override with
   `RELEASE_NOTICE_MAX_ATTEMPTS`). The exhausted publication JSON, including
   its attempt count, stays in `install-on-publish.failed.d/v<version>.json`
   under the same state directory. One keyed failure record reaches the
   release's owning supervisor; failed reporting retries independently without
   repeating reconciliation or creating duplicate records.
   On macOS, inspect `launchctl print gui/$(id -u)/dev.cassy.install-on-publish`
   and `~/.local/state/cassy/install-on-publish.log` (under `XDG_STATE_HOME`
   when set); `--uninstall` unloads and removes the per-user scheduler.
8. Derive announcement digests from the published bytes with
   `./scripts/release-published-receipt.sh vx.y.z`; it fails closed while
   either asset is missing or a digest disagrees with GitHub.

To resume a release closeout that ran on an older binary, first verify that
`cas --version` reports the release version or a newer one. Run the existing
publication command once with that release's saved GitHub publication JSON:

```bash
cas release published \
  --receipt "${XDG_STATE_HOME:-$HOME/.local/state}/cassy/install-on-publish.pending.json" \
  --repo Richards-LLC/cassy
```

The example uses the latest saved publication. Confirm its `tag_name` identifies
the release being repaired. Older failed publications are retained under
`install-on-publish.published.pending.d/v<version>.json` in the same state
directory. A held operation retries its remaining gates while retaining
successful closes. Operation receipts include `reconciler_version` and
`reconciler_stale`. A binary older than the release tag records a stale refusal
without running close effects. A binary at or above the tag replays an unstamped
or older-binary operation once, preserving the release identity, saved delivery
cycles and notice key. A receipt stamped at or above the tag reuses its completed
result even after a later binary upgrade. Unversioned promotion operations retain
their existing replay behavior.

For an exhausted installed notice, inspect the failed JSON and the owning
supervisor's failure record. After repairing the cause, manually run
`cas release installed --receipt <failed JSON> --repo Richards-LLC/cassy`.
This uses the existing idempotent release operation; the timer keeps its failed
receipt for inspection and does not restart automatic attempts. The timer's
`--failed-attempts <count>` reporting option only records the exhaustion, using
the cut receipt's owner, and never reruns reconciliation.

Recovery and dry runs: `gh workflow run release.yml -f dry_run=false` on
`main` republishes after a failed run and refuses an existing release. On any
branch, `gh workflow run release-prebuild.yml --ref <branch>` followed by
`gh workflow run release.yml --ref <branch>` runs the whole path against a
throwaway `dryrun-` prerelease that it deletes at the end; `cas update` never
sees a prerelease.
Dry runs never run the hosted hub job or send any Vercel requests.

The retired release train has been removed. `release-gate.sh --fast-rows`
remains the factory pre-push gate; its no-build row catalog lives in
`scripts/release-integration-gates.py`.

### Task close delivery attribution

Green lane CI does not declare worker completion. Director merge readiness
requires `awaiting_merge` or an explicit `status: ready` return contract naming
the exact pushed tip, regardless of the task's methodology. Red checkpoints and
ordinary check/test receipts do not satisfy that boundary. A manually requested
merge of an `in_progress` task remains available and returns an unparked-task
warning; its existing CI, QA and authorization gates still apply.

Close posture checks (`additive-only`, `value-only`), no-code intent, and the
receipt diff stat share task delivery attribution in
`mcp/tools/core/task/lifecycle/close_ops/task_attribution.rs`. The remote-tracking
integration target is preferred when present. Unmerged commits are bounded by
the task work window; already integrated commits need task identity. An explicit
commit receipt caps the displayed history and includes unnamed predecessor
commits within the work window, stopping at another task's commit. Receipt
inputs remain hexadecimal commit IDs, including unambiguous abbreviations.

The close gate resolves the recorded factory branch locally or on origin before
counting commits. An unavailable branch produces a missing-evidence error and
is not parked for merge. A valid integrated `commit_receipt` proves delivery
even after a suffixed promotion branch was deleted and the canonical task
branch never existed. If that receipt is invalid, close reports its validation
reason before parking; `merged_into` does not override the declared work target.
An attributable first park binds the validated pushed branch HEAD, including target
freshness merges and canonical regeneration commits restricted to their known
generated outputs. A generator's provenance task ID is not delivery ownership.
Stacked deliveries retain their prior attributed boundary; the supervisor merge
still refuses a source that differs from its immutable parked tip.
After rebasing a parked delivery, push the rewritten tip and re-run close with
checks for that exact tip before requesting its merge. Close preserves the full
parked patch set, allows attributable corrections while the worker exclusively
owns the delivery, and audits the replacement anchor. An explicit receipt or
stored anchor absent from the pushed source refuses at close with recovery
guidance. Sending a merge request cannot advance the persisted park anchor.
An empty checkpoint atop real task commits retains its parked anchor while
content proof measures the attributed task commits beneath it. A delivery
containing only empty commits still refuses; existing attribution and content
loss checks remain in force.
A transferred delivery also resolves its recorded parked or handoff branch
when the receiving worker's lane belongs to another task, including a branch
available only on origin. Already integrated work needs no branch adoption or
alias ref under the receiving worker. A source branch recycled for another
task still needs evidence linking it to this delivery.
A no-code task whose stale code target and delivery
anchor were cleared closes on a portable `external_ref`; retained code anchors
and commit receipts still require delivery proof.
An undeclared helper that never delivered code may instead close with
`no_delivery=true reason="<completed helper outcome>"`. This declaration is
required on every worker attempt and audited with the registered caller, repository,
target SHA and measured refs. Cassy requires readable Git and task attribution,
no recorded delivery or binding QA round, and no task commits or unmerged work
on any local/origin candidate lane or closing HEAD. Empty diffs alone grant no
exception. The declaration skips QA and factory-branch delivery gates while
preserving verification and uncommitted-work checks; it sets no methodology,
external reference or delivery anchor. It cannot be combined with other close
receipts, dispositions or overrides. The unified MCP and per-action close
requests expose this flag; there is no separate CLI task-close command.
When verification is required, Cassy saves the explicit no-delivery reason and
assignee atomically with the exact dispatch. Approval resumes that close through
the ordinary absence and proof gates, lifting only that dispatch's verification
wait. Independent holds stay blocked, and no worker close retry is queued.
A reopen retires the saved intent; identical supervisor verdict replay after
closure acknowledges history without closing or notifying again.
A read-only no-code task also closes on portable PR or artifact evidence when
its allocated task branch contains only foreign commits. An earlier false park
on those commits is retired; allocating a branch does not establish ownership.
Named task commits and unclaimed unmerged changes still require delivery proof.
A live registered supervisor can close a verification-only task whose throwaway
CI commits must never merge with `evidence_only=true` and
`evidence_only_reference=never-merge:branch:<proof-ref>`, retaining the required
task-root artifact and rationale. Cassy measures the reference, retained anchors
and task lanes against the fresh target, with a combined 256-commit limit.
Only regular YAML files directly under `.github/workflows/` may be declared
non-delivery; product paths, executable files, symlinks, merges, unknown anchors
and code methodologies refuse this disposition. The proof reference must be
unmerged. Its immutable SHA and measured commits are audited, while evidence
records the target SHA with no delivery paths. The explicit never-merge
declaration does not predict or authorize a future Git merge. Ordinary evidence
references and negative-result closes retain their existing rules. Stale-anchor
recovery suggests a replacement receipt only when its tip belongs to the task.
QA classification of an integrated merge receipt uses that merge's own
first-parent diff. Later PR merges cannot add their UI paths to the receipt's
evidence requirements or hide UI that the receipt itself delivered.
A worker tip that merged the epic into its lane uses its later integration
merge's diff; only a merge on the target's first-parent chain is the receipt.

Typed merge requests refresh the published source before deciding it already
landed. If that bounded fetch fails, the typed request is still queued with a
short freshness-unavailable note. Its uncertainty survives daemon and inbox
revalidation, so cached source refs cannot suppress it as already landed.
Unsafe source refnames still refuse. Local-merge tasks and repositories without
origin retain their local source authority.

Renaming an epic's lane keeps the immutable epic ID in the factory branch name.
Task display, close, worktree merge, spawn and sync resolve inherited previous
names to that epic's current lane, without redirecting an unrelated explicit
repository or branch pin. First publication requires creation provenance for
that exact current name; close never recreates a lane deleted from origin.
To repair a proof-locked target, a live registered supervisor can use
`task action=update id=<task> target_branch=<current-epic-lane> proof_scope_fix=true reason="repair target after epic rename"`.
This audits and invalidates the old proof cycle and reopens the task; workers
cannot use this recovery, and ordinary close proofs still apply.

A live registered supervisor may repair an incorrect execution methodology with
`task action=update id=<task> proof_scope_fix=true execution_note="" reason="<why>"`
to clear it, or supply a valid replacement methodology. Switching to `no-code`
requires a portable `external_ref`, either stored or supplied in the same update.
This correction invalidates the old verification cycle and reopens the task with
its assignee, delivery anchors and immutable merge facts preserved. It supports
task-only investigation proofs as well as merged code deliveries. Ordinary close
proofs still apply: declaring `no-code` never hides delivered code. Correct only
one of methodology, work target, proof targets or risk in each update.

A registered supervisor's first `verification action=add` may omit
`dispatch_id` when exactly one unexpired active dispatch exists for the task.
Child verifiers retain their sealed handoff binding; explicit IDs remain
supported. Terminal or expired dispatches are never inferred or silently
replaced: supervisor recovery must name the exact expired dispatch. Verifier
spawn briefs carry the dispatch ID directly.

A merged parked delivery gets an exact target-bound verification dispatch before
its content check can refuse close. This lets the independent verifier record a
verdict while integration proof still blocks close; an approval never waives
missing delivery content. After a failed review, a supervisor can use
`task action=request_changes` from AwaitingMerge or Blocked with a recorded
parked delivery. It preserves the assignee and historical merge facts and
invalidates the declined proof before the next implementation cycle. The assignee
receives a waking notice with the decision and branch handling. The response
names the queued prompt, or explicitly reports why no worker was notified so
the supervisor can contact it. A worker start surfaces any unread correction
before acquiring the task; the worker reads it, then retries start.

When the correction requires importing an unlanded release or sibling batch,
the supervisor includes `merge_source=<full commit SHA>` in that same
`request_changes` reason (repeat the marker for multiple sources). Cassy records
the immutable source, supervisor identity and task target atomically with the
review decision. Its ancestors count as upstream imports during source and park
attribution; later descendants and unrelated work do not. Movable branch names
are refused. A worker copying the marker into notes grants no authority, and a
grant for a different task target does not apply.
Only the authenticated supervisor request handler parses these markers and
passes explicit SHA grants to storage. QA/verifier findings and queue-ejection
details remain review text: quoting a valid or malformed marker grants nothing
and cannot prevent the delivery from returning to its worker.

For a task that is still InProgress, a live registered supervisor can use
`task action=request_changes` with `merge_source=<full commit SHA>` to record
the same grant before the first park. This preserves the task's status, assignee,
branch anchor and proof. The grant applies to that exact merge parent in the
task's declared work target. Close checks every other side parent and measures
the approved merge's delivered diff against the ordinary pushed-tip proof gates.
The same grant adopts a commit that reached the lane by fast-forward, together
with its ancestors, even when its subject names another task: commit subjects
are never delivery identity over an explicit grant. Commits stacked after the
granted SHA are still judged by their own subjects. Use it when a follow-up task
takes over a commit made under the original task, instead of cancelling and
recreating the task or rewriting a pushed lane.

Re-parking a rejected QA delivery opens the next round automatically within the
configured round limit. Cassy reuses the prior reviewer only when its current
registration is live in this factory, independent of the implementer, and has
no assigned active work or lease. The reviewer gets a new QA task assignment
and still has to start/claim the round. Busy/unavailable reviewers leave the
normal supervisor spawn handoff in place; maximum-round escalation remains.

A passed or waived independent QA round remains bound to its reviewed tip after
a squash merge. Close proves that the integrated receipt carries the same trees
over the aggregate delivered paths, or the same stable aggregate patch ID.
Unrelated target files do not change coverage. An unresolved or changed delivery
still refuses, with review coverage and integration proof reported separately.

A live registered supervisor may use `supervisor_override=true` with a non-empty
reason to waive additive-only/value-only posture checks and the receipt epoch
check for a retroactive record task. Close records the decision. Repository
binding, ancestry, non-empty delivery, and target-content checks still apply.

A delivery's final file that is byte-identical on the authoritative target and
still differs from the task's delivery base is present, even when historical
intermediate builds disappeared during recovery. This exact-file proof applies
to any path; it grants no exemption for minified or generated files. Child close
and epic accounting use task-attributed history for merge deliveries rather
than crediting only the epic changes imported by a worker's sync merge. Epic
accounting compares the recorded child anchor, so a later task on the same lane
cannot supply its final snapshot. Exact-file recovery also requires a
task-attributed path effect to survive, including attributed side-parent work. Restoring any imported path baseline, even
one newer than the task's original base, rejects both explicit and unlabeled
inverse changes unless a supervisor records the audited supersession below.

For an older runtime that falsely reports dropped historical bundle lines,
first inspect the recorded anchor and authoritative target with `git ls-tree`
and `git diff <anchor>..<target> -- <paths>`. Preserve branches and evidence.
Upgrade to the runtime containing the exact-file proof, or use the authenticated
supervisor review below with the real integration/replacement commit and exact
blob comparison in the review. Do not manufacture a corrective commit or edit
task metadata directly. The cas-c2cb incident (cas-5f0b) used the tracked merge
64d1740bd7bb065049dea3b9c7eee2e712738e68 as its reviewed-drop receipt; anchor
6ff3c4d6e and target held app.js blob 5bde1a1d1bf2b077538c054ee758bc8ffcdd4006.

Epic status reports `anchor superseded by <sha> (<task>)` as information when
an ordinary later commit retires still-owned anchor lines and its subject names
another task, or it is that closed child's recorded delivery. Body references
and path touches alone grant no authority. A merge-resolution loss remains
`content dropped`; later task edits cannot revive ownership already lost there.
This epic accounting rule does not relax the individual task close proof.

A deliberately superseded delivery that still fails automatic content attribution
can close with `supervisor_override=true` and
`reason="reviewed-drop: <superseding SHA>[,<SHA>...] -- <why>"`. Each named commit
must differ from the delivery anchor, be reachable on the authoritative target,
and change a dropped path in its first-parent diff. Together they must cover
every dropped path's final target state: a path counts only when its state at
the named commit matches the target, including deletion and file mode. The
superseding commits may predate the anchor, as when migration renames or a
deliberate revert landed before the delivery was re-anchored (GH #1160).
Cassy records the full resolved commit IDs, anchor, measured target, paths and
review. A narrative without commit receipts cannot waive the content gate.

When the content proof cannot decide (`DELIVERY CONTENT UNVERIFIABLE`, for
example a fix committed inside a merge resolution), a live registered supervisor
who has inspected the delivery can close with `supervisor_override=true` and
`reason="reviewed-content: <delivery SHA>[,<SHA>...] -- <what was inspected>"`.
Each named commit must be the delivery anchor or a descendant of it, be
reachable on the target, and carry a non-empty first-parent diff. Cassy records
the resolved commits, anchor, target and review as a decision note.

The epic close gate bounds ref/cache metadata at 8 s, then uses an 8 s soft
proof budget. The first uncached child's delivery/history proof may finish
beyond that soft budget under a separate 20 s hard cap, guaranteeing progress
when a loaded host takes longer than a call's budget to prove one child.
Missing-anchor fetches and subsequent proofs retain the soft budget; summary
views and zero-budget cache-only calls never receive this allowance. Bounded
close/status collection takes at most 8 + max(soft budget, 20) s (28 s for
the production budgets), leaving room below the 55 s MCP deadline. A probe that
exhausts its hard deadline is terminated with its descendants, and its unfinished
child remains unchecked rather than becoming a measured verdict. When it stops
early (`EPIC CLOSE CHECK INCOMPLETE`), the verdicts it already proved for
closed children are saved under the repository's common Git directory
(`cas/epic-close-verdicts.json`), keyed by the exact refs and anchor each proof
read. Retrying the same close reuses them and continues from the first
unchecked child, so a large epic closes after a few retries. A moved target,
lane or anchor invalidates only the affected verdicts. A measured stranded
child still rejects immediately. When the check is incomplete, no measured child
blocks and the task store shows every child terminal, a live registered
supervisor may instead close with `supervisor_override=true` and a reason; the
waived output, including every unchecked child, is recorded as a decision note.

An empty `execution_note` update may clear a constraint after approval when its
exact repository proof is unchanged. Pending, skipped, unbound, and changed
proofs remain locked; changing other scope fields or replacing the constraint
still requires a fresh proof cycle.

### Scratch builds for exact-tip journeys

When a factory lane changes Commander product inputs, commit the source changes
and run `scripts/journey-eval.sh <task-artifact-dir>`. The runner builds the
production bundle into a unique `journey-builds/<source-sha>-*/dist` directory
under those artifacts. No generated `hub-web/dist` commit is needed or allowed
on a lane. Token generation still belongs with the source changes; if a build
changes tracked inputs, commit them and run again.

`journey-build.json` records the exact source SHA, scratch path and SHA-256 hash
of every output filename and byte. The server verifies this manifest before
listening; receipt writing verifies it again after the run. Bundles retain the
same source/hash pair. A changed source tip, dirty product/catalog/runner input,
or altered snapshot refuses proof. Prior attempts and their manifests stay
archived. An empty affected selection does not build or start browsers.

Standalone named journeys use the same scratch builder, defaulting to ignored
`target/journey-dist`. A producer may pass its existing manifest through
`JOURNEY_BUILD_MANIFEST`; an arbitrary dist-directory override is not accepted.
Background reuse keys include the source/build inputs and retain the original
build provenance rather than rebinding a snapshot to a different source tip.

The integration owner produces and commits canonical dist in `scripts/release.sh`
preparation, after merging sources and setting the release version. The queue's
existing Commander build requires committed-output equality for version changes,
dist changes, or unreadable base/version inputs. A proven unchanged-version,
unchanged-dist source-only lane builds and tests without requiring generated
commits. A version-only change selects the same Commander step even with no web
path diff, so omitting release bundle generation still rejects stale assets.
Journey manifests bind scratch proof to its source/hash; final release equality
binds that source output to the committed assets embedded by the prebuild and
adopted by commit/tree. This adds no CI stage or duplicate gate.

### Test shape and runner evidence

`python3 scripts/check-test-shape.py` checks tracked Rust tests and test-only
helpers for constant/literal equality and reads of Rust source as text.
Rust assertion diagnostic and formatting arguments are excluded from prose-pin
checks; literals in the assertion operands remain checked.
`--changed-since <ref>` checks the merge-base diff, including working changes;
files imported only by a released-trunk sync merge are excluded, while task
edits before and after that merge remain checked. As with task attribution,
every side parent must belong to `origin/<trunk>` (or local trunk when the
remote ref is absent); other merges stay in scope.
For an active factory branch, files restored byte-for-byte to its unique recorded
task start base are also excluded, provided that base precedes the comparison
base. Missing, ambiguous or invalid task bindings retain the ordinary checks;
any remaining file change still receives them, including working edits.
the release fast rows and Scoped Validation run this form. Intentional external
wire or structural contracts carry `// pin: <reason>` immediately above the
statement or test/helper declaration, or on the assertion line. A reason does
not convert a source-order assertion into behavior coverage.

Tests assert behavior or stable error/rule IDs, never human-message wording.
Exact `.command` or `.redirect_command` fields/accessors are also machine
projections: `assert_eq!(error.redirect_command(), "cas cloud project set")`
checks an executable redirect. Assert the typed command, not its surrounding
rendered error sentence; `to_string().contains(...)` remains a prose pin.
The source guard checks newly changed error assertions at park with
`--messages-only --changed-since <target>`; `pin:` comments do not waive it.
Rust assertion diagnostics and exact caller-supplied payload preservation remain
valid. Exact CLI flag values passed in literal `try_parse_from` / `parse_from`
argument arrays can be asserted on their immutable parsed fields, including
let-else command routing. Unrelated fields, generated values and substring or
inequality prose checks retain the ordinary rejection rules.

In JavaScript and TypeScript tests, `data-*` projections such as
`el.dataset.retrievalState` are machine state. Define caller payload text once
and reuse that value in the input and the assertion. For example, pass
`cachedPayload` as the detail field and assert
`expect(detail(0).textContent).toContain(cachedPayload)`. Repeated literals in
error or detail assertions remain subject to prose checks.

For recorded Python CLI calls, compare argument vectors rather than command
sentences. The lint recognizes literal string lists compared directly with
`shlex.split(calls.read_text())` using equality (either operand order), or list
membership/absence in `[shlex.split(line) for line in calls.read_text().splitlines()]`.
The actual operand may also be a local name whose nearest preceding assignment
in the same function uses either projection. Prefer reading once per phase:

```python
argv = [shlex.split(line) for line in calls.read_text().splitlines()]
self.assertIn(["config", "get", "qa.registry.enforce"], argv)
```

Each later assignment starts a new binding: it must itself use a recorded argv
projection. Intervening loop bindings or other writes, use before assignment
and bindings in another function receive no exemption.
Record shell-quoted arguments so spaces inside an
argument survive parsing. Quoted caller text remains data in these vectors.
Raw `read_text()` command substrings, rendered output and ordinary whitespace
splitting receive no exemption; `pin:` comments still cannot waive prose pins.

Workers run touched Vitest files and `npm run typecheck` in `hub-web`.
Release batch QA owns source-impact-selected journeys through
`scripts/journey-eval.sh <task-artifact-dir>`; matching passing receipts are
consumed before missing checks. The wrapper resolves the task target and
`--affected <base>` binds an explicit base. An empty impact selection emits an
explicit receipt without launching a browser. Follow `cas-writing-tests` for
general quality and `cas-playwright-tests` for browser authoring; the latter
owns the Faith contract, target policy, config and locators.

Factory PreToolUse denies worker/reviewer `--full`, unfiltered Playwright and
unfiltered journey npm scripts. Named spec or canonical-ID runs remain allowed
for iteration; a failing spec may be rerun at one worker, retaining the original
failure. Do not rerun browsers for doc/ledger-only commits with unchanged
evaluated inputs.
Do not require a journey receipt at task close, independent QA, or epic
assembly. The merge queue runs Commander journeys only when `hub-web/` product
inputs change. Receipts fold all native parts by actual catalog ID and record
full base/head, pass/fail/skip counts, Playwright version and the native exit
code. Native runners refuse
successful zero-test summaries and export the passing count to `VERIFIED_TEST_COUNT_FILE`
when requested. Rust re-exec helpers require the exact child name, one selected
test, and one passing result; intentional signal/atexit children instead prove
entry into the test body before their early exit.

The full release gate's `hub-web-tests` row runs `npm ci`, `npm run typecheck`,
and `npm test` beside the build and Rust suite rows. A failure aborts the gate,
cancels the rows after it, and prevents pipeline admission. Its cached PASS depends on `hub-web`, `scripts`, and `.github`,
including the repo-level `scripts/visual-qa.mjs` that web tests import and read.
CI's `web-check-needed` (both scoped lanes and the merge-queue Commander step:
build, visual QA, dist drift and journeys) is narrower: `scripts/classify-web-inputs.py`
lists hub-web, the journey catalog, design tokens, `scripts/visual-qa.mjs`, the
worker-memory wrapper with its imports, and the classifier itself. Any other
`scripts/` or `.github/` change skips them, including a `.github/workflows/ci.yml`
edit, whose Commander step wiring `scripts/test-hub-web-gate.py` pins instead.
Release-version changes and unreadable versions also select the existing web
checks, because the bundle embeds that version; a classifier failure runs them.
`scripts/test-hub-web-gate.py` fails when hub-web reads a repo-level file that
the list omits. Markdown fixtures beneath hub-web still require web tests. The
scoped lane and merge queue select web checks from their changed inputs.

Closing a task that changes a committed `*.snap` or
`opencode_projection.snapshot.json` requires one task decision note per
changed snapshot file:
`snapshot-approved: <relative file> — file-sha256:<64 lowercase hex digits> — <why>`.
The digest covers the file's complete blob at the delivered tip, so one note
approves every changed line in it (a shared partial that alters 20 rendered
lines needs one note, not 20). Any later edit to the file changes the digest
and requires a new approval. The refusal prints the exact token for every
unapproved file. A snapshot deleted at the tip has no blob and uses the
line-level form, which also remains accepted for any file:
`snapshot-approved: <relative file> — <actual +added or -removed line> — <why>`.
The equivalent line-digest form is
`snapshot-approved: <relative file> — sha256:<64 lowercase hex digits> — <why>`.
SHA256 covers the complete UTF-8 diff line, including its leading `+`/`-` and
whitespace, excluding the newline. The refusal prints this bounded form when
the changed line exceeds 256 characters, so long prompts fit the default
1500-character note limit. Copy the suggested token and explain the reviewed
change; existing short-line literal approvals remain valid.
The close gate checks the task-attributed Git diff, even after merge, and names
the exact `task action=notes` command when approval is missing. Approval for a
different file or a line absent from that diff does not satisfy the gate.

## Operator write roots (GH #1169, GH #1182)

For one existing env template or fixture granted to the task, H-33 permits the
assigned worker's file reads and edits while its task is
in progress and its lease is valid. Directory grants and project write roots
do not exempt these files. Grant only a sanitized template or a fixture holding
dummy values (a loopback database URL, no real password): `.env`, `.env.local`,
`.env.production`, every other env name, credential-pattern matches and symlink
operands remain protected even with a grant. Without readable task, lease and grant state,
the hook keeps refusing the template. Revoke the grant to end access early.

## Durable task artifacts

`factory.artifacts_root` is the shared parent (default `~/.cas/artifacts`).
New task evidence lives in `<base>/<project-key>/<task-id>/`; assignment briefs
print the exact path. The key combines the project folder label with a SHA256
of the canonical shared Cassy store path, so equal folder names and task IDs
in different stores stay separate, while symlink aliases and factory workers
using that shared store agree. Keep evidence paths in task notes or published
artifact records when a project moves.

## Behaviour owners

A section removed from this file is owned by the code and tests below.


### Factory delivery scope and reference admission

The shared CI classifier resolves every factory push against the unique
maximal merge base among fetched `origin/epic/*` refs, preserving the task fork
when sibling merges advance the epic. It falls back to the configured default
remote branch when no epic parent is available. Local refs,
unknown bases and incomparable epic parents cannot authorize a Rust skip.
A code push followed by a docs-only push still validates the delivery code, even
when concurrency cancels the earlier run. Direct branch pushes, PRs and merge
groups retain their event deltas. All scoped consumers use the resolved base;
the merge queue still proves the complete integration delta.

The Violet/fixture repository reference scan runs in the existing `ci-diff`
admission job on factory and epic pushes and PRs, including direct release
edits. It was removed from the late `test-ci-tiers` queue recipe. Its independent
boundary self-tests remain there; merge-group admission does not repeat the
content scan.

## Policy hygiene and stakeholder evidence

Use `rule action=drift` for a read-only comparison of the rule source and the
configured generated rule directory (normally `.claude/rules/cas/`). Its
`structured_content.snapshot` is an export: copy that JSON object into the
`peer_snapshot` string of the other machine's `rule action=drift` request. Both
snapshots must name the same canonical project. The report names missing or
changed generated files, peer status/content/scope/provenance differences, and
missing or different `[cloud]` sync settings. Capture time is shown; an imported
snapshot does not prove the peer's current state. No rule is retired, synced or
otherwise changed by this check. Absence of a peer snapshot is reported explicitly.

Drift and sync report pending tracked deletions with the repository path and
Git evidence. The store rule stays active while sync leaves its projection alone.
Use `rule action=reconcile id=<rule-id> decision=keep` to regenerate the file or
`decision=retire` to retire the store rule with history. A supervisor can relay
the operator's decision with `approval_notification_id` from a verified
Commander message sent to this project with the body `keep <rule-id> <revision>`
or `retire <rule-id> <revision>`. Use the full Git revision from the report or
`worktree` for an unstaged deletion. Untracked generated files still regenerate
on ordinary sync.

When an instruction is attributed to a stakeholder, supply `stakeholder`,
`stakeholder_quote` and `stakeholder_scope` on `rule action=create` or `update`.
The quote is stored exactly as provided, separately from the interpreted rule
content. Attributed hard rules also require a future RFC3339 `review_after`.
When a supervisor relays an attributed hard-rule approval, set
`approval_notification_id` to the original verified Commander message in this
project. The stakeholder name and exact quote must match the message's verified
sender and stored body. Cassy records the message's machine, ID and send time
with the attribution and in version history for review.
`rule action=show` displays the evidence and deadline. Existing rules remain
unattributed until someone supplies evidence; migration never guesses or backfills
someone's words. Optional provenance travels with normal rule/cloud serialization.
An update that omits attribution preserves the stored evidence, including older
client writes. `rule action=update stakeholder=""` explicitly clears live
attribution and its `stakeholder:` tags; omit quote/scope in that request.
The clear and its resulting history snapshot commit together.
This does not change delivery or staging policy.

Tag a temporary stakeholder constraint memory `stakeholder:<name>,constraint`
(or `stakeholder-constraint:<name>`) and supply an explicit RFC3339 `valid_until`.
When a decision is replaced, update the old memory's tags to include
`superseded,superseded-by:<replacement-id>` while retaining its other tags.
Supersession ends its validity and removes it from session context, including
pinned memories; explicit retrieval by ID still preserves the historical words.
A leading word such as `SUPERSEDED` in prose never retires a memory or a
handoff. A deadline alone remains sufficient for ordinary time-limited memories.

## Release preparation from main

Deliveries target main by default. Release-train creation, freezes, successors,
auto-cut and train merge queues are retired. After landing this change, a live
registered supervisor runs `cas release retire-trains`: it migrates open legacy
train children to main once with decision notes and removes parent edges, then
marks open train epics superseded. Existing release history remains readable.
Legacy `factory.release_train=true` is ignored; setting it true is refused.

`scripts/release.sh --notes <draft>` creates a version branch from main and opens its version-bump PR through the
same merge queue. `--hotfix` selects the next patch. Retry on the prepared
`release/v*` branch after enqueue failure. The release workflow tags and publishes
the landed main commit using the queue's exact-tree prebuild archives. See the
builtin `cas-cut-release` skill for publication and installation receipts.

## Operator project holds

Use `cas factory hold set --reason "<reason>"` from your own interactive
terminal to stop project dispatch and merges. The state is local to the
project's shared `.cas/operator/project-hold.json`, protected by the existing
operator write policy. It records the operator, reason and time, and retains
both set and lift decisions. Agents cannot change it through MCP or the CLI.

`cas factory hold status` shows the current hold.
`cas --json factory hold status` returns `active` and the complete `history`.
Lift it with `cas factory hold lift --reason "<reason>"`.

While held, startup leads with the hold, ready and awaiting-merge lists hide
action invitations, merge requests and stalled-supervisor relays are withheld,
and spawning and merging refuse even with force or override flags. Unread
relay rows receive no surface receipt; lifting restores visibility and normal
admission. Ordinary mail remains readable. Unreadable hold state stops
dispatch and merges until the operator repairs it. A hold has no automatic
expiry, and an unheld project's staging delivery flow is unchanged.

The hold filters parked rows at MCP list and startup presentation boundaries;
internal task lists retain them for ownership fences, re-close exemptions and
recovery checks. READY TO MERGE generation stops before caching or queueing an
alert during the hold; lifting it alone generates no stale READY backlog.

### Measured ledger estimates

`cas ledger estimate pipeline <stage> --instance <sha>` and MCP `system action=estimate query=pipeline:<stage>:<sha>` record promises from successful measured runs; task/epic lookup uses closed project tasks. `--preview` is read-only. `cas ledger backfill --sync` derives historical facts and synchronizes the ledger without inventing promises. Estimate/outcome kinds use migration m297 and store-open reconciliation, preserving append-only sequence and history. See [ESTIMATES](../../docs/ESTIMATES.md) for endpoints, calibration, outcome semantics and supervisor-owned two-machine backfill proof.

### Delivery detail in the scorecard

For nightly measurements, use `cas scorecard --since <RFC3339> --until <RFC3339>`.
The interval is `[since, until)` and both bounds are required, excluding
`--release`. By default this mode reads local recorded rows only. Add `--capture`
to fetch and retain GitHub sensors for this window before replay, without pulling
Cloud. Text and JSON include refusal calls per observed merge, supervisor wake
latency per harness and issue-filing provenance. Closure receipts are counted by
their update observation. Successful release reconciliation closes additionally
record the time the close command completed; historical closes without that
observation remain unknown.

The window's `efficiency.time_sinks` object and text output report:

- `delivery_waterfall`: one row per merged factory PR to `main` in the window,
  with park, exact-head lane CI, approved verifier dispatch and verdict, PR
  open, first enqueue, final successful queue run and landing. Queue wait
  includes requeues. Overlapping completed stages contribute zero rather than
  double counting; missing timestamps leave adjacent durations unknown. Text
  shows the per-delivery table and median/p90 by phase. JSON also keeps source
  timestamps and run IDs. PR and Actions capture coverage is separate; a
  capture checks workflow starts up to two days before the window.
- Per-task first-lifecycle phases: creation to start, implementation to first
  review/park, review to park, park to train, train to main, and main to
  publication. Intervals are clipped to the requested window. Median/p90 use
  completed intervals; unfinished ends are censored separately. Later phases
  require retained release membership and main-to-publication timing. Only
  completed turns entirely inside one phase receive phase tokens.
- Worker minutes partition registration through the last observed heartbeat
  into in-turn, leased out-of-turn, blocked/waiting, and unassigned intervals.
  Overlapping turns count once. Legacy TaskBlocked events also cover park and
  cancellation; leased silence does not establish what the worker was doing.
- Refusal-to-next-success minutes require the same actor, task, tool and action.
  Repeated successes preserve the first recovery. Per-code tokens include only
  retained, fully contained turns by that actor/task; boundary turns are
  counted as excluded. Unresolved calls and missing context remain visible.
- Supervisor no-op rates and recorded wake reasons; review verdict counts per
  task and execution minutes; cross-machine Cloud creation to local admission
  latency, with invalid clocks excluded. These are admission and execution
  measurements, not evidence that a person acted on a message.
- CI queue and run minutes by job, for runs created in the window. A
  `--capture` run retains job timestamps in `ledger-sensors` captures; later
  reports replay overlapping captures without fetching GitHub. Jobs
  deduplicate by ID using the newest capture. Coverage gaps, missing timestamps
  and capture time are shown; old captures without timestamps remain unknown.
- Retained attributed tokens per bug with an observed main/master merge or
  published release membership in the window. Costs can include earlier turns;
  unattributed turns mean these are lower bounds. A close or train merge alone
  never counts as shipping.

Seven more items live in `ledger_time_sinks_detail.rs` and are flattened into
`efficiency.time_sinks`. Each reads recorded rows only; a source no producer
keeps is a stated reason or count, never a zero.

- `phase_boundaries`: eleven ordered boundaries (created, assigned, first turn,
  first commit, park, review start, review verdict, queue entry, main, tag,
  issue closed). Each adjacent pair reports completed minutes by end in the
  window, a missing-boundary count, tasks that ended there, censored tasks and
  order violations; a boundary source that errors is named in
  `unavailable_sources`.
- `worker_states`: alive minutes partitioned into compiling (worker-run spans),
  paired tool-call time and time in the turn outside those calls, unsplit
  turns when call timings are incomplete or unavailable, waiting on CI, review or
  supervisor, leased-unattributed, idle with ready work and idle with nothing
  ready. Ready spans are rebuilt from tasks, requires-start dependencies,
  claims and starts.
- `reminders`: fired reminders against the turns they woke, per recipient role,
  as acted, no-op or no turn, with latency.
- `ci_load`: reruns (attempt greater than one within a workflow run ID), jobs
  missing identity, peak running and queued jobs, and minutes with a queue or
  at peak, both overall and by runner pool. Pool capacity is not recorded;
  queue pressure is not proof the pool was full.
- `review_deliveries`: rounds per task and cycle, minutes per round, outcomes,
  provenance, and new findings (`from-finding`, `reach:*` labels) attributed to the
  delivery task. Later judgments use recorded reach transitions rather than a
  finding's current labels.
- `peer_action`: admitted and end-to-end latency to a peer-woken action, plus
  routable slots and idle worker slots in capped-capacity samples. Retained turns identify a peer wake, not the exact
  message, so matching uses recipient and time without reusing a turn.
- `model_cost`: turns, minutes and input, output and cached-input tokens by
  harness/model, by phase and for shipped fixes.

Queue entries come from the retained GitHub PR timeline, not a guessed epoch
from the first queue run. `capped_capacity` is sampled when routing a build
with `auto_route_builds` on; nothing is recorded between attempts.

`efficiency_observations` is a local, idempotent telemetry table populated by
successful MCP retries, accepted peer messages, successful issue closes, and
finding reclassifications.
It does not change action admission. The top-five ranking compares recorded
worker, task, message, recovery and job minutes; categories overlap and must
not be added together. Missing sources are excluded from that ranking.

`cas scorecard --release vX.Y.Z` (alias `cas ledger report`) keeps review history per delivery cycle,
with independent, supervisor-direct or unknown historical provenance. The check
stage totals retain their release-time window; the dated review rows show the
complete retained history of those deliveries. Wakes are also grouped by the
authenticated queue notice kind. A missing stamp remains unknown.

The park-to-merge sensor is also present in text and JSON (`sensors`). Its
cohort is the first parks in `[start, end)`: earliest canonical park notes
refined by authenticated lifecycle relay timestamps, each paired with the first
subsequent observed delivery merge on whichever branch the delivery targeted
(`main` or an epic), including merges after the cohort end. Reparks count once.
Median is the usual midpoint; p90 is nearest rank `ceil(0.9*n)`. Unmatched
parks remain right-censored at capture. The local retained store is the
coverage boundary; missing remote history is not inferred.

Sensor health marks a reading BROKEN when its input is missing or the reading
is impossible: no merge counted for a window that has first parks, or a single
duration sample longer than a week. `cas scorecard --offline --check` exits 76
and names each BROKEN sensor on stderr; `scripts/release.sh` runs it for the
unreleased window and refuses to prepare a release on that status.

`cas ledger backfill` reuses the existing verdict and native-turn readers.
Immutable legacy rows receive detail companions; aggregation suppresses their
superseded metrics, so replay does not add another check or wake. Historical
turn replay never initiates supervisor auto-clear. Run backfill on each machine
and sync to recover provenance retained only on its originating machine.

External repairs and hand-entered proofs can be recorded in a task note as one
`LEDGER INTERVENTIONS: <JSON array>` line. Each object contains `occurred_at`
(RFC3339), `intervention` (an InterventionKind), a stable `key`, `actor`, optional
`release` and `task_id`, and a nonempty `source` naming the attestation. Backfill
preserves the observed date, records the source only in the local note, and
uses the stable key for idempotence. Explicit release attribution can include
follow-up work after publication; unrelated releases' attributed rows are
excluded. These rows describe attested work, never an inferred automatic event.

Commit-to-main unwraps release-train main landings into their individual
integrations. The observed delivery log identifies the train; Git retains
individual integrations even when their local observations are absent.

## Compacting oversized task notes

A live supervisor runs `task action=notes id=<task> note_type=compact_notes
notes=<reason>`. Every ordinary note block except the newest 20 moves to
`notes-archive-<sha12>.md` in the task's artifact directory, and one
`NOTES_COMPACTED` note records the archive path, its sha256 and a fingerprint
per archived block. Proof lines, lifecycle audit notes, earlier compaction notes
and the newest evidence summary stay. `merge_task_notes` drops any block a
compaction note fingerprints, so a peer's older copy cannot restore it, while
notes written after the compaction merge as usual.
