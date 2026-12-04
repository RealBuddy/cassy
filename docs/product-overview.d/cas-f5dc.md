## Core Concepts

- **Holds that resolve themselves do not wake the supervisor** - an approved delivery whose automatic merge is held on pending CI with its retry armed (machine reason `ci_pending_retry_armed`), and a worker's task start, are stored as readable state: `inbox_poll` shows them and no pane is typed into. Cassy retries the merge when CI turns green. Red or stopped CI, a moved lane, a rejection and a verifier question keep their wake.
