## Core Concepts

If a shell lookup leaves an artifact write target unresolved, the factory workspace guard can suggest a literal assignment for the current task’s artifact directory. Retry with that assignment instead of the lookup; filesystem containment still applies.
