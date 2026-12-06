---
metadata:
  managed_by: cas
---

# Close Gate — Delivery

Read at delivery. Task start lists what close will check; a refused park lists
every failed gate and what it parsed. Fix them all silently, then retry once.

## Commit and push

Commit scoped work. Push at park, at checkpoint or stand-down, and once per
review round; never otherwise (`delivery_mode=local_merge` never pushes).
<!-- cas-src:begin -->
The pre-push hook runs `scripts/fast-rows-pre-push.sh`
when present.
<!-- cas-src:else -->
A configured pre-push hook gives early feedback; CI owns that proof.
<!-- cas-src:end -->
Green lane CI on the exact tip plus named tests is the proof; missing local receipts warn. Park never runs checks.

After pushing a code delivery, you can optionally run
`verification action=self_review task_id=<id> head_sha=<tip> summary="<planned close reason>"`.
For `local_merge`, use the committed local tip. Read the result with
`verification action=self_review task_id=<id>`. This uses the same prompt, model and
candidate as pre-merge review and returns findings before park. Park records a current
passing receipt; missing, pending, stale or failing results produce an advisory and
an allowed G-170 fact. Self-review never refuses park. The supervisor still requests
its independent verifier after park; self-review grants no merge approval.

## Rule-driven sites

For an existing stakeholder rule cited in the task or newest supervisor brief,
declare each causal code and test site in the brief or close reason as one JSON line:

```text
Rule-driven sites: [{"rule_id":"<id>","path":"src/file.rs","anchor":"<exact trimmed source line>","scope":"<verbatim scope>"}]
```

Use `stakeholder.scope` verbatim. If a brief already lists anchors without scope,
repeat those entries with scope in the close reason. Do not add source comments.
A process-rule citation alone needs no declaration.

## Pre-park pass

Run these on your delivery diff only, never the whole repository. The principles are paraphrased from pstack (Lauren Tan, MIT).

- **Subtract before you add:** remove any branch no caller reaches and any struct that duplicates an existing one; a smaller diff that fully works wins.
- **Same-surface proof:** a bug fix exercises the incident's real entry point; a failing-first run is optional.

## Clean-tree receipt

A rejected write may still have changed disk; escalate unexplained writes
instead of closing over them.

For `depth=light`, deliver the minimal working outcome with honest evidence.
Otherwise map every criterion to executed proof or a named proof owner using
`verify-before-claim`, and trace affected consumers and registrations.

## Ledger preflight

When task start's close checks list a Ledger or `Adversarial probe` line, run
`cas qa ledger init --task <id>`; it prints the path and keeps existing evidence.
Fill it from the real walk, then fix every `cas qa ledger check <path> --task <id>`
diagnostic. A structural PASS does not judge captures.

## Report deliverables

A report under `docs/` parks through the G-51 report-quality gate, which lists each
gap; see [cas-html-reports](../../cas-html-reports/SKILL.md).

## Merge and freshness

A successful park reads `PARKED <sha> on <branch>; awaiting merge verdict; nothing more to do`.
A dispatched verifier reviews the candidate before publication; PASS publishes
and closes, FAIL reopens it to you with findings. A MERGE REQUIRED refusal
follows [recovery.md](recovery.md#merge-required); while a merge is pending,
follow [recovery.md](recovery.md#while-the-merge-is-pending).

`commit_receipt=<sha>` names this task's delivered commit when squash or
cherry-pick changed its identity; `completion_receipt=<json>` delivers an
unpublished tip for candidate verification. A following task starts its own
branch from the epic tip (`factory/<name>-<task-id>`), preserving the parked
one.

## Shared docs

Add a bug case as its own `docs/qa/bug-families/<slug>.yaml`.

## Conditional evidence

- [Batch QA](details.md#batch-qa) (the default) owns the walk; delivery evidence is advisory at close. Fixture and integration receipts
  prove changed behavior; missing live walks and batch receipts warn.
  Independent review owns available screenshots.
- Human-facing output: put the `design:` line from
  [DESIGN.md first](../../design-spec/references/design-md-first.md#5-record-it)
  in the close reason.
- Spike: record the decision and evidence.

### Cross-machine proof logs

Publish and attach a peer proof in one call:

```text
artifact action=publish task_id=<task-id> path=<log> note_type=platform_proof notes="<platform, command, revision, passing result>"
```

Use `note_type=loaded_proof` for a loaded receipt. The owning machine reads it
with `artifact action=fetch task_id=<task-id> id=<art-id>`. Cite the artifact
id; a machine-local path warning means the evidence still needs publishing.

## cas-src surface checklist

Record evidence for each changed surface:

| Changed surface | Delivery evidence |
| --- | --- |
| MCP/CLI | Dispatch registration, CLI parity and docs. |
| Hook/gate | `config_gen` and `.codex/hooks.json` projection. |
| Migration | Bootstrap/reconciliation and `doctor_snapshot`. |
| Behavior/state | Affected consumers, including reverse transitions. |
| User-visible change | Release-note impact. |

## Close

Close with `PASS <sha>` or `ISSUES <sha>` plus known non-blocking defects,
criterion evidence, the plan section and its metric receipt when the brief links one,
and safety facts. A missed plan metric is never non-blocking.
VERIFICATION REQUIRED follows [Verification-required close](recovery.md#verification-required-close).
