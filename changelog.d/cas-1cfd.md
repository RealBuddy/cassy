### Fixed — Delivery pull requests

- **Merged deliveries close the GitHub issues their task cites** — Was: a delivery PR body never named the task's cited issues, so an issue such as #2182 stayed open after its fix merged to main and someone had to close it by hand. Now: `cas worktree pr-body` and the factory's merge-queue PR add one `Closes owner/repo#N` line per GitHub issue the task cites, and GitHub closes each issue, linked to the PR, when it merges into the default branch. A cancelled or unmerged delivery leaves the issue open.
