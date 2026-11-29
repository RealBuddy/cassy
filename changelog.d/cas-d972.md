### Fixed — Release cut

- **The cut of a green frozen train lands without a freeze lift** — Was: the
  release commit `release.sh` prepared was refused by the worker push guard, and
  its release-repair fallback was refused because the train was not red, so the
  supervisor had to lift the freeze by hand. Now: the push guard and the merge
  gate both admit exactly that commit; every other push or merge into a frozen
  train is still refused.
