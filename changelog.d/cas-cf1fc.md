### Security — Factory

- **Workers no longer inherit the supervisor's database login** — Was: every worker launch (Claude, Codex, Grok, OpenCode; first spawn, respawn and recycle) passed the supervisor's `DATABASE_URL`, `DIRECT_URL` and `PG*` variables straight through, so one exported production URL bypassed the worker database guard and the read-only role. Now: worker launches remove those variables; a worker's database login comes only from the task's `.env.cas-db` or `.env.cas-prod-ro` file.
