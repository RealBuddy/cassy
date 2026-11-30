### Fixed — Factory

- **Green CI resumes an armed merge** — The retry uses the admission checks that armed it. If the parked source cannot be verified after CI passes, or the merge returns without landing or entering the merge queue, the supervisor gets one notice with the task, commit, and recovery step.
