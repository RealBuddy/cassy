### Fixed — Scorecard

- **A weeks-long epic no longer fails the duration sensor** — Was: `cas scorecard --check` treated any duration sample over one week as a broken sensor, so an epic that legitimately ran 34 days refused the release cut. Now: epic durations are not judged by the one-week bound; task, bug and every other duration check keep it.
