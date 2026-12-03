## Core Concepts

A raw GitHub merge into the production branch (`gh pr merge`, or the REST merge
API) needs the same exact-candidate browser-walk PASS receipt as
`worktree_merge`, for any role. The guard reads the PR's current base and head
from GitHub, admits the merged tree against the batch-QA receipts, and requires
the merge to pin that head (`--match-head-commit`, or `-f sha=` on the REST
call). It applies only when the project has deferred rendered deliveries; a PR
into another branch is untouched, and a merge Cassy cannot map to a PR (a
GraphQL mutation) is refused (gate G-173).
