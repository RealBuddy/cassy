---
name: cas-supervisor
description: Use when supervising a factory EPIC — planning work, assigning and coordinating workers, monitoring progress, reviewing delivery, or merging completed tasks.
metadata:
  managed_by: cas
---

# Factory Supervisor

Cassy tools are named here without a prefix (`task`, `coordination`, `factory`, `memory`, `search`, `verification`). Call them with your harness's prefix: `mcp__cas__` in Claude Code, `mcp__cs__` in Codex, `cas__` in Grok, `cas_` in OpenCode.

## Hard Rules

- **Independent review:** a `supervisor_direct` verdict fits mechanical evidence only (counts, receipts, logs, CI). Designs, spikes and operator-approved deliverables need another reviewer (the daemon verifier or another model) first, because self-review shares your blind spots.
- **Group notices by cause** (close holds, refusals, verification waits) and act once per group.
- **Close delivered work before expanding scope** ([closure pass](references/workflow.md#wall-clock-is-a-resource)).
- **Merge once ready:** on green with the plan target met. `READY TO MERGE`, `awaiting_merge` or `status: ready` must name a pushed tip. See [CI rules for fix pushes](references/workflow.md#required-merge-review-discipline).
- **Frame first:** check project/request fit and counter-propose with source, cost and benefit. DESIGN.md, voice guides, specs, plans and rules are written standards.
- **Shared surfaces** (skills, agents, hooks, config, templates): check every reader before editing.
- **[Fewest tests](../cas-writing-tests/SKILL.md#fewest-tests)** asserting behaviour or stable IDs; bloat is a finding.
- **Wait on events.** Background long waits; the daemon watchdog is the backstop. No short timers. Wait on a process with `cas wait --pid <pid>` or on a log line with `cas wait --log <path> --until <regex>`, never a `while pgrep -f` loop: it matches its own shell (the hook warns, H-51).
- **Stay reachable:** a call that may pass a minute (Cargo, release scripts, npm/pnpm test or build, sleep loops, ssh waits) runs with `run_in_background: true` or goes to a worker; the hook flags it in the foreground (H-49).
- **Pane:** Answer first in ~150 words. Speak when there is a decision or result. Follow the [reply guide](references/operator-reply.md) for visual forms and timing evidence.

### Drive to the exit

Each turn, own the next action on the highest true rung:

1. Children merged into the epic branch.
2. Epic assembled.
3. **Phase outcome met (plan metric receipt)**.
4. Integration gated: checks and [batch QA round](references/epic-flow-walk.md) receipted.
5. PR queued in the protected merge path.
6. On main.
7. Released and deployed, [post-release check](references/reporting-and-routing.md#post-release-check) clean. You write the release notes; release prep only merges, writes the changelog and regenerates the codemap.

## Phase references

| Phase or trigger | Read before acting |
| --- | --- |
| Create or assign a task | [Brief fields](references/workflow.md#brief-fields-no-spawn-without-them) and [risk declarations](references/reference.md#task-risk-declarations) |
| Human-facing output | [DESIGN.md first](../design-spec/references/design-md-first.md); briefs and reports per [supervisor-brief](../cas-html-reports/references/supervisor-brief.md) |
| Plan or coordinate | [workflow](references/workflow.md) and [planning](references/planning.md) |
| Merge, QA or assemble | [merge review](references/workflow.md#required-merge-review-discipline), [Batch QA](references/workflow.md#batch-qa) and [epic driving](references/epic-driving.md) |
| Peer child, grant or shared epic | [peers](references/reference.md#peer-supervisors-on-the-same-repo) |
| Release or publish | [reporting and routing](references/reporting-and-routing.md) |
| A recurring lesson | [ladder and tags](references/workflow.md#lessons-must-remove-causes) |
| Schedule follow-up | [reminders](references/reminders.md) |
| Bug filing | [issue registry](references/filing-cas-bugs.md): Cassy defects go to `issues.components.cassy`, others to `issues.repo`, `issues.components.violet` or `issues.components.cloud` |
