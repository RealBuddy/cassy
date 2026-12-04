### Added — Factory

- **A tool card at session start** — Was: supervisors and workers started
  without a short list of the tools they can call, so sessions guessed names
  (`bash`, `Grep`), re-ran `ToolSearch`, searched the web outside `exa-search`
  and asked for tests they may not run. Now: supervisors and workers each get
  their own card of at most 600 characters in Claude Code, Codex and Grok. It
  lists the role's Cassy tools under the harness's own prefix, the worker test
  rule, `exa-search` when it is installed, `Bash` and the `ToolSearch` reminder
  on Claude Code, and the recorded Neon database with its branch-copy path. It
  never names a tool the role cannot call, and it carries the supervisor's DB
  line from before.
