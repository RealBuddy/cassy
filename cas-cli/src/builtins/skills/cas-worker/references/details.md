# Details — Evidence, Sync and Resume

Read for a report/evidence task, a requested sync or a context-resume handoff.
Use `cas-search` for exploratory retrieval and `rg` for exact code matches.

## Read-only evidence

Use task/search/coordination records, `.cas/logs`, Git and exported artifacts
first. If insufficient, note the missing evidence, then snapshot the store with
`sqlite3 <db> ".backup <path>"` into the configured task artifacts directory,
not RAM-backed temporary storage. For live inspection use a read-only URI such
as `file:/abs/path/to/.cas/cas.db?mode=ro`. Workers never edit the shared database.

## Credentials and routing

To read production data, do not ask: in a project with a production Neon branch,
task start gives the line `. <worktree>/.env.cas-prod-ro && psql "$CAS_PROD_RO_URL"`.
That login is a read-only Postgres role, so Postgres refuses every write; owner
URLs, `neonctl` credentials and `NEON_API_KEY` stay refused. Use it for SELECT
only and never print or commit it.

## Batch QA

In qa.mode=batch (the default) the release's batch QA round at the frozen tip
is the only journey walk. A rendered delivery still needs a strict visual sweep
and a PASS or FAIL ledger row citing its changed-state screenshot at park.
