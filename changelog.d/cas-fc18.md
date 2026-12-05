### Fixed — Factory delivery

- **An approved delivery parked on another machine goes to the crown holder** — Was: when pre-merge verification approved a delivery on a machine that does not hold the project crown, the merge continuation tried to merge to the default branch there, stopped on the lead-only crown gate, and the crown holder was never told, so the approved delivery sat unmerged until someone noticed. Now: that supervisor sends the crown holder one ready message naming the task, branch and tip, and does not attempt the merge; the holder's own approvals merge as before.
