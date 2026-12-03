### Fixed — Commander

- **Supervisor build badge** — Was: every live supervisor card showed "Build unverified", because the hub runs as a user service whose PATH has no `cas` and so never found the installed build. Now: when `cas` is not on PATH, the hub uses its own absolute launch path, which is the installed binary, and a supervisor running that build reads as current.
