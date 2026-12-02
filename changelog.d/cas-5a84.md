### Fixed — Factory

- **Supervisor notices wake an idle supervisor** — Was: a landed or refused merge's outcome and several other notices waited, sometimes over an hour, until something else woke the supervisor. Now: every Cassy supervisor notice wakes it when it arrives.
- **Main CI red is seen on the next poll** — Was: the CI watcher read GitHub's status-filtered run list, which left a red main run out for 55 minutes. Now: it reads the plain run list and relays the red run on the next poll.
