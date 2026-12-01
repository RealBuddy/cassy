## Core Concepts

CI jobs run on GitHub-hosted runners by default: the factory lane (classification, scoped validation, impact build and test shards) and the merge queue's suite archive build use `ubuntu-latest`. Soundwave's self-hosted runners (`cas-lane-light` for lanes, `cas-ci-32core` for the queue archive) are a manual last resort, used only while the repository variable `CI_RUNNER_ROUTE` is `local`. Mac-only jobs keep their own routing.
