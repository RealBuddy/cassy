## Core Concepts

A factory delivery runs the same build-once CI as a push to `main` before it
can merge: the suite archive on the soundwave heavy slot (hosted when the slot
is busy or offline), the hosted test shards and journeys, then the
`Fast Validation` fan-in. A newer push to the same branch cancels the older
run, and a `main` push always keeps first claim on the heavy slot.
`worktree_merge` admits a code delivery only when its tip is green, names the
failing job when it is red, and refuses while CI is pending. When the merged
tree is identical to the green branch tree, main CI reuses that result instead
of running again.
