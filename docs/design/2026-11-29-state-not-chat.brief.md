# Agents wake on one line and read current state

Audience: Cassy operator and factory implementers. Supervisor first; QA and workers follow.

Decision: keep the queue, inbox and task stores; replace repeated delivery bodies with a bounded view of current work. Unknown delivery kinds **wake**. This is a design delivery, with no runtime change.

Was: notices and receipts become conversation history, which every later call reads again. Now, as proposed: actionable events wake once with a handle; routine events update state; a turn reads a compact snapshot. A snapshot appended to an existing conversation cannot remove its history. Safe context reset and reseeding remain necessary for the tokens-per-call target.

This revision supersedes the November 27 artifact `design-brief-state-not-chat.md`, especially its default-to-state rule and request for another approval. Task notes record operator approval on November 28 at 12:29 PM ET, with no further approval round. The supervisor's 1:56 PM amendment requires unlisted kinds to wake after lost peer blockers, worker instructions and aged CI failures. Those decisions govern this brief; approval was recorded, not independently witnessed in this session.

## Evidence and limits

Measured source tree: `6fa34d6b9b2bdfa1ada7547b3e520c5d5d61d0f5`. Delivery target: `epic/shrink-the-factory-to-five-blocking-rules-and-meas-cas-80610`, confirmed by the supervisor. The assignment's release-train target was withdrawn.

| Receipt | Content |
| --- | --- |
| `art-e4b5bdf8` | Tonight's transcript usage, queue census and incomplete wake-ledger counters |
| `art-31f13e65` | Complete observed inventory: 103 role/kind/window groups, 71 semantic kinds, volume, body-cost estimate and proposed disposition |
| `art-4eaf512c` | The same inventory before disposition annotations |
| [Inventory CSV](2026-11-29-state-not-chat-inventory.csv) | Committed copy of `art-31f13e65` |

The cited `/mnt/rewind/cas/scratch/token-spike/report.md` is absent. Available originals are `tables.md`, `deep.txt`, and the adjacent `state-not-chat/{research.md,db_volume.txt}`. The task artifact bundle preserves copies. Do not substitute the task description's approximately 15B tokens and $4,923 for the transcript totals: their periods and accounting differ. No measured dollar saving is claimed here.

### Tonight: wild-newt-41

Window: November 28, 10:19:34 PM through November 29, 8:03 AM ET, exclusive at the end. Session: `9f026957-5d1c-4a53-92b8-0fc0870e0061`. Read the local transcript and SQLite in read-only mode. Count each assistant `message.id` once using its last usage record within the window; input is uncached input plus cache reads plus cache creation. Ignore duplicate streaming blocks and API-request blobs.

| Measure | Observed |
| --- | ---: |
| Assistant calls | 149 |
| Input tokens, including cache reads and creation | 28,462,055 |
| Mean input per call | 191,021 |
| First call → final/max call | 39,110 → 275,023 |
| Context growth | 235,913 tokens |
| Compactions | 0 |
| Wall time / calls per wall hour | 9.724 hours / 15.32 |
| Supervisor-reported idle gap | 3:46–7:59 AM ET; zero transcript calls |
| Remaining time / calls per active hour | 5.507 hours / 27.06 |
| Same-session queue rows / stored characters | 87 / 56,866 |
| Nudge-fired rows / distinct nudge-minutes | 30 / 30 |
| User text records | 38: 32 Cassy envelopes, 1 pointer, 3 task notices, 2 other |
| Wake-ledger records / records with a start | 9 / 6; token totals absent |

Thirty nudges are transport observations, not thirty proven separate turns or thirty billed calls. User records, queue rows, wake-ledger rows and assistant calls have different denominators. The idle adjustment subtracts only the supervisor-confirmed gap; it does not infer continuous activity during all remaining hours.

The queue already avoids waking for many routine events, but still puts them in context: 29 auto-clear-skipped rows (4,946 characters), 8 merge outcomes (4,488), 6 task-start relays (2,092), and 2 batch-receipt offers (1,802). That is 45 rows and 13,328 stored characters without a nudge in those categories. These are payload sizes before rendering, not measured resident tokens. One in-progress status still nudged. Five verification notices included supervisor decisions and repeated rejections: suppressing that entire kind would lose work.

### Historical baselines

