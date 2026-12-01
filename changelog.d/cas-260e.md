### Changed — CI

- **Lane CI builds once and runs its Rust tests in parallel** — Was: "Scoped Validation — impact own tests" compiled the selection and ran own tests serially on one lane slot. It then archived the build for up to three hosted ring shards, so a Rust lane took about 18.7 minutes. Now: "Scoped Validation — impact build" compiles the selection once into a nextest archive. Up to four "Scoped Validation — impact tests" shards, one per 500 tests, run own tests and the ring together from that archive on the lane slots, with base attribution per shard. Each shard unpacks the archive (about 2.7 GB) on runner disk, not the lane host's tmpfs `/tmp`, and installs nextest with its own `HOME`. The set of tests run is unchanged. Delivery-tip proof and the CI watcher accept both the new shard jobs and evidence and the old own and ring names. The overrun job also reports a cancelled test shard.

<!-- ci-jobs-removed: lane-impact-ring -->
<!-- ci-steps-moved: lane-impact-ring, lane-impact -->
