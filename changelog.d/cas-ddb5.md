### Fixed — Task close

- **Closing a parked delivery that is already on the target answers the gate that holds it** — Was: when a delivery's tip was already on the target and a content gate still refused it (for example a dropped path or a rejected review citation), a retried close kept answering COMMITTED and re-confirmed the park, so the task stayed `awaiting_merge` with no reason shown. Now: the close returns that gate's refusal, naming the reviewed-drop or reviewed-content step that clears it.
