### Fixed — CI

- **Rust validation for embedded documentation** — CI still skips Rust for ordinary documentation edits, but changes to docs consumed by Rust macros or build scripts now trigger a build and tests.
