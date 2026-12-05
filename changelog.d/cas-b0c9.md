### Fixed — Close gate

- **Linux platform proof no longer depends on the note's emoji** — Was: the check recognised a Linux `platform_proof` only when the stored note began with the exact `🧪 PLATFORM_PROOF` prefix, so changing how notes render would have silently rejected valid proof. Now: only the `platform_proof` type id counts, and a progress note that merely quotes a receipt still does not.
