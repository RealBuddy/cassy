## Core Concepts

### Batch design and UX evidence

Batch receipts inventory the union of sweep screenshots, functional ledger image
captures and `## Frame index` entries. Each optional `design-ux-review: <JSON>`
line in the published ledger can name `frame` (ledger-relative capture path),
`sha256`, `verdict` (`PASS` or `FAIL`), `reviewer`, `design` (resolved DESIGN.md
reference), `ux` (changed-screen checks), and `kitchen_sink` when present.
`applicable_states` lists state names; `state_evidence` maps each name to a
ledger-relative capture, including pending, empty and confirmation states.

Annotations remain declarations for the existing independent reviewer to assess.
Their absence, malformed metadata, changed/missing captures, declared failures
and missing state evidence produce advisory counts in task notes and per-frame
quality checks. Available annotations and capture digests reach that same review
in full and delta contexts. They do not introduce a second review gate or hold a
PASS receipt. Existing functional FAIL rows and independent verdicts retain their
current behavior.
