### Fixed — Commander

- **Supervisors settle faster after an install** — Was: each running supervisor waited for the host-wide project discovery and every earlier project's refresh before its factory daemon reloaded, so cards sat at "Build unverified" for minutes. Now: the update migrates each running session's own store and reloads it first, and the project sweep reuses that work.
- **Cards say "Updating to <version>" during an install** — Was: supervisors still on the old build read "Build unverified" and the project's blocked count turned red while an install ran. Now: the card reads "Updating to <version>", the blocked count stays neutral, and both clear on their own when the new MCP registers. "Build unverified" appears only when no update is running.
