### Fixed — Factory

- **A recycle waits for the worker's close or build without waking the supervisor** — Was: a context recycle that met a worker's pending close, or a detached build still draining, was refused and queued again on every pass, and each refusal reached the supervisor as its own message: 12 in 25 seconds for one worker. Now: the request waits for that close or build to finish and recycles the worker once, telling nobody; the supervisor gets one message only when the owner is still there after 10 minutes or the recycle fails for another reason.
