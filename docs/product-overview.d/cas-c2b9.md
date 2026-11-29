## Core Concepts

- **A red-CI override is bounded by the target tip** — A supervisor can still override red lane CI with a reason, but only when every test failing on the delivery is also failing in the CI of the target branch tip (a trunk tip's full-validation run, an epic tip's lane run). A test that is green there failed because of the delivery; the refusal names it and no merge is attempted. A red with no named test, such as an infra or build failure, stays with the supervisor's reason.
