### Fixed — CLI

- **Explicit local store selection** — `--store here` now refuses when the working directory has no Cassy store instead of writing project identity or configuration to the inherited `CAS_ROOT` store.
