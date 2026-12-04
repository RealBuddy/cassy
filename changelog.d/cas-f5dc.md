### Fixed — Factory

- **An approved merge waiting on CI no longer wakes the supervisor** — Was: when a verifier approved a delivery and the merge was held on pending CI with its automatic retry armed, the "Approved; automatic merge held" notice woke an idle supervisor with nothing to do, and a worker's task start was classed as a wake too. Now: both are readable state in the inbox. Red CI, a moved lane, a rejection and a verifier question still wake the supervisor.
