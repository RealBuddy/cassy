### Fixed — Friction ledger

- **Park-to-merge counts deliveries merged to main** — Was: the scorecard counted only merges into an epic branch, so every release since deliveries began landing on main read "0 of N parks merged", and sensor health called that OK. Now: a first park is paired with the delivery's merge on whichever branch it targeted, and the nightly phase waterfall reads the same merges.
- **Impossible readings are BROKEN** — Was: no merges counted for a window that had parks, and a duration sample of up to 30 days, both read OK. Now: zero merges against one or more first parks is BROKEN, and so is any duration sample longer than a week.
- **Release prep refuses on a broken sensor** — Was: releases shipped with BROKEN sensors in the scorecard. Now: `cas scorecard --offline --check` exits 76 and names each BROKEN sensor, and `scripts/release.sh` refuses to prepare a release on that status.

### Removed — Friction ledger

- **Sensors that never measured anything** — Was: the scorecard carried hosted runner losses and daily issues (no GitHub capture since late November), cross-machine parks, the estimates tally, and the hold-notices-per-receipt, release-held-ready and idle-with-ready-work scorers, each BROKEN or EMPTY in every recent release. Now: they are gone, with `--park-visibility-minutes`; `--capture` still retains CI and delivery timings for the date-window scorecard.
