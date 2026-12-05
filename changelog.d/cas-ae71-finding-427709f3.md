### Fixed — CI

- **Test-shape flags JavaScript prose assertions that repeat a fixture literal** — An unrelated error assertion could pass when its expected text appeared earlier as a controller input. Tests that check payload preservation can reuse the value they passed in.
