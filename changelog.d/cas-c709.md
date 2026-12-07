### Fixed — Factory

- **One deleted project no longer stalls disk reclamation** — Was: a registered project whose folder had been deleted made the whole host retention pass report "unreadable registered store" and reclaim nothing, so artifacts piled up (45 GiB on one machine) until build admission refused every new worker. Now: a missing store is skipped and listed in the sweep report while every other store's expired artifacts are reclaimed; a store that exists but cannot be read still stops the pass and deletes nothing.
- **Disk refusals say what to free** — Was: the build-admission refusal gave only the free space. Now: it names the filesystem it measured, its used share and the high watermark, and up to three of the largest directories retention would reclaim, with sizes.
