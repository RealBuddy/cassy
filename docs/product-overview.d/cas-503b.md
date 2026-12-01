## Core Concepts

Merge-queue Rust suite shards retry a failing test once. A pass on the retry passes the shard and lands the entry; this is not a quarantine. The factory daemon reads each queue run's retry record and files one P0 chore, "Delete flaky test <id>", per test, so the test is deleted under the standing flaky-test rule. A test that fails twice fails the shard as before. Lane CI and other runs never retry.
