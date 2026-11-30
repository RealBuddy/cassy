### Fixed — Factory

- **Queued worker checks reject checkout changes** — The capped runner refuses changed checkouts before starting Cargo and does not attribute outcomes from a changed checkout to the submitted commit.
