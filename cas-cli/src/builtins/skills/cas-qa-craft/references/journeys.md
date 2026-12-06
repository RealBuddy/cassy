# User journeys

A journey is one end-to-end user flow, from a real entry point to the user's
goal, across feature boundaries. Walk journeys, not only the changed piece.

## Journey rows

Run `cas qa ledger init --task <id>` to prefill predicted live journey IDs,
then compare them with the parked impact (`cas qa impact --task <id>`) for
this review round. Add missing journey IDs and walk each from entry to goal.
Prove dark routes stay unreachable and record dead routes honestly. Once a
registry exists, `qa_record` refuses a ledger missing a live journey's row; the
scaffold and `cas qa ledger check` own the row grammar.

## Escape vocabulary

Park does not check CODEMAP or PRODUCT_OVERVIEW; each delivery still keeps the
registry true for what it changed. Add a bug case as
`docs/qa/bug-families/<slug>.yaml` naming the task (park refuses a bug fix on a
live journey without one, G-168), own new surface files that
`cas qa impact` lists, and leave the shared docs for release prep.
<!-- cas-src:begin -->
The `journey-catalog` lane lint (`scripts/doc-fragments.py check`) refuses a
broken registry or bug family.
<!-- cas-src:end -->

## Score the experience

Pass/fail is not enough. Score each journey from 0 to 3 on five dimensions: a
dead end, confusing copy, extra steps, lost context, and waits. Route the
scores by severity:

| Severity | When |
| --- | --- |
| Blocking | any dimension scores 3, or the journey cannot reach its goal |
| High | any 2 on a core journey |
| Normal | any other 2, or a 1 with a concrete fix |
| Note | everything else |

A journey that cannot reach its goal is a defect task, never a note.
