---
name: session-learn
description: Use when asked to extract or save session learnings; classifies the session into concept, entity, correction, pattern, idea, decision, and gap drafts, then hands each accepted draft to cas-memory-management.
metadata:
  managed_by: cas
---

# session-learn — 7-signal session classifier

This skill is adapted from `third-brain-v5-skills/skills/session-learn` (MIT). The third-brain version writes to a wiki tree. This version writes to Cassy memory through `memory action=remember`, so findings go through Cassy's dedup, embedding and recall.

## When to use

- **Manual:** the user asks to "extract this session", "save what we learned" or "extract knowledge". Skip sessions with fewer than 5 tool calls unless the user explicitly asks anyway.

## The 7 signals

A signal is the memory's *epistemic role*; `entry_type` is how Cassy recalls it. The mapping above is the default. Override it when a finding clearly fits another type, and say why in `notes`.

## Procedure (manual)

1. **Collect candidates.** Read the session and list findings that are project-, user- or session-specific. General programming advice is not a memory.
2. **Dedupe.** For each candidate, run `search action=search query="<the finding>"`. If a near-duplicate exists, do not draft it again; note the existing memory's ID in `dedup_hits`. A duplicate of a pattern or correction means the lesson did not stick: propose a cause-removing fix (a default or auto-fix, then a seconds-long preflight, then a gate row) as a task instead of another memory.
3. **Draft.** One signal per draft. Fill every field of the schema below and give an honest `confidence`. Tag a lesson about an operation `operation:<release-cut|spawn|report|epic-close>` so starting that operation surfaces it.
4. **Preview.** Show the drafts to the user and drop the ones they reject.

**Done when** every accepted draft is stored or deliberately skipped, and you have told the user which memory IDs were created.

## See also

- `cas-memory-management` — how memories are stored, recalled and pruned.
