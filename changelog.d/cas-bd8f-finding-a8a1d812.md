### Fixed — Factory

- **Reserve GitHub capacity for priority calls** — Cassy now throttles background polls across processes on each machine. Merge admission, release and issue filing can use the remaining capacity. When GitHub returns a rate-limit error, Cassy pauses quota-consuming calls across all priorities.
