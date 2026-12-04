### Fixed — Factory

- **Supervisor near its context budget clears itself** — Was: a supervisor
  that stopped just under its context budget (596K of 600K) told the operator
  its refresh was due, ended its turn and slept 11 hours, because the automatic
  clear only fired once a turn crossed the budget. Now: a supervisor turn that
  ends at an idle boundary at or above 90% of the budget saves its handoff and
  restarts, the same path as an over-budget turn. The supervisor's state block
  no longer shows its own context fill, so there is nothing to announce.
