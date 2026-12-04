# Cross-machine Slack owner routing (GH #1438, Cloud #270)

Read-only spike. Cassy at `7ea454b3fe` (`main`); Cloud at `origin/main` `eff0f47f8de7`, whose routing, API, schema and contract tree equals PR #271 head `9bfcab91ec65`. Nothing was written to Cloud, Slack or the Cloud checkout.

## Answer

- **The reported case does not reproduce on current main, on either side.** With a live claim, the occurrence is routed to the owner's slot only, the non-owner's poll returns nothing, and a lost ack, duplicate push/sweep, handoff and unavailable owner all behave as the issue asks. No client defect was found in the wake path.
- **The mechanism of the October 30 symptom is fenced twice.** It was v1 first-claim-wins on the channel. Cloud no longer leases v1 events for any non-legacy binding, and the client reads a managed binding through v2 only.
- **One client-owned gap is real and is not this issue's symptom.** Nothing renews a thread claim. It lapses 300 s after the last claim or renew and the thread then routes as unclaimed fanout to every live supervisor. That is the documented fallback, not a loss, but it means owner-only routing holds only while the model remembers to renew. Recommend a follow-up task; not fixed here (a feature with policy choices, not a smallest fix).
- **Not exercised:** the physical run with two Cassy binaries against a live Cloud and Slack. It needs a disposable authority and Slack writes, which this spike was told not to touch.

## Cloud: where the route is decided

- `lib/coordination/occurrences.ts:29` `threadOwnedSql`: a thread is owned while `state = 'claimed'` and the lease is unexpired, or an unresolved reply pins it.
- `occurrences.ts:46` `routeReadersSql`: an owned thread routes to its owner slot only (`route_kind owner`); otherwise one `unclaimed_fanout` route per active slot whose current registration is a live supervisor of the bound project. Routes are inserted only by the observation that creates the occurrence, so duplicate push/sweep observations add none.
- `lib/coordination/deliveries.ts:90` `claimDeliveries`: every lease is filtered `d.reader_slot_id = actor.slotId`. Another reader cannot lease or ack it (`:163`). A route a peer has since come to own is cancelled instead of leased (`ownedByPeerSql`, `:43`, applied at `:78`).
- `lib/violet/activity-queue.ts:96` v1 claim: skips every event whose channel has a binding with `mode <> 'legacy'`. This is the original first-claim-wins path, closed Cloud-side.
- `lib/coordination/actor.ts`: one slot per (team, project, user, factory id); a newer registration of the same slot supersedes the older (`unknown_registration` for the older).

## Cloud: the proof

`tests/contracts/coordination-recovery.postgres.test.ts:323` (`GH #270 / Cassy #1438`, `:356`) runs the HTTP route handlers on a real disposable PostgreSQL with two registrations on distinct machines (`laptop-a`, `desktop-b`) and the issue's own thread `1793360106.970779`:

1. B claims the thread (`acquired`, generation 1). A human reply is observed: one route, `owner`, to B.
2. A polls first: `[]`. Duplicate push and sweep observations: same occurrence, same routes. B leases it; A still gets `[]`; A cannot ack B's lease token (`not_found`). B's ack is lost; the same delivery is re-leased with a new token and admits once.
3. Generation-bound handoff to A (generation 2): the next occurrence routes to A only; B gets `[]`.
4. Owner A's registration shut down: the route stays `pending` for A, B cannot absorb it, A's claim returns `unknown_registration`, and B's reply attempt is `rejected not_owner`. After idle expiry (362 s) new activity fans out to B (`unclaimed_fanout`); B's reply attempt is `rejected claim_not_active`; A's old route stays pending.
5. The test logs request, registration, occurrence and delivery IDs (`GH270-owner-routing`) with no Slack bodies.