| Source and window | Recorded result |
| --- | --- |
| Token-spike transcript scan, November 20–27 | 67.591B total tokens across 270,567 calls and multiple projects/harnesses; includes output |
| Same scan: supervisors | 43,159 calls, mean input about 406K; workers about 246K |
| Original delivery research, rolling seven days | 2,938 supervisor wake-minutes, approximately 420/day; 435 classified state-only (14.8%) |
| Original Claude sample, 75 minutes | 225 calls, mean input about 222K, first about 38K, final about 347K; 180 calls/hour |
| Original Codex sample | 2,383 calls, mean about 248K input, seven compactions |
| Original queue table | 9,790 supervisor rows / 6,456,314 characters; 5,332 worker rows / 3,709,006 characters |
| Fixed-window re-read for the CSV | November 20, 2:56 PM–November 27, 2:56 PM ET: 16,828 rows; 8,245 supervisor, 4,814 worker, 3,623 operator, 146 other |

The CSV re-read uses timestamp-aware `julianday` comparisons against the current database. Its role inference follows the original research classifier; it is not a frozen database snapshot. It differs from the old rolling query and later row state. The original table's four role totals sum to 19,107 rows, whereas `research.md` says 18,752. Preserve that discrepancy; use the fixed-window CSV for per-kind comparisons, and the original token scan only for its stated population. Do not combine these counters into a claimed measured saving.

## Inventory and routing

The CSV covers every selected row, including unclassified rows, without publishing message bodies. Columns give window, recipient role, semantic kind, row count, stored Unicode characters, nudge-fired count, hook-surfaced count, estimated body tokens, proposed policy and destination. Body cost is **characters / 4**, an estimate before quiet markers, digests, truncation or later replay. Actual per-kind billed token cost is unavailable; recovering it needs transport-to-transcript attribution. It is not valid to multiply every row by a whole-call mean and sum the results.

The following is the exhaustive policy for the observed kinds. Unknown kinds stay visible and wake; no prose-based heuristic may silently convert a message into state.

| Proposed policy | Observed kinds and conditions |
| --- | --- |
| Wake | Operator messages; task assignment; lifecycle reopened; worker stall nudge; supervisor-authored instructions; blocker notices; blocked lifecycle/status; CI failed/train CI red; binary skew; progress stalled; supervisor stalled/unread; asks, watchdog blockers and answers; worker-check completion; verification-close and post-merge-close recovery |
| State, after the snapshot reader ships | Acknowledgment receipts; director liveness; task started/ready/closed relays; merge outcome; train merge; batch-receipt offer; quiet supervisor digest; worker idle; worker status in-progress/partial/parked/read; auto-clear-done/context-reset notice and supervisor handoff, represented by the first snapshot |
| Delete producer after its replacement works | Auto-clear-skipped prompts: keep the diagnostic in the event ledger. Worker lifecycle-closed messages: end the worker after terminal task state is durable; defer deletion until worker lifetime handling is proven |
| Startup snapshot | Supervisor and worker boot prompts: one startup wake, role/task handles and forced initial snapshot replace repeated embedded state; safety instructions still have a durable role source |
| Conditional; otherwise wake | Merge-ready, awaiting-merge, candidate-ready, director-ready and verification: state only when no human action remains and automatic progress has a live owner. Verification rejection, supervisor-call, conflict, held progress and aged CI red wake, even on an already-seen tip |
| Conditional; otherwise wake | Release cut/train ready: one wake per release/candidate requiring action. Closeout/post-publish/train-sync/release-cut notices become state only after publication, installation, reconciliation or rebase actions have an owner or have finished |
| Conditional; otherwise wake | Capacity wait, batch-close hold, detached repeated review, reminder-expiring, delivery-stalled, worker-stalled, expired verification, progress-close-refused/operator-held, and holding/waiting statuses: state only for an owned wait with no decision due; a missing owner, expiry or escalation wakes |
| Conditional; otherwise wake | Reminders: self-set deadlines wake. A completion reminder becomes state only when the same completion has a durable owner and recoverable action; CI red and failure escalation still wake |
| Conditional; otherwise wake | Peer/agent messages, worker-peer copies, generic status and nonquiet supervisor digests: typed receipts/status may become state; questions, blockers, instructions and actionable answers wake. Unstructured content keeps its wake |
| Outside agent context | Commander operator-inbox status, answer, ask and watchdog mirrors retain their current delivery; do not count them as agent token savings |
| Default wake | Unclassified director and other-source events, and every future or unlisted kind; record their counts for later classification |

