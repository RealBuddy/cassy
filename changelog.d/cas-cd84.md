### Fixed — Task start

- **A CODEMAP or PRODUCT_OVERVIEW refresh task is no longer told never to edit them** — Was: every task's start checks said "never edit .claude/CODEMAP.md or docs/PRODUCT_OVERVIEW.md", and C-42 failed any lane commit that touched them, even when the assigned task was to refresh exactly those files. Now: a task whose title or description says to refresh, regenerate or rebuild CODEMAP or PRODUCT_OVERVIEW drops that line, and C-42 passes a lane commit whose message says the same; every other task keeps both.
