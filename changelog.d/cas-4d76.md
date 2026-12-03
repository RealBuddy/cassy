### Changed — CI

- **A main push compiles cas once, on a warm machine** — Was: every push to
  main compiled the cas crate about six times in parallel (suite archive,
  preflight, doctests, Clippy, macOS Check, Test Compile Guard), each from a
  cold incremental-off cache. Now: the suite archive is the one compile, on one
  soundwave heavy slot with a kept target directory and incremental builds,
  one build at a time. A push never waits on the slot: while another run holds
  it, the push builds hosted at once, and an offline slot hands over within 15
  seconds. Doctests, Clippy and macOS Check (no unique
  catches) are deleted; preflight and the CI-tier script suites are advisory;
  the release gate runs doctests and the script suites itself.

<!-- ci-jobs-removed: ci.yml:fast-validation-docs, ci.yml:clippy, ci.yml:macos-check, ci.yml:fast-validation-suite-cache, ci.yml:fail-fast-docs, ci.yml:fail-fast-preflight, full-validation.yml:suite-archive-heavy -->
<!-- ci-steps-moved: ci.yml:fast-validation-suite-cache, full-validation.yml:suite-archive-heavy -->