These are proposed dispositions, not claims about the running binary. Sender identity and producer-owned event metadata determine routing. A caller cannot label an instruction as a harmless receipt to bypass delivery. The state phase requires a functioning state reader and durable ownership before it suppresses any existing actionable path.

## Snapshot and wake interfaces

One module owns the view and the stable cursor:

```text
state_snapshot(session, recipient, harness_turn, since_revision?) -> {
  revision, semantic_hash, text, overflow_handle, action_handles, emitted
}
```

The recipient comes from registered identity and session scope. Read existing stores; do not create a second message database. `since_revision` selects changes, but unresolved asks and blockers remain present until resolved, even after they have been shown. `text` targets 600 Unicode characters and has a 1,000-character hard cap. Collapse overflow to counts plus an authenticated page handle; never cut an ID or action. The handle must retrieve every omitted item in stable order.

| Snapshot field | Source and resolution |
| --- | --- |
| asks | Questions, blockers and instructions for this recipient, oldest first; resolve by linked answer or authoritative task action, not by transport acknowledgment |
| merges | Candidates requiring this recipient, with task, full candidate identity behind the handle, blocker and owner; omit routine successful transitions |
| CI | Unresolved red runs for owned candidates, age, owner and run handle; a new run or overdue unresolved failure re-arms action |
| workers | Counts of executing, idle, blocked and stalled workers; details by handle |
| train | Current release state, next required action and its owner |
| changed | Added, resolved and changed items since the recipient's acknowledged revision |
| next | Earliest pending event/deadline reminder, or none; open work without a wake source is visible here |
| context | Latest measured input, reset threshold and source timestamp; unknown stays unknown |

Hash semantic content, including meaningful age/escalation transitions, rather than the clock printed in the header. Emit on the first turn, after compaction/reset, or when state changes. Record the revision as surfaced only after the harness delivery succeeds. A repeated unchanged tool boundary emits no duplicate block. A new turn can use the current revision; if unchanged, a compact revision reference suffices while its snapshot remains in context. After reset it must receive the full snapshot again.

```text
CAS wake: action #4293772; read current state.
state r184: asks 1 (verification decision, #4293772); merges 1;
CI 0 red; workers 1 executing, 1 idle; train awaiting decision;
changed +1 ask; next CI event; context 191K/300K. more: state/r184
```

The runtime wake line is at most 120 characters, contains no body, and names a durable action handle. It precedes the snapshot where the harness permits a combined delivery. The full operator prompt remains operator content, outside the machine-wake budget. Original blocker/instruction bodies remain intact and are read automatically by handle before acting; a snapshot summary cannot authorize work beyond the original message.

For merge readiness, deduplicate by recipient, task, full tip and action generation. New evidence requiring a decision, a rejection, a lost owner, a changed verdict or an aged red run creates a new generation even on the same tip. Resolving the action retires the wake; merely showing it does not. This fixes the old brief's unsafe blanket one-wake-per-tip promise.

A missed transport is retried through existing delivery/provenance machinery. A missed action stays in the next snapshot. If snapshot construction fails, retain the pending rows and use the existing actionable delivery path with a bounded failure handle; do not acknowledge or suppress work. No new mandatory approval or blocking gate is introduced.

## Claude and Codex delivery

Paths below are relative to the measured source tree. These are integration seams, not claims that snapshot delivery is implemented.

| Surface | Existing seam | Proposed delivery |
| --- | --- | --- |
| Queue classification | `crates/cas-store/src/prompt_queue_store.rs:5705`, `supervisor_delivery_kind` currently sends routine/duplicate events to a digest | Explicit allowlist for state, preserving bodies and provenance; unknown is wake. Migrate named kinds individually |
| Shared inbox renderer | `cas-cli/src/hooks/handlers/handlers_middle/factory_inbox.rs:484`, renderer at line 802 | One snapshot selector/receipt replaces state digests across turn-start and tool-boundary paths |
| Claude turn start | The same file handles `UserPromptSubmit`; teammate turns can lack that hook | Initial or changed snapshot at prompt submission; first tool boundary is the fallback for a teammate turn |
| MCP result appendix | `cas-cli/src/mcp/tools/service/server_handler.rs:917` and `:958` | Preserve the actual tool answer, append the same snapshot only if not already emitted for this turn/revision |
| Pane wake/body delivery | `cas-cli/src/ui/factory/daemon/runtime/delivery.rs:715` and `:795`; inline-body choice in `queue_and_events.rs:10175` and `:11455` | Pointer-only machine wake; keep provenance registration, successful-transport receipts and actionable-body retrieval |
| Codex turn start | `cas-cli/src/cli/hook/config_gen.rs:1042` already registers user-layer `UserPromptSubmit` | Use that hook when the installed harness supports it. Otherwise deliver pointer plus snapshot through the existing typed-payload seam; no assumption that Claude hooks fire |
| Codex mid-turn | `config_gen.rs:1034` and `:1150` cover PostToolUse for Bash/MCP; the MCP appendix also exists | Share the revision receipt with turn-start delivery, drain all pending actions by handle, and prevent hook/appendix duplication |

