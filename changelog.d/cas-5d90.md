### Fixed — Fixy

- **Attachment downloads preserve local files** — Was: downloads silently overwrote an existing destination. Now: they refuse unless you pass `--force`.
- **Retry an unreadable create response without a duplicate ticket** — Was: an unreadable create response discarded recovery information. Now: repeating the create first looks for and links the ticket Fixy already made.
