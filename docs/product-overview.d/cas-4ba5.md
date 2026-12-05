## Core Concepts

- **Active-work supervisor check** - `factory.active_check_secs` (default 0, off; values under 60 run as 60) makes the progress watchdog keep one time reminder pending for the session's supervisor while locally actionable work is open, re-armed after it fires and cancelled when the last work ends or a project hold begins. A parked delivery with no completion wake gets the same check every ten minutes even when the setting is off, until its wake exists. The 45-minute stall wake and the one-time missing-wake notice are unchanged.
