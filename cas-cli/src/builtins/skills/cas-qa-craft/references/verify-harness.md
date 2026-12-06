# Shared walk kit

Use one versioned harness per project, shared by every worker. Copy the shipped
`cas-qa-craft/scripts/walk-kit.mjs` once to the project's tracked
`scripts/qa/walk-kit.mjs`; commit its project adapter beside it. Import the same
copy throughout the release. Every produced ledger row includes `kit:<version>`.
Update that copy deliberately between releases; no separate drift check is needed.

The kit adapts proven project walk primitives without authentication,
SQL, phone or host logic. Project adapters own those boundaries and cleanup.
Keep secrets in memory and use the project's existing fixture tools.

## Launch

Keep `docs/qa/verify.md` as the shared launch, readiness, Doctor, Drive, Evidence
and Cleanup recipe. Name the timeout, base URL, isolated state, binary or server
receipt, and the command that starts it. Register long-lived processes through
`cas-servers`. Never replace the launch recipe with a per-worker runtime.

Map user-facing features in `docs/qa/features/`: a README index and one file per
feature using [feature-template.md](feature-template.md). Each entry path gets
its own row, ordered by real traffic. Check the map with:

```sh
node <skills-dir>/cas-qa-craft/scripts/check-feature-map.mjs --root .
```

## Drive

Project browser creation stays headless. Adapters enforce the project's target
allowlist, authentication and fixture policy; the kit never starts a browser or
reads credentials itself.

## Cleanup

In `finally`, call the project's existing cleanup adapter and stop only the
servers or PIDs this walk started. Keep captures, read cleanup results back and
retain automation errors in Honesty.
