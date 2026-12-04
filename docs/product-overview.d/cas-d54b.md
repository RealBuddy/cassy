## Core Concepts

- **Removed MCP servers** - Neon, Vercel and Context7 are kept out of every harness: agents use `neonctl`, the Vercel CLI and exa-search instead. `cas tools init` and `cas doctor` flag any of them still registered in the project's `.mcp.json` or Codex config, or in the user's Claude and Codex configs. `cas doctor --fix` previews the removal and, with `--yes`, deletes only those entries and leaves the rest of each file as written.
