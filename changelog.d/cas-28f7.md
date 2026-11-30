### Changed — Releases

- **Deliver directly to main** — Deliveries keep lane CI and pre-merge verification and land through the merge queue. Release preparation starts from green main and queues a version-bump PR. Train creation, freezes, successors, auto-cut and train-only gates are removed; supervisors can migrate existing train children once.
