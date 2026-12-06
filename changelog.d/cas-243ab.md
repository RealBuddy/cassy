### Added — Tooling

- **A lint that checks every identifier the docs and injected text name** — Was: a backticked path, `cas` subcommand, MCP tool action or parameter, config key or gate code in an agent-facing doc or injected string could go stale unnoticed; an audit found 294 such claims. Now: the `doc-identifiers` fast release row (`scripts/check-doc-identifiers.py`) fails when any of them stops resolving against the clap command tree (`scripts/cli-command-surface.json`, kept honest by a snapshot test), the MCP tool schema, the config registry or the gate registry, and a fixture doc naming a nonexistent command, action, key, gate code and path proves it fails.

### Fixed — Docs

- **Stale claims in docs and injected text corrected or deleted** — Was: session-start text, hook fallback guidance, the README, the self-hosted runner pilot, the Slack rubric and runbook, the factory notes and the docs-upkeep page named commands, tools, files, crate counts and release triggers that no longer exist. Now: each names what the code resolves, and the lint holds that line.

### Fixed — Tooling

- **CI impact summary counts every receipt role** — Was: `ci-test-impact.py summarize` silently dropped `selected` receipts. Now: it reports every role it is given.
