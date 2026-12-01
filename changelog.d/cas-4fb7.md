### Fixed — Factory

- **A slow origin no longer fails worker spawn** — Was: one fetch that took over 10 s (a NAS waking idle disks) refused the spawn and called the remote unreachable. Now: a timed-out spawn-base fetch is retried once with a longer wait, and a remote that still times out is reported as slow rather than down. `CAS_SPAWN_FETCH_TIMEOUT_SECS` raises the first wait.
