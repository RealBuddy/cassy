---
name: cas-memory-management
description: Use when facts, preferences, learnings, decisions, or context should persist beyond the current session.
metadata:
  managed_by: cas
---

# Cassy Memory Management

Cassy stores durable memory entries in its SQLite-backed entry store. Use the
`memory` tool for entry lifecycle operations, and use
`search` when you need to find a memory by topic. Store useful
project facts proactively, especially after a non-trivial diagnosis or design
decision.

## Lessons That Must Stick

recall. Prefer removing the cause: a default or auto-fix, then a seconds-long
preflight, then a gate row; a memory is the last rung. Name the rung the
lesson reached in its body. A lesson that recurs after two entries needs a
P0/P1 task that removes the cause.

## Choosing Memory vs Other Records

Use a memory for an enduring fact, preference, lesson, or local constraint;
tasks, knowledge pages, and specs cover the rest. The decision table and the
`update` / `archive` / `unarchive` / validity-window lifecycle live in
[lifecycle-and-storage.md](references/lifecycle-and-storage.md).
