### Fixed — Cassy

- **Reload Cassy detects an older MCP front** — Was: after a backend hot update, Reload Cassy could report “Already current” while the front still ran the previous version. Now: the loaded badge names both versions when they differ, and Reload Cassy no longer skips the reconnect.
