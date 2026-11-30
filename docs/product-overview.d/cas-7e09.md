## Core Concepts

Factory daemon reexec applies completed worker cleanups before checking for active jobs. Removing a checkout by hand does not release a live cleanup's worker name or locks. If a job is still stuck, the refusal names its occurrence where known and suggests a full factory restart once workers are idle.
