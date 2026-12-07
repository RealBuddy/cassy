### Changed — Worker port ranges

- **Hermetic stacks take their ports from the worker's range** — Was: a project's hermetic Playwright stack kept fixed app and emulator ports, so a second worker on the same machine waited for the first (about 10 minutes in one report). Now: the `cas-servers` and `cas-playwright-tests` skills tell projects to derive every port from `CAS_PORT_BASE` (20 ports per worker, never shared), and the Playwright config example reads it instead of fixed numbers.
