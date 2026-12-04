# Turn spend over the Cloud quality-events protocol (GH #2420)

Read-only spike. Cassy at `f73994579c` (strip is `5813616be2`, an ancestor of `main`); Cloud at `origin/main` `eff0f47f8de7` (`lib/quality-events.ts` last touched by `6d38848`). Nothing was written to Cloud or to its checkout.

## Answer

- **Spend cannot cross today, and the client does not try.** Cloud refuses any turn payload carrying a key it does not list, `spend` included. Main strips `spend` before the wire, so no turn is refused for it and no lane parks. No client defect reproduced.
- **Fleet aggregation is blocked on one Cloud change.** `spend` has to join Cloud's turn allowlist with its own nested allowlist. Cloud needs no migration for that. Until it ships, a second machine's turns pull back with no model identity and land in the `unknown/unknown/unknown` split.
- **Two parts of the issue's "Expected" are wrong.** `task_id` already crosses, on the event rather than inside `spend`. "Tolerate unknown keys" would remove a privacy guard Cloud tests on purpose. Details below.
- **The parking is real and is a client property.** One permanently refused turn holds the Turn cursor, so a different future mismatch would park the lane the same way.

## Cloud: what is accepted

- `lib/quality-events.ts:84` — `TURN_FIELDS` is the nine keys `kind, woken_by, notice_kind, supersedes, actions, no_op, input_tokens, output_tokens, minutes`. There is no `spend`.
- `lib/quality-events.ts:92` — `isTurnPayload` returns false on any key outside that set. `:128` turns that into the per-event reason `payload must contain only valid turn metrics`.
- `app/api/teams/[teamId]/quality-events/route.ts:43-47` — a refused event is a per-event entry in `rejected[]` on a **200**. The rest of the batch is stored. It is not a 400.
- `lib/quality-events.ts:127` — payload cap is 4096 bytes serialized. The client enforces the same cap locally (`crates/cas-store/src/quality_event_store.rs:694-696`), so a locally valid turn is never over Cloud's cap.
- `drizzle/migrations/0047_marvelous_lila_cheney.sql` — `payload` is `jsonb NOT NULL`. The only constraint is the `kind` CHECK (`0051`). **A new payload key needs no migration.**
- `lib/quality-events.ts:252-273` — `readQualityEvents` returns the stored `payload` untouched. Once ingest accepts `spend`, pull carries it back with no read-side change.
- `docs/API-REFERENCE.md` (Quality Events) states "Unknown payload fields are rejected; prompts and tool arguments have no fields in this contract". `tests/integration/quality-events.postgres.test.ts:118-119` pins it: a turn with `prompt` or `tool_arguments` must be refused.

## Reproduction against Cloud's real validator

`validateQualityEvents` copied from `origin/main` with only its two `import` lines removed, run under Cloud's `tsx`. Script: `run.mts` in the task artifacts directory.

| Turn payload | Result |
| --- | --- |
| today's wire turn, no `spend` key | accepted |
| `spend {harness, model, effort, cached_input_tokens}` | refused: `payload must contain only valid turn metrics` |
| `spend: null` | refused, same reason |
| unknown top-level key | refused, same reason |
| `prompt` | refused, same reason |

The client never emits `spend: null` (`skip_serializing_if = "Option::is_none"`, `quality_event_store.rs:315`). `wire_payload` sets it to `None`, so the key is absent.

## Client: where the lane parks

- `quality_event_store.rs:562-568` — `wire_payload` clears `spend`. `to_wire` (`:544`) is the only conversion to a pushed event (`cas-cli/src/cloud/syncer/quality_events.rs:231`).
- `quality_event_store.rs:1109-1126` — the existing test pins the wire keys to a copy of Cloud's nine-field list. It must change in the same step as Cloud's allowlist.
- `quality_events.rs:292-317` — a refused turn holds the Turn cursor at the event before it and defers the lane six hours (`:326-330`, `ABSENT_RETRY` at `:56`). A forced sync skips the deferral.
- `quality_events.rs:219` — each round re-reads the next 200 local events after that cursor (`quality_event_store.rs:836-850`, all kinds, ordered by seq). A turn Cloud refuses for payload reasons is refused again every round. Turns more than about 199 events behind it are never sent. That is the issue's "every later turn would stop syncing".
- `quality_events.rs:261-267` — only `400`/`422` bodies naming an unsupported kind are treated as "not live yet". The per-event refusal is on a `200` and is never classified: **a payload refusal is treated like a rollout gap and retried unchanged forever.**
- No tagged release carried `spend` unstripped: `a28969a8c7` (adds it) and `5813616be2` (strips it) both first appear in `v4.54.0`. The issue reports 4.53.0, so its refusal came from an untagged build, and the issue's parked-lane account is read from code here, not from a tagged-release incident.

