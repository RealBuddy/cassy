### Fixed — Factory

- **A new supervisor alert kind can no longer be parked as a quiet event by one side only** — Was: the daemon's wake gate kept its own hand-written list of alert kinds, separate from how the store classified the same rows, so a kind could wake in one and be refused by the other (an idle supervisor waited 10.6 hours on an expired verification dispatch). Now: one list in `cas-types` drives the gate, the store is tested against it, and the relay writer's debug check plus a gate test fail when a relayed kind is not on it.
