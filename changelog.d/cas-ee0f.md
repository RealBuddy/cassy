### Fixed — Factory

- **A new supervisor starts from the latest exit, not an older one** — When several earlier supervisors left handoff receipts, the successor's startup message showed the oldest. It now shows the newest predecessor's exit state in full and lists each earlier unread receipt by path. (GH #2519)
