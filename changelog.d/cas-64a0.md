### Changed — Factory

- **Production browser walk is named while review runs** — Was: when a delivery's candidate was prepared in the background, the production batch QA walk requirement it would need at merge was dropped, so the walk was staffed only after review approved and the merge was refused. Now: finishing that preparation sends the supervisor a notice with the candidate SHA, the sweep flags and the journeys to walk, so the walk runs in parallel with review.
