### Fixed — Deterministic-red push guard

- **The guard's probe push stays a dry run when the user's push ends in an option that takes a value** — Was: the guard appended `--dry-run` after the user's words, so `git push origin HEAD:<held branch> --repo` read it as the option's value and the probe really pushed. Now: the probe flags also come right after `push`, so the probe is always a dry run and the push is judged and refused.
