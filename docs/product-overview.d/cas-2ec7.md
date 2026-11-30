## Core Concepts

### Stranded parked deliveries

Each minute the daemon checks parked deliveries that have not landed on their target. A delivery is stranded when its target branch is gone from origin, or when its release train is already on the trunk. The supervisor then gets one notice listing every stranded delivery with the `task action=update proof_scope_fix=true target_branch=<trunk>` command that retargets it. Deliveries that use local merge are skipped. A blast-radius task with no proof targets can still be retargeted.
