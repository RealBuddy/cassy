## Core Concepts

### Factory build routing

A build task overflows to a peer only when that peer's newest Cloud pull is later than Cloud's acceptance of the task, so the peer can read it. When a routed task is still open and unassigned at the 15-minute route lifetime, the factory daemon retires the ask and re-routes it, or queues a local worker when a slot is free. A peer that cannot staff a routed task (missing from its store, a failed spawn request or a failed worker provision) sends a typed refusal back instead of a chat reply; the sender's daemon settles it the same way. Local staffing keeps the routed worker recipe (harness, model, effort or lane).
