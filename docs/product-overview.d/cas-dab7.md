## Core Concepts

Merge-queue runs build their suite archive on a soundwave heavy slot when `CASSY_MERGE_QUEUE_SELF_HOSTED=enabled`. The hosted archive job adopts that archive, or builds it itself when the slot is not picked up within 5 minutes or not done within 10, so an offline slot never holds the required check. When a tracked PR leaves the queue because a runner was lost or the queue check timed out, and no test failed, the factory daemon requeues it once at the same head; a second exit on that head is relayed to the supervisor as before.