The November 27 brief described missing Codex turn-start/MCP hook coverage. The measured source now contains both registrations. Live installation and hook execution are **not verified** by this source inspection. Rollout must prove them on each supported installed harness, including an idle wake, a busy turn, hook failure and a reset. Do not maintain separate Claude/Codex policy tables.

## Shippable migration and deletion order

Each row is independently revertible. Keep durable rows; remove replaced context writers only after the corresponding reader and transport checks pass. Existing in-flight work must be reconciled before staffing duplicates.

| Step / owner | Change and deletion | Measurement and rollback |
| --- | --- | --- |
| 1. Supervisor delivery owner | Introduce explicit routing and action-generation deduplication. Move named receipt/status kinds into state only behind a working reader. Delete auto-clear-skipped prompt production at `cas-cli/src/supervisor_auto_clear.rs:483`; retain its ledger fact | Replay the inventory; count wakes and unknowns by kind. No lost asks, peer blockers, instructions or aged red CI. Revert the affected allowlist entry on a missed action |
| 2. Supervisor snapshot owner | Ship the shared renderer and receipts in both harness adapters. Delete state digest output, routine inline supervisor cards and repeated already-shown pointers. Replace the Stop reminder at `cas-cli/src/hooks/handlers/handlers_middle/session_stop/stop_flow.rs:799` with durable `next`/missing-owner state that wakes on escalation | Snapshot p95 at most 1,000 characters, no duplicate revision per turn, no action resolved by viewing. Revert the adapter if recovery or delivery fails |
| 3. Supervisor context owner | Replace embedded SessionStart state/boot dumps with snapshot plus role, task and evidence handles. Retain required safety instructions. Use the existing safe reset/handoff path to reseed bounded context, with no reset during an unsafe in-flight mutation | First-call input target at most 32K versus tonight's 39,110; mean at most 150K over matched work. Unanswered actions survive restart. Missing state or unsafe handoff rolls back reset/reseeding |
| 4. QA/verifier owner | Reuse the same reader for exact candidate, dispatch, findings and proof handles. Delete repeated dispatch/receipt bodies once candidate identity and verdict retrieval survive resume | Measure baseline first: cost per dispatch, calls, duplicate wakes and lost verdicts. No numerical savings claim yet; revert on a wrong candidate or lost verdict |
| 5. Worker owner | Reuse snapshot for assignment/reopen/instructions and check completion. Delete terminal lifecycle mail only after worker shutdown/recycle is reliable; replace repeated worker boot state with handles | Measure assignment-to-start latency and tokens per delivered task first. No lost assignment, unblock or check failure; revert a migrated kind on failure |
| 6. Tool-output owner, separate follow-up | Answers plus page/artifact handles replace task, status, reminder and shell dumps. Delete default expanded renderers, retain explicit full retrieval | Historical shell results were about 250M of 442M tool-result characters. Establish current byte and replay baselines before setting savings targets |

Step 3 is essential for sustained context reduction. Neither a short wake nor a 600-character snapshot erases the prior 275K input. On a running conversation, these changes reduce new growth; the existing history remains until an actual safe reset/compaction/reseed. Snapshot transport and context management must be measured separately.

## Token math and scorecard targets

Let `C` be assistant calls per active hour and `I` mean input tokens per call, counting cache reads consistently. Hourly input is `C × I`. Keep output, billable dollars and cache pricing separate.

| Stage | Input/call | Calls/active hour | Input/active hour |
| --- | ---: | ---: | ---: |
| Tonight, observed | 191,020.50 | 27.0554 | 5.168M |
| After routing/snapshot, target | At most tonight's baseline until reset | At most 24 | At most 4.584M if input stays flat |
| After bounded context reseeding, target | At most 150,000 | At most 22 | At most 3.300M |

