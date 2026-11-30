## Core Concepts

### Factory build routing

A spawn is routed to a peer only while that peer's heartbeat and capacity sample are fresh. When a task already routed to a peer is spawned again and that peer is no longer live, an unclaimed task releases the route and staffs locally; a staffed or parked task is refused with the peer's name and the age of its last presence.
