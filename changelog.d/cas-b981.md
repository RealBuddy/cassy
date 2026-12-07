### Fixed — Factory

- **Production QA walks survive unrelated main commits** — A Commander walk still covers the same delivery when a new merge candidate carries the same rendered assets and rendered paths. When the assets change, the merge refusal names the bundle hash the new walk needs.
