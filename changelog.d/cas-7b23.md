### Fixed — Factory

- **A finished turn no longer leaves a worker looking mid-call** — Messages to an idle Claude worker were held as "tool call in flight" when its transcript kept a call the turn ended without answering. A turn end now closes earlier calls, so only a call opened after the last turn end holds delivery. `cas factory is-wedged` also reads a worker's own account transcript, so it no longer reports `<unresolved>` for a worker the daemon can read.
