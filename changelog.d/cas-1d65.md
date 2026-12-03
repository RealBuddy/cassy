### Security — Factory guards

- **Workers cannot reach the production database** — Was: a worker could fetch
  a production Neon connection string with `neonctl connection-string` and write
  with `psql` or `pg_dump`, unguarded. Now: fetching production credentials is
  refused, and so is a database client aimed at any Neon endpoint other than
  the worker's own `db_branch_create` copy, however quoted, or at a target the
  hook cannot resolve; the copy, sourced from `.env.cas-db`, stays usable.
