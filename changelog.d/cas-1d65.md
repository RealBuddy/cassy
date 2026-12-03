### Fixed — Factory guards

- **Workers cannot reach the production database through a connection string** —
  Was: a worker could fetch a production Neon connection string with
  `neonctl connection-string` and write with `psql` or `pg_dump`, unguarded.
  Now: fetching production credentials, and naming any Neon endpoint other than
  the worker's own `db_branch_create` copy, is refused; the copy stays usable.
