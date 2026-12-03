## Core Concepts

### Read-only production login for workers

In a project with a production Neon branch, the supervisor's sweep creates one read-only Postgres role per Cassy root (`cas_readonly_<tag>`: SELECT only, writes refused by Postgres) with the operator's Neon credential. Each worker's task start writes that login to a git-excluded `.env.cas-prod-ro` in its checkout and names the command, `. .env.cas-prod-ro && psql "$CAS_PROD_RO_URL"`. The worker database hook allows a client to reach a production endpoint only on that role; owner URLs and `neonctl` credentials stay refused, and workers never hold the owner role or `NEON_API_KEY`.
