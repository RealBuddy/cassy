## Core Concepts

Factory supervisors record the launch brief they start with. An in-place Cassy
update compares it with the installed brief and schedules a restart only when
it changed. The supervisor waits for a clean, idle boundary, resumes its
handoff, and leaves existing workers, tasks, and leases in place. A supervisor
launched before digest support keeps running until its next normal restart.
