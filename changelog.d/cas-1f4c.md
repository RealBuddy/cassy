### Fixed — Releases

- **Keep unlanded trains open** — Train retirement fetches origin/main and each train branch before checking for unlanded commits. Trains with unlanded commits report the commit count and child task IDs. A train whose check fails stays open with an error, and release-train configuration stays enabled until all open trains retire.
