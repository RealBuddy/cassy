### Fixed — Release closeout

- **A dropped fixture is not a revert** — Was: release closeout held a member as reverted when a later task deleted a file the member added, even though the member's source was still on the release (v4.56.0 held a member whose test fixtures a sibling removed while rewriting the test). Now: a deletion made in the same change that rewrites other source the member shipped counts as evolution; a delete-only change and an imported revert commit still hold the member.
- **Shelved tasks skip the repeat-review sweep** — Was: the repeated-rejection sweep sent a whole-flow review notice for an open, unassigned task shelved weeks earlier. Now: such a task is skipped until someone starts it.
