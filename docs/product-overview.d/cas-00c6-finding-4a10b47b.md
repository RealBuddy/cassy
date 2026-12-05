## Core Concepts

- **Supervisor delivery watchdog** - A supervisor reply retires only the request it answers: the row named by `in_reply_to`, else the worker's newest open request. Messages to the supervisor by name are watched like those sent to `supervisor`; after the bounded nudges, a supervisor whose own transcript records no turn since delivery gets one restart request, which the daemon carries out only while the supervisor is idle with an empty composer.
