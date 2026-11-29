## Core Concepts

- **Release prep gets its binary from a candidate** — A worker preparing a release at the train tip requests a candidate at that full SHA with `factory action=candidate_request`, checks the reported revision and runs `cas update --sync` from it; a supervisor supplies `cas qa candidate build` output when the daemon cannot build. A worker's refused `cargo build`, `install` or `run` names this route, and its other Rust build limits are unchanged.
