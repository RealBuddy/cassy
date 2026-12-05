### Fixed — Factory supervisor

- **An idle supervisor on standby or under its own due reminder is no longer told it stalled every ten minutes** — Was: a supervisor with no workers and a ready backlog got a `supervisor_stalled` wake every ten minutes even on standby, and even with its own reminder due within the stall interval. Now: standby and a due reminder silence the wake, as an open operator question and a project hold already did. With none of these, a silent supervisor alone with startable ready work is still woken.
