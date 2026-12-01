## Core Concepts

A task whose worker only recorded a start is treated as delivered once its branch is on the target, or as submitted while an open or queued PR carries that branch tip. Ready and available lists and the idle-supervisor nudge omit it, and an explicit spawn refuses with the delivery it found.
