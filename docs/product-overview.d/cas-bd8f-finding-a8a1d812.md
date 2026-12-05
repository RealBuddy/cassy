## Core Concepts

Background GitHub polling shares a per-machine allowance across Cassy processes. It allows bursts of up to 30 `gh` calls and refills one slot every three seconds. Merge admission, release and issue filing use GitHub directly while slots refill. A GitHub rate-limit response pauses quota-consuming calls across all priorities on that machine.
