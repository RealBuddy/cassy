### Fixed — Factory

- **Older supervisor handoff receipts survive a compacted startup** — Was: when SessionStart was over budget, the one-line pointers to earlier unread handoff receipts were dropped with the row bodies, so an older handoff disappeared. Now: those pointers stay in the compact summary.
