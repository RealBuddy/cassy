### Changed — CI

- **Merge-queue suite archive builds on the warm heavy slots** — Was: the queue's suite archive compiled on a GitHub-hosted runner in 8–15 minutes, and a lost hosted runner held the entry for up to 50 minutes. Now: with `CASSY_MERGE_QUEUE_SELF_HOSTED=enabled`, a soundwave heavy slot builds it in about 3–4 minutes from its warm target directory. The hosted job adopts that archive, or builds it itself when the slot is not picked up within 5 minutes or not done within 10. An offline slot never holds the required check.

<!-- ci-steps-moved: ci.yml:fast-validation-suite-build -->
