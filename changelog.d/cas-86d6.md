### Fixed — GitHub backoff

- **A held GitHub call names what armed the backoff** — Was: a call refused during the backoff said only that a rate-limit response had happened on this machine, so a refusal that kept reappearing could not be told apart from another process re-arming it. Now: the refusal names the limit (core, GraphQL or secondary), the call class and caller that GitHub answered, and how long ago; held calls never reach GitHub and never extend the deadline.
