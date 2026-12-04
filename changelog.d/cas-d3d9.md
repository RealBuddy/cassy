### Added — Scorecard

- **Spend splits by spawn lane** — Was: turn spend recorded harness, model and effort only, so a month of Opus spawns could not be split into heavy and taste. Now: each worker spawn records its lane (the requested lane, or `explicit` for a cli/model/effort recipe) through the queue row, launch env and agent metadata onto every turn, and the scorecard's spend rows show `lane=<name>`.
