### Fixed — Tasks

- **Epic creation reads Cloud's recent changes, and names a failed read** — Was: creating an epic downloaded the project's whole Cloud task history, hundreds of megabytes on a large project, and missed the 2-second deadline, so it refused with an opaque "Cloud unavailable" warning (GH #2560). Now: after a completed team sync it asks Cloud only for the tasks and links changed since then and merges them over the local copy. The refusal still stands when Cloud cannot be read, and it now names the failed request and its HTTP status or deadline.
