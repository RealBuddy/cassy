### Added — Fixy

- **Fixy tickets assigned to you become Cassy tasks** — `cas fixy connect` checks your Fixy API key and saves it as a private secret once for every project, `cas fixy workspaces` lists the workspaces and projects it can reach, and `cas fixy sync` creates or updates a task per assigned ticket with its title, description, status and due date. Projects map to the Fixy project of the same name unless `fixy.project` says otherwise; repeat syncs fetch only recent changes, and tickets unassigned or deleted in Fixy are reported without deleting their tasks.
