## Core Concepts

### Factory build routing

A spawn is routed to a peer only while that peer's heartbeat and capacity sample are fresh and it has a free builder slot. If no builder is available, a refusal names a stale peer and the age of its last presence when the directory still lists that peer. When a task already routed to a peer is spawned again and that peer is no longer live, an unclaimed task releases the route and staffs locally; a staffed or parked task is refused with the peer's name and the age of its last presence.
