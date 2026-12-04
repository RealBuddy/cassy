## Primary Journeys

- **Tool manifest** — `cas tools init` seeds `.cas/tools.toml`, the one place that says what each tool in the project is for, how far the supervisor, workers, verifiers and the operator's own session may use it (none, read, copy or write), its paved command and how it is reached. It reads `.mcp.json`, the Codex config, `proxy.toml`, the `[factory]` worker deny lists and the `cas integrate` outputs, keeps entries already in the file as written, and lists every place those sources contradict each other. It changes no enforcement.
