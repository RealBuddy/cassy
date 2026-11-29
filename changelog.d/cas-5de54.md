### Added — Scorecard

- **Fuller nightly time sinks** — Was: `cas scorecard --since --until` showed four coarse phases and one worker-minute split. Now: it adds the full eleven-boundary phase waterfall with censoring, cause-level worker states, reminder outcomes per recipient role, CI reruns and queue saturation, review rounds and findings per delivery, peer admission-to-action latency, and spend by model. Sources no producer records are named, not shown as zero.
