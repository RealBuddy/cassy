### Fixed — Factory

- **Pre-merge verifier waits for the tip's lane CI** — Was: a delivery merged while its lane CI was still running started the verifier at once, which returned a supervisor call for missing test results and made the supervisor wait for CI and record the verdict by hand. Now: while the exact tip's lane CI is running the merge is refused as CI pending, no verifier or 10-minute deadline starts, and the existing CI retry re-attempts the merge when the run finishes, so the verifier reads the PASS and FAIL lines itself. Red CI and tips with no lane CI behave as before.
