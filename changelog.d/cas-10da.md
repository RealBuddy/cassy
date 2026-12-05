### Fixed — Verification tier

- **A delivery's tier counts only its own change** — Was: the tier compared the delivered tip with the commit recorded at task start, so a guard file changed on the target after that start was charged to the delivery; a UI-only card was escalated to Tier 2 with an extra verifier and an adversarial probe. Now: the tier reads the delivery's own effect, measured from its merge-base with the current target, so only a delivery that itself changes guard, hook, CI, release or close-gate code is Tier 2. Unmerged work stacked under a delivery on the same lane still counts until it lands.

### Added — Delivery identity

- **One module measures a delivery against its current target** — Was: each merge gate worked out a delivery's changed paths against its own base. Now: `delivery_identity` gives the delivery's own changed paths and a fingerprint of the rendered surface its merge produces, which stays the same when the target moves without touching that surface. The tier classifier is its first consumer.
