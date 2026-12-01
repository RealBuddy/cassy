## Core Concepts

A reminder a worker sets for itself is always a wake: when its `ci_completed`, `task_completed`, `branch_contained_in` or `tag_exists` condition is met, the worker's idle pane is woken even for a green result. Completion reminders addressed to someone else remain quiet state unless the result failed.
