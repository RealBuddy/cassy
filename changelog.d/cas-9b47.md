### Tests — CI

- **Pushes and releases run only affected tests; full suite weekly** — Was: every main push and queue entry built and ran the whole workspace test suite, and a cold cache pushed it past the time limit. Now: each push compiles every test target but builds and runs only the tests its change affects. A release version bump selects nothing extra, and an undecided selection still runs the full suite. The full suite runs weekly and on manual dispatch, gates nothing, and opens or updates one issue when it fails.
