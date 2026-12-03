### Security — Factory guards

- **Workers read production through a read-only login** — Was: a worker had no
  way to read production data, and the hook that kept it away parsed shell
  commands (xargs, sourced files, variables, quoting), so each review round
  found another bypass. Now: the supervisor's sweep creates one Postgres role
  per production branch with the operator's Neon credential (SELECT only,
  `default_transaction_read_only` on, no CREATE, no ownership), stores its
  login under `.cas/db-readonly.json`, and every worker's task start writes it
  to a git-excluded `.env.cas-prod-ro` and prints the one command that uses it
  (`. .env.cas-prod-ro && psql "$CAS_PROD_RO_URL"`). A worker that starts
  before the login exists is told it is being prepared and to start the task
  again in a minute, with no supervisor request. Postgres refuses writes and
  DDL on that role, so the hook now only checks that a production connection
  uses it: the owner URL and a `?user=` override are refused with that command
  named. Workers still hold no owner role and no `NEON_API_KEY`.
- **Smaller worker database hook** — Was: rules for xargs, unresolved targets,
  variable binders, sourced files and copy-ownership sat beside the new check.
  Now: they are deleted. Residual: an owner URL a worker finds in a repo file and
  passes through a variable is no longer refused by the hook, so the
  protection for it is that workers are never handed an owner credential. The
  read-only role can still call functions that `PUBLIC` may execute, and on
  Postgres 14 a public-schema `CREATE` makes provisioning fail closed.
