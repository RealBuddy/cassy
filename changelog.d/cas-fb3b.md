### Fixed — Pre-merge verification

- **The verifier finds the batch walk that saw the delivery** — Was: the verifier asked the supervisor for visual evidence whenever the task's own evidence folder was empty, even when a published strict batch walk had seen the same rendered surface, and a verdict on a tip the worker had already replaced reached the supervisor as a rejection. Now: evidence is matched by delivery identity, so that walk satisfies it, and a rejection of a superseded tip is discarded and the current tip is reviewed.
- **Close accepts a delivery landed through a stack PR** — Was: a delivery whose reviewed source entered main through a nested merge was refused with G-65 even though its content was on main. Now: it closes when its content is present on the target.
