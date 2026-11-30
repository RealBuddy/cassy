### Fixed — QA isolation

- **Keep automatic retention out of the host during QA** — Sandboxed daemon heartbeats and maintenance no longer open or create the inherited host registry or host retention files. Non-sandboxed retention is unchanged.
