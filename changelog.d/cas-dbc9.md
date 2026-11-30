### Fixed — Transferred task delivery branch

- **A transferred task binds the new worker's branch at park** — When the new worker merges the previous worker's branch into a fresh branch and then parks, Cassy verifies that the new branch contains every previous tip. It records the new branch and pushed commit without a manual rebind (GH #1437, GH #2312).
