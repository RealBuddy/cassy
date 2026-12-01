### Fixed — Worker sandbox

- **QA walks can serve and reach the build under test** — Was: a macOS Claude worker on a live QA task could not bind a loopback port, so `cas hub serve` and a local build failed with "Operation not permitted" and the supervisor had to run the live steps. Now: a worker holding a task labelled `qa`, `qa-pass` or `qa-walk` gets loopback binding in its sandbox, and its next task relaunches without it. Account homes stay read-only; a second harness keeps its state under the task's artifact directory.
