### Fixed — Artifacts

- **Publishing with a proof note keeps the note when Cloud has no copy of the task** — Was: `artifact publish` with notes on a host-only or no-code task that Cloud answers `task_not_found` returned an invalid-params error and dropped the proof note. Now: the log stays local-only, the note is saved on the task marked local-only, and the response reports it as local-only. Every other uncommitted outcome still refuses the note.
