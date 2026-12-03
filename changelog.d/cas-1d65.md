### Security — Factory guards

- **Workers cannot reach the production database** — Was: a worker could fetch
  a production Neon connection string with `neonctl connection-string` and write
  with `psql` or `pg_dump`, unguarded. Now: fetching production credentials is
  refused, and so is any PostgreSQL client aimed at a Neon endpoint other than
  the copy the supervisor's ledger records for the worker's worktree, however
  quoted or encoded, or at a target the hook cannot resolve (xargs, other
  sourced files, `read`/`export`). The copy, used directly or through its
  unedited `.env.cas-db`, stays usable.
