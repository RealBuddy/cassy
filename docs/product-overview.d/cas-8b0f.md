## Core Concepts

### Gate codes are reserved

`cas gates next --task <id>` prints the next free gate code and records the reservation as a `G-CODE-CLAIM: <code>` note on that task. The code comes from the checkout's gate declarations, every retired code and every other task's reservation, so parallel branches never receive the same one. Task close refuses a Cassy delivery that declares a code another task reserved and names that task. A cancelled task releases its reservation.
