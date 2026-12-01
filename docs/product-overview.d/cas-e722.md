## Core Concepts

Merge-queue runs fail fast: when any lane fails or times out, a companion job fails the required `Fast Validation` check and cancels the rest of the run, so the entry leaves the queue at its first failure. Every queue job has a timeout sized from measured run times. The factory daemon treats a cancelled queue run as failed and requeues an exit its diff did not cause once per PR head: a lost runner, a timed-out job or queue check, or failing Rust tests that all have an open `flaky` issue seen failing elsewhere.
