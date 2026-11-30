## Core Concepts

For Linux-only host work, declare `execution_note=no-code`, `risk=platform`, and `labels=proof-platform:linux`. Keep the portable `external_ref`, and add a `platform_proof` note such as `platform=linux; command=findmnt /srv/storage; result=PASS` with the actual command and result. This label selects the close receipt only when the task has no attributed code delivery. It does not change peer staffing, review requirements, or the macOS proof required for code deliveries.
