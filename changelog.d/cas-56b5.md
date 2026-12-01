### Fixed — Pre-merge review

- **An epic's no-code report gets the same pre-merge review as a task's** — Was: merging an epic branch skipped pre-merge verification outright, so an epic whose deliverable is a no-code report could merge with no independent review of that report. Now: the report gate applies to epics too; a covered epic report holds the merge on a review dispatch bound to the exact report, and it merges only on an approved verdict that matches it. Epics that are not reports are unchanged.
