### Fixed — Factory

- **A leaked worker-name reservation no longer blocks `cas factory reexec`** — Was: a crashed worker's cleanup reservation that no job carried showed as `occurrence=untracked elapsed=unknown` and refused every reexec until the whole factory was restarted, which also killed the live supervisor. Now: reexec releases reservations with no job behind them and proceeds; live cleanups still block and are named. A spawn refused for a daemon/provisioner build mismatch now prints the exact `cas factory reexec --session <name>` command with the real session name.
