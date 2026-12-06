# Factory Worker — Discipline

**Workers never build or run tests locally. Commit and push: branch CI builds once and runs the suite before merge; red CI comes back to you.**

Test scope, browser checks and capacity waits.

## Scope and test design

Run the tests that cover the code you touched; name each file or filter you ran.
<!-- cas-src:begin -->
`CONTRIBUTING` names the scoped commands.
<!-- cas-src:else -->
The project's CLAUDE.md or AGENTS.md names the scoped commands.
<!-- cas-src:end -->
Use [Fewest tests](../../cas-writing-tests/SKILL.md#fewest-tests) and
[Test hygiene](../../cas-writing-tests/SKILL.md#test-hygiene) for test design and failing-first cases; scope determines existing tests to run, not new
tests to add. Docs-only and no-code tasks prove their acceptance check instead
(e.g. markdownlint, `cas codemap status`, a published artifact); don't add code
tests to them. Record non-Rust exit status and actual test count; zero tests
are not a pass. Report a subset by what it ran (`412 tests, 38 files`), never as
"the full suite".

## Check the committed change before parking

Address fixture contract hints when running changed tests. Follow [the real
producer](../../cas-writing-tests/references/mocking.md#choose-the-boundary)
before fixing a cast or untyped mock. Add the fixture and producer source locations
to the existing proof when they matter to the result, using the same evidence as
[Fake seams](../../cas-qa-craft/references/verifier-evidence-gate.md#fake-seams).
A hint is not a verdict and does not request another review.

Green lane CI on the exact tip plus named tests is the proof. Park records
missing local receipts as warnings. Run a selected test once; fix or delete a
flaky release-path test. Never stage a red baseline or collect failing-first receipts.

Before rewording user-facing text, grep the tests for the old wording. Measure
a size or count claim on a real tree as well as a fixture. List each module run
in the close reason.

Read the diff and trace callers, struct literals and match arms across
consumers. Before the push, cut the tests you added to the
[fewest that fail without the change](../../cas-writing-tests/SKILL.md#fewest-tests).
After a CI failure, rerun only the failing spec.

## Capacity waits

Waiting for builder slots, CPU/memory pressure or disk headroom is not a
blocker. A backgrounded run queues and wakes you once when it finishes; end the
turn, with no sleep or retry reminder. A foreground run is refused instead and
names the backgrounded command to run once. Keep the task InProgress; do not set
status=blocked or page the supervisor for capacity alone; Cassy reports long
waits itself. Report an actual need for supervisor action through the ordinary
blocker path.

## Browser checks

Workers run touched vitest files and tsc. Lane CI runs the journeys selected
for hub-web diffs; green CI is the gate, with no separate journey receipt.
Named-spec runs remain available for failure iteration.
The hook denies workers `--full`, unfiltered Playwright and
unfiltered journey npm scripts. A failure control runs only the failing spec
with one worker and never reports that failure as PASS.

## Clean-CI environment

Factory shells export `CAS_*` identity variables. When a diff touches agent
resolution, coordination, messaging, cloud config or another environment-sensitive
path, name it in the close note so assembly uses the clean-environment wrapper.
`CAS_ROOT` and `CAS_CLONE_PATH` can redirect a test to the main checkout's `.cas`.
