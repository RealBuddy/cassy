### Fixed — Report close gate

- **A withdrawn report can no longer slip through a close** — Was: a report revoked between the proof check and the final write still closed on its old approval. Now: close, `update status=closed` and release close recheck the approved proof inside the same transaction as the Closed write, and a covered close skips the skip, sampling and recovery probes that reread the dispatch.
