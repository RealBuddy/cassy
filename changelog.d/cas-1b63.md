### Fixed — CI

- **Release merges stop timing out Commander journeys** — Was: a push or merge-queue entry that changed the release version ran the Commander journeys on prowl's Background-priority CI slots while prowl's Interactive-priority release runner compiled the macOS release, so both release merges of 2026-12-04 lost four journeys each to a one-minute stall that began in the compile's last 30 seconds (runs 47433817480 and 47449496124). Now: `scripts/mac-ci-route.sh` routes that run's journeys hosted without probing the Mac; every other run routes as before.
