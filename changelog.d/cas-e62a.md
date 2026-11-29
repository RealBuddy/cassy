### Fixed — Supervisor notices

- **Held-close recovery reaches only the delivery's owner** — Was: a supervisor on another machine received "close is held" notices for deliveries its peer owned and had already closed. Now: the notice goes to the supervisor that owns the delivery's train, and none is sent for a train or worker that belongs to a peer.
- **Stale recovery and review notices retire before delivery** — Was: a recovery or pre-merge review notice was delivered after its task closed or its review was superseded. Now: it is dropped at the inbox, hook and daemon transport boundaries.
