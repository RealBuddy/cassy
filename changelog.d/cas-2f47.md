### Fixed — Factory

- **Retry transient CI downloads** — CI retries failed downloads before giving up. If a transport failure still ejects a merge-queue entry and no tests failed, Cassy requeues the commit once before notifying the supervisor on a repeat failure.
