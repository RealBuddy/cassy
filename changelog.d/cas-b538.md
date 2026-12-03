### Changed — Factory

- **One worker test rule everywhere** — Was: AGENTS.md, the assignment brief,
  the worker launch contract and the build-refusal hook each described a
  different local build/test policy, and the hook quietly rewrote some worker
  `cargo check`/`cargo nextest` runs. Now: they all say "Workers never build or
  run tests locally. Commit and push: branch CI builds once and runs the suite
  before merge; red CI comes back to you", and the hook refuses every worker
  cargo build or test. Park advisories for changed tests and untested crates
  now tell a worker to push and let lane CI on the exact tip prove them; only
  the supervisor's capped-runner command is still printed.
- **One tool list per role** — Was: the CLAUDE.md block, the MCP server
  instructions and the launch contract named different Cassy tools to load.
  Now: workers load task, memory, search and coordination; supervisors add
  factory, on every surface.
- **No Grep-tool advice** — Was: the search tool description and session
  context told agents to use a Grep tool they do not have. Now: they say to run
  `grep`/`rg` through Bash.

### Fixed — Factory

- **Neon stays denied to workers** — Was: configs saved before the Neon default
  froze the old Vercel-only worker deny lists, so workers could run `neonctl`.
  Now: a saved list equal to that old default reads as the current default, and
  default lists are no longer written out.
- **Supervisors see the project's database** — Was: nothing at session start
  named the recorded Neon project. Now: supervisors get "DB: Neon <project>;
  workers get copies via db_branch_create".

### Added — CLI

- **`cas integrate doctor`** — Was: nothing checked project instructions
  against Cassy's own. Now: a read-only check reports Grep-tool advice, stale
  ToolSearch lists, a conflicting worker test rule, and drifted or Neon-less
  worker deny lists, and exits non-zero on any.
