### Fixed — MCP

- **MCP starts without `ps` on Linux and macOS** — `cas serve` verifies its private backend's owning front using OS process information, so a sandbox blocking `ps` no longer prevents startup.
