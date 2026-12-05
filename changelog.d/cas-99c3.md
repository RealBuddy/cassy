### Fixed — Factory

- **Branch adoption accepts a worker already at the delivery** — Was: `task transfer adopt_branch` refused "receiver HEAD diverges" when the receiver sat at the delivery tip of a retargeted task, and the refusal named neither commit. Now: that receiver is adopted, and a real divergence names the receiver HEAD and the delivery tip.
