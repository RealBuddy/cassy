## Core Concepts

- **No inherited worker database login** — A worker launch removes `DATABASE_URL`, `DIRECT_URL` and every `PG*` variable from the environment it inherits from the supervisor or daemon. Its only database logins are the ones Cassy hands out in its checkout: the task copy in `.env.cas-db` and the read-only production login in `.env.cas-prod-ro`. Supervisors keep their own environment.
