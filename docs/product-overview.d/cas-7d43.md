## Core Concepts

- **Managed chrome-devtools** — `cas tools init` registers chrome-devtools for every project, headless and isolated (`npx -y chrome-devtools-mcp@latest --headless --isolated`), in the project's proxy file or the machine file when the project has none. It replaces a registration that cannot run or that attaches to a live profile (`--autoConnect`, a user-data dir) and seeds the tool with workers and verifiers on read access. `cas doctor` starts it with a 30-second limit and names the fix when Node/npx or Chrome is missing.
