### Fixed — Factory daemon

- **A commit GitHub does not have is asked about once, not every pass** — Was: a parked candidate commit that was never pushed drew a 422 "No commit found" from GitHub on every merge-alert and idle-relay pass, 56 core calls an hour. Now: that answer is kept for three minutes, as long as an unfinished check list, and a different commit, a merge-admission read or any other failure still asks GitHub.
