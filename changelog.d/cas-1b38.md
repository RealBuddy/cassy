### Fixed — Pre-merge verification

- **The verifier finds a stacked batch walk** — Was: the verifier matched a published batch walk by merging each delivery's own tip onto the walked base, which drops the other lanes of the stack, so a delivery the walk had really seen still asked the supervisor for visual evidence. Now: it matches the walked build the receipt names against the delivery's landed surface, so a walk of the whole stack satisfies each of its deliveries, and a delivery reworked or a rendered file changed since the walk is still refused.
