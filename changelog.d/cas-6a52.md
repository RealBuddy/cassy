### Fixed — Factory

- **No Neon sign-in pages from `db_branch_create`** — Was: with no Neon key and no stored `neonctl` login, `db_branch_create` ran `neonctl`, which opened a Neon browser sign-in page on the desktop and hung until it timed out. Now: it refuses at once with `neon_credential_missing` naming where Cassy looks for the key, and `neonctl` runs only with a key or a stored login, never with interactive auth.
