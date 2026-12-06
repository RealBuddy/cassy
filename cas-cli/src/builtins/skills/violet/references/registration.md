# Register the Violet hub

## One command, once per machine

The hand-written shapes below remain the reference for repairing a machine by
hand or for a project that has never named the hub routes itself.

Use the endpoint printed by `cas integrate violet` for `<HUB_MCP_URL>` in the repair examples below.

## Cassy proxy — reaches every harness

The proxy resolves its bearer when `cas serve` starts, so a variable exported
after startup stays invisible until the next restart. `system
action=proxy_health` is credential-free: the healthy record for `violet`
has no error code; discovery must include the two primary tools, even when
the upstream also advertises deprecated aliases. `.cas/proxy_catalog.json` is a
generated cache, not source configuration.

## Verify without leaking

- A missing bearer must return HTTP 401 with no tool names. Separate an empty
  variable from a wrong one by recording header state only, as
  `Authorization: Bearer <set|unset>`.
- Load named variables from the credentials file by matching them in a read
  loop rather than sourcing the file, and never echo the result.

## Rotation

Rotating one client mints a replacement for that label, appends only its
plaintext `VIOLET_SLACK_TOKEN_<LABEL>` to the credentials file, replaces the
single hub variable holding the `label:sha256` allowlist, and restarts just
that client. Rotating the bypass secret rewrites `VIOLET_VERCEL_BYPASS` in the
credentials file and restarts the clients and the proxy. Never print the
platform API response or the selected value during either operation.
