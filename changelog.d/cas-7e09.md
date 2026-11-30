### Fixed — Factory

- **Completed cleanups no longer block daemon reexec** — Reexec applies finished shutdown and crash cleanups before checking reservations. Live jobs still block and the refusal names their occurrences where known.
