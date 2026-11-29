### Fixed — Factory

- **Line citations in evidence** — Was: a close reason citing `target/run.log:28417` made the park refuse with "missing or not a regular file", because the `:28417` was read as part of the file name. Now: `path:LINE` and `path:LINE:COL` publish the file itself, and a line past the end of that file is listed as unpublished.
- **Review detachment keeps the delivery target** — Was: repeated review rejections reset a task aimed at an integration branch to `main` while removing it from its release train. Now: the task keeps its target and recorded start; only an explicit retarget changes it.
