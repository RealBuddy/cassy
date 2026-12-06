### Fixed — Factory

- **Replacement workers can reuse a stopped worker’s build slot** — A stale process-group record no longer blocks slot handoff when the operating system confirms the group is gone. Live slot use still blocks handoff.
