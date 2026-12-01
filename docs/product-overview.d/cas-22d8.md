## Core Concepts

Concurrent spawn requests share one login observation per account folder and process. Definite answers are reused for up to 30 seconds unless local credential or account metadata files change; unavailable answers are retried. Spawn notices list each canonical account once, naming the source, timestamp and age of the login or quota evidence used to select or exclude it. Native quota snapshots are reread for each request.
