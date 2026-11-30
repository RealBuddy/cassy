### Fixed — Factory

- **Release workers can publish the release branch** — Was: the worker commit
  and push guards refused a release worker on `release/v<version>`, so the
  supervisor redid the cut by hand. Now: the worker whose task is labelled
  `release-cut` may commit and push exactly the branch `scripts/release.sh`
  computed; every other worker and release branch stays refused.
