---
metadata:
  managed_by: cas
---

# Close Gate — Delivery

## Commit and push

Commit scoped work. Push at park, at checkpoint or stand-down, and once per
review round; never otherwise (`delivery_mode=local_merge` never pushes).

## Pre-park pass

Run these on your delivery diff only, never the whole repository. The principles are paraphrased from pstack (Lauren Tan, MIT).

- **Comments:** run [cas-no-comments](../../cas-no-comments/SKILL.md). Its output is deletions or a reshape flag; you never add a comment.
- **Subtract before you add:** remove any branch no caller reaches and any struct that duplicates an existing one; a smaller diff that fully works wins.
- **Same-surface proof:** a bug fix exercises the incident's real entry point; a failing-first run is optional.

## Clean-tree receipt

Run `git status --porcelain` and `git rev-parse HEAD` at every depth: empty
porcelain and HEAD at the delivered SHA. A rejected write may still have changed
disk; escalate unexplained writes instead of closing over them.

For `depth=light`, deliver the minimal working outcome with honest evidence.
Otherwise map every criterion to executed proof or a named proof owner using
`verify-before-claim`, trace affected consumers and registrations, and consume
the receipts from [discipline.md](discipline.md).

## Report deliverables

A report under `docs/` (an `.html` beside its same-basename `.md`) parks only as a
triplet: the `.md`, the `.brief.md` (with `Audience:` and a `## Critique` table meeting the
cas-ui-craft floor) and the `.html`. The HTML must declare the DESIGN.md tokens, use no network,
put its `data-verdict` first and stay within its height budget. Business reports carry no
task ids and no jargon. A visual-QA PASS is necessary, not sufficient. The G7 refusal lists each gap;
see [cas-html-reports](../../cas-html-reports/SKILL.md).

## Shared docs

Never edit `.claude/CODEMAP.md` or `docs/PRODUCT_OVERVIEW.md`; release prep
regenerates them. Add a bug case as its own `docs/qa/bug-families/<slug>.yaml`
and, where `docs/product-overview.d/` exists, product changes as
`docs/product-overview.d/<task-id>.md`. Missing overview fragments (G-167) or bug families (G-168) warn.
Release prep generates shared docs and reports missing upkeep.

## Changelog at park

<!-- cas-src:begin -->
A delivery that changes shipped Rust, `hub-web/src`, user-run scripts or builtin
skills
<!-- cas-src:else -->
A delivery that changes shipped product code or user-run scripts
<!-- cas-src:end -->
adds a titled Unreleased entry under a category and product area (for
example `### Fixed — Commander` with `- **Title** — description`), as its own
`changelog.d/<task-id>.md` where that directory exists, leaving `CHANGELOG.md`
alone. Test-only, docs-only or internal QA deliveries record a decision note
`no changelog: <reason>`.

The one independent review looks at screenshots of changed screens (phone/desktop,
light/dark). Missing screenshots warn.

## Conditional evidence

- Human-facing output: put the `design:` line from
  [DESIGN.md first](../../design-spec/references/design-md-first.md#5-record-it)
  in the close reason.
- Risk: read task `risk` and `proof_targets`. Full-suite evidence follows
  the project's integration policy. Non-Rust platform risk needs a
  `platform_proof` note with the actual platform, command and passing result.
  A `risk=concurrency` non-Rust target needs one `note_type=loaded_proof` line;
  its refusal prints the parsed and missing fields and an example. Rust
  targets need no loaded proof.
- Spike: record the decision and evidence.
- Epic: every child's delivered work must reach the parent before epic close.

## cas-src surface checklist

Record evidence for each changed surface:

| Changed surface | Delivery evidence |
| --- | --- |
| Builtin skill/agent | One canonical body in every catalog; regenerated reference history. |
| MCP/CLI | Dispatch registration, CLI parity and docs. |
| Hook/gate | `config_gen` and `.codex/hooks.json` projection. |
| Migration | Bootstrap/reconciliation and `doctor_snapshot`. |
| Behavior/state | Affected consumers, including reverse transitions. |
| Public web/terminal | Commit-bound QA receipts for the configured journey. |
| User-visible change | Release-note impact. |

## Close

Close with `PASS <sha>` or `ISSUES <sha>` plus known non-blocking defects,
criterion evidence, the plan section and its metric receipt when the brief links one,
and safety facts. A missed plan metric is never non-blocking.