CI evidence on `main` at `72fcc7c3` (same tree as `eff0f47` for the paths above): workflow `test` run `45067816717`, job `test-postgres` `137347821521`, 69 files / 858 tests passed, `coordination-recovery.postgres.test.ts` 4 tests. The same on PR head `9bfcab91`: run `45066410656`, job `137343442209`. Issue #270 closed COMPLETED at 2026-11-22 20:41 UTC with PR #271.

## Client: where the wake is consumed

- `violet_activity.rs:2263` the daemon tick calls `read_managed` for the live supervisor registration. Legacy poll and sweeps run only when it returns `None` (`:2293`).
- `violet_reader.rs:846`/`:864`: `None` only for an explicit `coordination_scope_required` before any managed observation (`:874`). A refused or uncertain managed claim returns a report, never a v1 fall-through.
- `violet_reader.rs:349` `check_owner`, applied at `:376` (claim walk), `:534` (adopt) and `:558` (walk): an `owner` delivery whose registration differs from the caller is released unread. This is defence in depth; Cloud never hands it over.
- `cloud/coordinator.rs:352`: the registered `factory_id` is `cassy-slot-<sha256(machine, project, supervisor, factory session)>`, so two machines cannot collapse into one slot. `factory.slot_id` (`presence.rs:321`) overrides it and, per its own help text, sharing one deliberately supersedes the earlier registration. This machine sets none for gabber-studio; `.cas/` is git-ignored, so the Mac's value is unverified from here.
- `violet_reader_tests.rs:963` `owner_routed_mention_wakes_only_its_registration_cas_0288` covers owner-only versus unclaimed fanout with two registrations on a real prompt queue. It mocks Cloud, so it proves response consumption, not election.

## Contract drift check

Cassy's vendored `cas-cli/tests/fixtures/coordination_contract/v1` against Cloud `tests/contracts/coordination/v1` at `origin/main`: byte-identical for every wake-path file (`violet_activity--claim_v2`, `--ack_v2`, `activity--observe`, `deliveries--rebind`, `--receipts`, `--recover`, all `external_work--*`, `handoffs--accept`, `operations--lookup`). `reply_intents--dispatch.json` differs (reply path, not routing). Cloud-only files not vendored: `bindings--activation.json`, `deliveries--lookup.json`, `reply_intents--preflight.json`. The client's activation parse (`violet_reader.rs:153`) reads `binding.channel_id` and `binding.activated_at`, which the Cloud activation fixture carries in the same shape.

## The gap: nothing renews a claim

- Cloud: `lib/coordination/claims.ts:12-13` "300-second idle lease, renewed by the client about every 100 seconds"; only claim, renew and handoff accept extend it. Spec `docs/specs/2026-10-16-multi-supervisor-coordination.md:90` says "renewed by bounded background work".
- Client: `renew_claim` is reachable only as an explicit command (`coordination_external_work.rs:313`, `cli/coordination.rs:229`). The daemon's external-work job (`external_work_reconcile_jobs.rs:15`) only reconciles journaled uncertain mutations. The Violet skill states it outright: "nothing renews it for you" (`builtins/skills/violet/references/push-wake.md:26`).
- Effect, by composition: a supervisor that claims a thread and then goes quiet for 300 s loses owner routing, and the next human reply fans out to every live supervisor, including the one that never owned it. The owner still receives it. An unresolved reply pins the claim, so a thread mid-reply is safe.

## Remaining ownership

| Boundary | State | Owner |
| --- | --- | --- |
| Cloud election, owner route, per-reader lease, handoff, unavailable and expired owner | PASS (real PostgreSQL, CI on main) | Cloud |
| v1 first-claim-wins path | Fenced in Cloud and client | closed |
| Client consumption and owner fence | PASS (mocked Cloud, fixtures byte-identical) | Cassy |
| Claim durability past 300 s | Gap: no background renewal | Cassy, new task |
| Two Cassy binaries against a disposable Cloud | NOT EXERCISED | operator / Cloud (needs authority and Slack writes) |
| Mac's `factory.slot_id` and live activation state | NOT VERIFIED | operator |
