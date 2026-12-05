### Fixed — CI

<!-- ci-jobs-removed: probe -->

- **Commander journeys run on hosted Ubuntu** — Release builds and dependency cache seeding on ordinary main pushes could share a Mac with the journey shards and stall browser setup. Both shards now run on GitHub-hosted Ubuntu for every CI event.
