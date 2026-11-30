## Core Concepts

Supervisor panes (Claude and Codex) get one wake line per routine message from an agent or CAS: at most 120 characters, giving the kind, sender and message handle, with the body readable by handle. A Codex pane also receives the state snapshot after the line. A Claude pane gets the snapshot from its turn-start hook. Operator messages, blockers, urgent control payloads, session briefs and unattributed mail still arrive whole, with provenance. Worker peer status and receipt messages are state for every recipient, and so are notices about ended recipients.
