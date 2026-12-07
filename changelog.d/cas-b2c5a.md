### Fixed — Factory

- **A delivery parked on another machine merges when its task declares no target** — Was: `worktree_merge allow_trunk=true` refused a pushed delivery whose task had no declared target with "Worktree not found" (G-102) because only a local worker checkout was searched, although the branch was on origin; a delivery with a target merged from origin. Now: a parked delivery resolves from its pushed branch and recorded tip whether or not the task declares a target, and without one it still needs `allow_trunk=true` to merge to trunk.
