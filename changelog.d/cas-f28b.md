### Fixed — QA

- **Screenshot asks follow the delivery's own rendered files** — The pre-merge verifier and the batch park gate ask for visual evidence only when the delivery diff touches a style or template file or a `qa.user_facing_paths` file outside `qa.api_paths`. Backend code that a journey reaches, and no-code deliveries, no longer get a screenshot or waiver ask. Committed image artifacts that a task note cites beside the exact delivered SHA now count as visual evidence.
