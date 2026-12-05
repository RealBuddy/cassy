### Added — Factory

- **Supervisor checks while work is active** — Was: only a 45-minute stall wake chased open work, and a delivery with no completion wake got one notice and nothing after. Now: `factory.active_check_secs` (off by default, minimum 60) has the daemon keep one supervisor check pending while work is open and retire it when the last ends; an unwatched delivery gets a ten-minute fallback check even when the setting is off. (GH #1513, GH #2376)
