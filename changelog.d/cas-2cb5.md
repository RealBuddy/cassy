### Fixed — Release closeout

- **A shipped, closed task is no longer reported Quarantined or Reverted by mistake** — Was: release closeout flagged a closed task whose delivery is in the release as Quarantined (an old sync marker) or Reverted (a sibling's merged-in test revert), so the notice read incomplete and its GitHub issue stayed Partial (GH #2410). Now: a marker holds only a member the release would still close, and a revert inside the delivered range no longer counts against the delivery; only a revert after it does.
