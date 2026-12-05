## Core Concepts

- **Calm updates in Commander** - while `cas update` reloads a machine's supervisors, their cards read "Updating to <version>" instead of "Build unverified", the project's blocked count stays neutral, and the card returns to its loaded version once the new MCP registers. The update reloads each running supervisor's factory daemon right after its own store migrates, ahead of project discovery.
