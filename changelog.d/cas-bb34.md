### Fixed — Factory

- **Worker retirement waits for close completion** — Parked workers shut down once after their close outcome is recorded. Pending closes stay silent, and a failed retirement reports once instead of retrying every second.
