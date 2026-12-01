### Added — Factory

- **Gate codes are reserved, not guessed** — Was: two branches could pick the same gate code and only collide once both reached one tree. Now: `cas gates next --task <id>` reserves the next free code in the Cassy store, and parking refuses a delivery that declares a code another task reserved, naming that task.
