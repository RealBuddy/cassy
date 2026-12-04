## Core Concepts

- **Release walk receipts** - A release QA walk recorded as its own no-code task stands for the production candidate it walked: `verification action=batch_receipt task_ids=<walk task> staging_sha=<PR head>` with the walk's published PASS ledger (`build:` equal to that head) records the receipt for every deferred rendered delivery the head carries, so no per-child `covers:` list is needed. Each delivery still passes its anchor, independence and build-bound journey checks, and a production merge refusal names this command.
