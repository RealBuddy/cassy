### Fixed — Factory

- **Release task claims when workers stop** — Confirmed worker shutdown releases the retired worker's Cloud task claims alongside its local leases, so another machine can take over without waiting for expiry. A successor's claim stays intact.
