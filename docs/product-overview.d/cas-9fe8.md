## Core Concepts

- **Role and tool guards** - PreToolUse refuses `TodoWrite` and `EnterPlanMode` in a Cassy project (H-52), a supervisor's edit of a project source file (H-53), a registered worker's edit before it starts a task (H-54), a worker's `task-verifier` spawn (H-55) and any agent spawn inside a maintenance job (H-56). Each refusal names the call to make next. The `journey-catalog` lane row fails a `factory/` lane that edits `docs/PRODUCT_OVERVIEW.md` or `.claude/CODEMAP.md` (C-42); release prep regenerates both.
