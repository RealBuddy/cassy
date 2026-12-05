### Fixed — CI

- **Test-shape distinguishes JavaScript machine state from prose** — Assertions on `data-*` state and caller payloads reused by reference can check behavior while generated text remains subject to prose checks. (GH #1679)
