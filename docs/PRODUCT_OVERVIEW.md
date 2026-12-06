# Cassy - Product Overview
>
> Auto-generated domain snapshot. Regenerate with /project-overview when the domain model drifts.

## Pitch

Cassy is a local-first multi-agent coding factory and persistent context system for developers working in Git repositories.
Tasks, memories, rules, skills and repository knowledge live in one local store; Cloud sync, the machine hub and the Commander browser app are optional.
Every delivery is checked before it merges: tests, the journeys a change touches, documentation upkeep and, after release, a live post-release check.

## Personas

- **Operator** - the repository maintainer: starts factory sessions, picks the work, reviews delivery evidence, approves releases and can answer from Commander.
- **Supervisor agent** - plans epics, assigns one task at a time to workers, merges pushed deliveries once CI is green and the plan target is met, and coordinates with supervisors on other projects or machines.
- **Worker agent** - executes one assigned task in its own worktree, runs the targeted tests, and pushes a committed result for review.
- **QA reviewer** - walks the journeys a delivery touches on the real build and records an approve or reject verdict in a QA ledger.

## Core Concepts

- **Epic / Task** - an epic is a larger outcome built from tasks; a task is a prioritized work item with a lease, notes, an owner and close requirements.
- **Worktree** - a separate Git checkout and branch that isolates a worker's changes; under disk pressure, build caches left by removed checkouts are reclaimed oldest first.
- **Factory session** - a live supervisor and its worker fleet, coordinated through the terminal UI.
- **Delivery branch** - the pushed `factory/<name>` branch a task is proven and merged from; a supervisor `rebind_branch` approves a replacement branch after an audit of the old tip.
- **Close gate** - the evidence, test-receipt and merge checks that decide whether a delivery may close.
- **Merge on green** - `READY TO MERGE` requires an owned, pushed delivery with green CI and worker completion.
- **EPIC READY** - a deduplicated action sent to the epic's live owner once every child task, including those of an accepted split, is closed.
- **Epic split** - two supervisors divide one epic's tasks; each side's claim is refused to the other until the split is accepted, cancelled or expires.
- **Memory, Rule, Skill** - durable facts, versioned instructions that sync into agent harnesses, and procedural playbooks agents load for a kind of work.
- **Knowledge page** - a distilled, source-linked page about the current repository; the code index connects symbols to that context.
- **Journey registry** - a project's `docs/qa/journeys.yaml` (drafted by `cas qa journeys --seed`): each user journey's owner files, specs, surfaces and live, dark or dead status.
- **Journey impact** - which journeys a diff or delivery touches, the evidence each needs, and the files no selected journey represents.
- **Review tiers** - close classifies a delivery by the paths it changes and records the tier on the task.
- **Friction ledger** - an append-only record of every check, supervisor intervention, escape, release, feature verdict and identified Cassy problem, written automatically by the code path that saw it.
- **Gate registry** - factory checks have stable codes across gate, guard, watchdog, notice and CI families.
- **Plan conformance** - the verifier reads the epic's referenced plan and reports `PLAN-FIT` against the delivery's assigned scope and outcome targets.
- **DESIGN.md first** - every report, page, chart, note, UI, terminal output, drawing or image an agent produces wears the target project's `DESIGN.md`.
- **Provider account** - a Claude or Codex subscription identified by provider account and organization/workspace IDs, displayed by login email.
- **QA candidate** - an exact-revision binary for a QA walk.

## Primary Journeys

1. The operator launches `cas`, reviews the active epic and staffs workers for its ready tasks.
2. A worker starts its lease, commits in its worktree, runs targeted tests and pushes; the supervisor merges on green, and the verifier's verdict at the merge commit closes or reopens the task, unless its review tier needs no verifier.
3. A QA reviewer runs `cas qa impact` on a delivery, scaffolds evidence for the task's recorded source branch tip with `cas qa ledger init --task <id>`, walks the touched journeys, and runs `cas qa ledger check <path> --task <id>` before submitting the verdict.
4. A supervisor messages a supervisor on another project or machine, sees RECEIVED or PENDING, or splits an epic with that peer.
5. `scripts/release.sh` prepares releases and checks queue admission once.
6. An operator prepares a client-branded SOW delivery report with before/after evidence for each requested change.
7. An agent calls `cas serve` tools to find tasks, memories, rules, skills and knowledge while it works.
8. The Commander shell Accounts icon lists accounts by machine and provider, with login state, capacity and Eastern 12-hour reset times.
9. The operator invokes the builtin `finish` skill (`/finish` in Claude Code) to stop the background work it started, clean up session work and save a handoff and learnings.

## Authoritative Sources

- Product pitch and user-facing surfaces: `README.md`.
- Coordination and context-system boundaries: `cas-cli/docs/ARCHITECTURE.md`.
- Task lifecycle and close states: `crates/cas-types/src/task.rs`.
- Agent roles and session responsibilities: `crates/cas-types/src/agent.rs`.
- Memory, rule and skill records: `crates/cas-types/src/entry.rs`, `crates/cas-types/src/rule.rs`, `crates/cas-types/src/skill.rs`.
- Adaptive QA: `cas-cli/src/qa_registry.rs`, `cas-cli/src/qa_impact.rs`, `cas-cli/src/qa_ledger.rs`, `cas-cli/src/qa_post_release.rs`, `docs/qa/impact.md`, `docs/qa/docs-upkeep.md`.
- CLI and MCP surfaces: `cas-cli/src/cli/` and `cas-cli/src/mcp/tools/`.
- Commander browser app: `hub-web/`.
- Analysis reports: `cas-cli/src/builtins/skills/cas-html-reports/` (supervisors brief from `references/supervisor-brief.md`).
- Release and delivery reports: `cas-cli/src/builtins/skills/cas-release-report/`, `cas-cli/src/builtins/skills/cas-sow-delivery-report/`, `cas-cli/src/builtins/skills/cas-feature-report/`, `cas-cli/src/builtins/skills/cas-customer-release-notes/`.
- Branding of human-facing output: `cas-cli/src/builtins/skills/design-spec/references/design-md-first.md`; `cas deliverable brand` (`cas-cli/src/deliverable/`) resolves it.
- Before/after evidence: `cas deliverable capture` captures masked merge-base/head shots or passing journey goals in one bounded run; `cas deliverable pairs` selects complete verified pairs by task or commit provenance.
- Session wrap-up: `cas-cli/src/builtins/skills/finish/SKILL.md` inventories and stops the session's background tasks and registered servers, verifying none remain before handing back.
- Test value audit: `cas-cli/src/builtins/skills/cas-test-audit/` is a read-only agent procedure (buckets, detector recipes, CI-timing recipes, ledger format).

<!-- cas:project-overview
# Product paths the G6 park gate and overview freshness watch. Keep when regenerating.
domain_paths = ["crates/cas-types/src/task.rs", "crates/cas-types/src/agent.rs", "crates/cas-types/src/entry.rs"]
watch_dirs = ["cas-cli/src/cli", "cas-cli/src/mcp/tools", "cas-cli/src/builtins/skills", "crates/cas-types/src", "hub-web/src"]
-->
