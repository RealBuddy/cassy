## Core Concepts

- **A held merge continues itself once its candidate is ready** - when candidate preparation outlives its bound, `worktree_merge` holds and tells the supervisor not to retry. The finished candidate then dispatches its pre-merge review itself (an approved delivery lands as before) and approval continues the merge. A delivery that moved meanwhile starts nothing, and a review that cannot start sends the supervisor a failure notice.
