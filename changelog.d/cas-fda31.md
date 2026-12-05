### Fixed — Production batch QA

- **A walked UI delivery survives main moving underneath it** — Was: a browser walk was valid only for the exact production base it ran against, so any other merge to the production branch made the receipt stale and the walk had to be redone before the delivery could merge. Now: a receipt for the same source stays valid when no rendered path differs between the walked base and the current one, and the landed merge still counts as that walk at close; when a rendered path did change, the refusal lists it as `drifted_paths`.
