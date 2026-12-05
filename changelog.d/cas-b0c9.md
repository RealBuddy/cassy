### Fixed — Close gate

- **Platform proof no longer depends on how a note renders** — Was: the close gate recognised a Linux `platform_proof` by splitting the rendered note line and matching its emoji prefix, so changing how notes render would silently reject valid proof. Now: each `platform_proof` note's receipt is stored on the task when the note is written and the gate reads that record; a progress note that quotes a receipt does not count. Proof notes written before this change must be added again before close.
