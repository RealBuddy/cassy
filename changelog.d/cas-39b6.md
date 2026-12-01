### Fixed — CI

- **CAS_ROOT CLI test ignores host build pressure** — The named-check fixture uses the existing build-guard override, so a busy runner cannot fail the store-routing assertion. The test first forces memory admission to refuse, then verifies the same check succeeds with host admission isolated.
