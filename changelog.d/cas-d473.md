### Fixed — QA waiver

- **Waiving production QA on a UI delivery answers in time** — Was: `verification action=qa_waive` rebuilt the merge candidate, including the hub-web bundle, inside the call; that takes about two minutes, so the tool hit its 55-second deadline and `qa_status` showed no pass. Now: the waiver binds the candidate the held merge already prepared for the same target and tip, and rebuilds only when none exists.
