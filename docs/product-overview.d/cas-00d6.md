## Core Concepts

- **Epic overlap check stays fast on large projects** - creating an epic compares the plan with open epics in the local task copy plus whatever Cloud changed since the last team sync, instead of downloading the whole Cloud history. When Cloud cannot be read, the warning names the failed request, with its HTTP status or deadline, and still requires an explicit confirmation.
