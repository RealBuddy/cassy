## Core Concepts

Supervisor recovery notices go to the supervisor that owns the delivery's train, never to a peer's, and are retired once their task closes or their review dispatch is superseded. An armed CI merge retry outlives a supervisor restart or auto-clear: the live same-name supervisor of the factory runs it, and a stop notice is sent only when no such supervisor is live.
