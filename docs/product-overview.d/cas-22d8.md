## Core Concepts

Account login answers are observed once per account folder per process: spawns that overlap share one `auth status` check, a definite answer is reused for 30 seconds, and a check that timed out is never reused. Spawn receipts and refusals list each account once and carry the login answer time (for a login exclusion) or the usage snapshot time (for a recommendation or quota exclusion) with its age.
