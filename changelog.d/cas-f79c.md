### Changed — CI

- **Reuse proven PR checks after a fix push** — On scoped pull requests, Commander web and Slack bridge can reuse a trusted pass when their declared inputs match. Merge admission still requires the selected checks on the current run.
