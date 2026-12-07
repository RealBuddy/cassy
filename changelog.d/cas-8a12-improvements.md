### Fixed — Factory

- **A recycle held by a live build now reports once when the build never ends** — Was: a recycle that met a worker's own still-running build waited with no deadline, so a stuck build left the request pending and silent forever. Now: that wait uses the same 10-minute hold as a pending close; a build still running after it fails the request with one message to the supervisor and is left running.
