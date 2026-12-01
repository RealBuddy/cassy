## Core Concepts

### Taking over a retired worker's delivery

`transfer adopt_branch=true` and the spawn of a replacement worker both resolve the predecessor's branch from its local and its origin ref, so a stale local ref never hides a delivery that origin holds. A replacement spawn merges the delivery's target into the adopted branch when the target moved on after the delivery was cut. The delivery stays the merge's first parent and its anchor moves to history. The task's start is rebound to the new branch, so the worker needs no hand merge and no rebind. A merge that conflicts is abandoned and the worker gets the plain delivery. A delivery already contained in its target is reported as landed instead of adopted: the receiver keeps its own branch and the task records the landing.
