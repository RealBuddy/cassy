### Fixed — Factory

- **Displaced heavy-slot CI job no longer cancels a green lane** — When GitHub cancels only a lane run's pending heavy-slot archive job and every other check passes, the delivery wake reports success and the armed merge lands without a rerun. A cancelled required check still waits for a rerun.
