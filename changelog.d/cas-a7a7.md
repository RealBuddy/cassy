### Fixed — Factory

- **An expired review that asked a question is recovered on retry** — Was: when a verifier asked the supervisor a question and exited, its claim expired and every merge retry was refused with "finish this exact verdict", while the expiry notice said "no verdict". Now: the retry reclaims the expired claim from any live identity of the owner's factory session and restarts the daemon-owned verifier on the same dispatch, and the notices name the direct answer that also works.