The final target is about **36% less hourly input**, not a measured result. Test on comparable supervisor work and report both active and wall-hour rates; a long idle gap must not masquerade as an improvement. There is no post-change session in this design-only task.

Historical scenario: removing 435 state-only wake-minutes at one avoided 220K–250K call each would avoid about 95.7M–108.75M input tokens/week. It is an estimate: wake-minutes can contain coalesced events, multiple calls or incomplete delivery. It is not additive with the hourly target. The old claim of 38% no-op turns/9.5B tokens has no derivation in the available originals and is excluded.

Tonight, the 29 skipped-clear rows cost zero observed nudges already: deleting them saves context growth, not 29 turns. The one nudging in-progress status is an explicit state candidate. The two approved/automatic-retry notices are conditional candidates only while retry ownership is live and no overdue failure needs attention. Thus a 30 → 27 nudge scenario needs those conditions proven; it is not a replay result. Keep supervisor-call and rejection notices awake.

For each step, the scorecard owner records a fixed window, source revision, installed binary/harness version, workload and these rows:

| Metric | Comparison / target |
| --- | --- |
| Input per assistant call, by harness/role | Deduplicated transcript usage; final supervisor mean at most 150K |
| Calls per active and wall hour | Same idle definition before/after; final at most 22/active hour |
| Wakes by kind and action generation | Queue transport plus transcript receipt; no state-only wake; unknown-kind count reported |
| Unanswered actionable work | No lost delivery; after ten minutes, expose age, owner and escalation. Report counts and p95 resolution time |
| Wake-to-first-action latency | Must not regress against the matched baseline; incomplete ledger data stays unknown |
| Snapshot size / duplication | p50/p95 characters, overflow count, suppressed unchanged revisions; p95 at most 1,000; zero duplicate same-turn revisions |
| Context growth and resets | First/final/max input, safe reset count, recovered actions; first-call target at most 32K |
| Delivery efficiency | Input per merged delivery and per resolved decision; count no-op turns only with an explicit reproducible definition |

Use three matched days before/after where available; record confounders such as worker lifetime changes, memory cleanup, release incidents and changed models. Compare proxy and transcript totals separately until a verified session join reconciles them. Capture queue snapshots and per-call usage records so mutable delivery receipts cannot silently rewrite the baseline. Do not poll state just to generate this scorecard.

## Acceptance and critique

| Requirement | Evidence / status |
| --- | --- |
| Inventory with volume and cost | `art-31f13e65`, committed CSV, tonight's `art-e4b5bdf8`; all selected rows covered. Per-kind body cost is estimated; billed attribution is unavailable |
| Snapshot and wake interfaces | Defined above, including overflow, identity, resolution, deduplication and failure recovery |
| Claude and Codex delivery | Source seams checked on the measured tree; installed-harness execution deferred to adapter rollout owners |
| Ordered, measurable migration and deletion | Six independently revertible steps, explicit old writers and scorecard targets |
| Before/after token and call targets | Observed 191K × 27.06/active hour; proposed 150K × 22. No achieved saving claimed |
| Approval before implementation | November 28 approval and safety amendment recorded in task notes; this task adds documentation only |

## Critique

| Risk | Design response / remaining evidence |
| --- | --- |
| Unknown kind hides a blocker | Default wake, count unknowns; only producer-owned explicit state conditions suppress |
| Same-tip deduplication hides new trouble | Action generation includes changed verdict, ownership and overdue failure, not tip alone |
| Snapshot truncation loses an instruction | Oldest unresolved actions plus complete overflow retrieval; original body required before action |
| Snapshot claims flat context | Explicitly separates lower growth from safe context reset; savings remain targets |
| Missing or duplicated harness hook | Shared turn/revision receipt, existing delivery fallback; live proof deferred to implementation |
| Baselines overstate precision | Counts, character estimates, token usage and transport events are separated; missing report and inconsistent historical totals are disclosed |

Safety evidence for this delivery: only the brief and its aggregate CSV change. Queue reads used SQLite read-only mode; no queue, task-routing, hook or runtime behavior was modified. There are no live QA journeys for this document. Product behavior, latency and savings are not verified by a design artifact.

Design voice: `DESIGN.md@b43940e432`, inheriting `hub-web/DESIGN.md`; Markdown only, with no visual styling added.
