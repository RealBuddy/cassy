### Changed — CI

- **Factory deliveries run main's pipeline before they merge** — Was: a factory
  push ran a slim lane (fast rows, impact-selected tests on lane runners that
  are now offline), so a stale test first failed on main and cost a full lap.
  Now: lane.yml calls ci.yml, so a factory push builds the suite archive once
  on the soundwave heavy slot (hosted takeover when it is busy or offline),
  runs the hosted shards and journeys, then the Fast Validation fan-in. A
  newer push cancels the branch's older run. A main push keeps the slot: it
  ignores factory holders and the factory build yields to a waiting main build.
  A green factory run publishes the exact-tree receipt, so main skips Fast
  Validation for an identical merged tree. The `CAS_LANE_SLIM` variable no
  longer does anything. A red-CI merge refusal now names the failing job
  beside its run link.

<!-- ci-jobs-removed: ci-diff -->
<!-- ci-jobs-removed: docs-lint -->
<!-- ci-jobs-removed: scoped-validation-fast -->
<!-- ci-jobs-removed: scoped-validation -->
<!-- ci-jobs-removed: lane-impact -->
<!-- ci-jobs-removed: lane-impact-overrun -->
<!-- ci-jobs-removed: lane-impact-tests -->
<!-- ci-jobs-removed: lane-journeys -->