## What the issue asks for, checked

| Issue says | Finding |
| --- | --- |
| Cloud should accept `harness, model, effort, cached_input_tokens` on turns | Correct, and it is the whole Cloud change. |
| `task_id` should be accepted | Already crosses. `quality_turns.rs:635-637` sets it on the event; `to_wire` copies it (`quality_event_store.rs:549`); Cloud validates and stores it (`lib/quality-events.ts:120,155`; `task_id` column). It does not belong inside `spend`. |
| Cloud should tolerate unknown optional keys | Do not. That is the privacy allowlist the test above pins. Add explicit keys instead. The parking should be fixed at the client. |
| (not in the issue) | `tool_windows_ms` is also in `TurnSpend` (`quality_event_store.rs:288`, added by `83c5d7cf09`, first in `v4.68.0`, after the issue). The strip drops it too. Timing windows carry no text. |

## Proposed Cloud contract

`spend` is optional on a turn. Absent is valid. `null` is accepted and stored as absent. The object is closed:

- `harness`, `model`, `effort` — optional, one to 96 of `A-Z a-z 0-9 _ . : / -`. This is the regex `notice_kind` already uses, and the client's `is_slug` (`quality_event_store.rs:408-411`; `is_slug` at `:572`) enforces the same set locally.
- `cached_input_tokens` — optional unsigned integer below 2^64, like `input_tokens`.
- `tool_windows_ms` — optional array of `[start, end]` unsigned pairs, `start < end`, ascending and non-overlapping, at most 4096 pairs. The 4096-byte payload cap binds first. Cloud need not check the windows against `minutes`; the client already does (`quality_event_store.rs:417-425`).
- Any other key inside `spend` refuses the event, as at the top level today.

Cloud changes: `lib/quality-events.ts` (`TURN_FIELDS` and a nested check), the turn paragraph of `docs/API-REFERENCE.md`, and the turn test beside `quality-events.postgres.test.ts:104-146` (accept a full and a partial `spend`; refuse an unknown or non-slug `spend` key, a negative `cached_input_tokens`, a malformed window).

## Rollout order and limits

1. Cloud ships and deploys first. Cassy must not send `spend` to a Cloud that has not deployed it; that is the exact failure in the issue.
2. Then one Cassy change: `wire_payload` stops stripping, and the wire-keys test at `quality_event_store.rs:1109` takes `spend` into its allowed list.
3. **No backfill.** Cloud keeps the first write per `(team_id, id)` (`lib/quality-events.ts:196`). Turns already synced without `spend` keep none, and the client's Turn cursor is already past them. Fleet spend starts at the first turn recorded after step 2. A backfill needs a Cloud-side upsert of `spend` on an existing turn, which is a larger change and not proposed here.
4. A Cassy build with step 2 against a Cloud without step 1 would park the lane. If that ordering cannot be guaranteed, ship the client guard below first.

## Client guard (recommended, separate task)

A refusal on a `200` whose reason is payload validation should not hold the cursor. Resend that turn once without `spend`; if it is still refused, advance past it and count it in `summary.refused`. Then no future allowlist mismatch can park the Turn lane, and step 2 no longer needs a Cloud-first deploy. The existing test `rejected_turns_do_not_block_other_quality_events_or_pull` (`quality_events_tests.rs:260`) covers the kind-unsupported path and stays as it is.

## Not done here

- No Cloud issue was filed and no Cassy code changed. The fix is not in this checkout, and a stripped-then-restored `spend` has no behavior to prove until Cloud accepts it.
- No live Cloud call. The reproduction ran the Cloud validator source locally.
