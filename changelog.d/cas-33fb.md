### Fixed — Factory

- **Parked-delivery CI notices follow the live delivery** — A CI watch armed for a delivery tip that a re-park or reopen has replaced now ends instead of firing a stale notice, and manual reminders for that commit keep working. A CI lookup refused by GitHub's rate limit or Cassy's backoff is reported as throttled rather than as missing CI, and a park notice that waited in the outbox carries the waiting stage and its cause.
