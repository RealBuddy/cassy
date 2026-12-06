### Fixed — Release gate

- **The installer reads the whole release receipt** — Was: the Scoped Validation journey-catalog row installs the released cas, and its receipt reader stopped at the first match. On a loaded runner (pipe closed, SIGPIPE ignored) the stage feeding it failed, so a valid receipt was reported as "no valid SHA-256" and every journey-touching lane went red intermittently. Now: no stage of the receipt reader stops early, so a valid receipt always yields its asset digest; a fixture replays an oversized receipt with the selected asset first.

<!-- ci-jobs-removed: probe -->
