### Added — Tools

- **`cas tools init` registers chrome-devtools for every project** — Was: the
  project proxy file held a chrome-devtools entry that could not run (its
  command was `--help`), and nothing flagged it beyond a doctor warning, so no
  agent had performance traces, Core Web Vitals or deep network and console
  inspection. Now: `cas tools init` writes a working
  `npx -y chrome-devtools-mcp@latest --headless --isolated --no-usage-statistics --no-performance-crux` server and its
  routes into the project's proxy file (or the machine file when the project has
  none), replaces an entry that cannot run, that turns headless or isolation off
  (`--no-headless`, `--isolated=false`, a later `--headless=false`) or that
  carries `--autoConnect` or a user-data dir, and seeds it in `.cas/tools.toml` with workers and verifiers
  on read access. `cas doctor` starts it headless with a 30-second limit and
  names the fix when Node/npx or Chrome is missing. The Playwright debug and QA
  skills say when to reach for it and how to attach it and Playwright to one
  headless Chrome.
