### Fixed — Delivery recovery

- **A rejected review no longer points at an override that cannot work** — Was: closing an already-merged delivery whose pre-merge review was rejected told the supervisor to retry with `supervisor_override=true`, and the same refusal came back every time. Now: the refusal states that the rejection keeps its authority and names `task action=request_changes`, which declines the delivery so its correction is reviewed. Missing and errored reviews keep the override recovery.
