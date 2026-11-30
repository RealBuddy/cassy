### Fixed — Release tooling

- **Fast-row receipts reject checkout drift** — A run no longer certifies a checkout or comparison base that changed while its checks were running.

### Fixed — Factory

- **Accepted tasks no longer show an obsolete start instruction** — Worker status keeps the earlier refusal in history once the same task is running with its worker's active lease. A refusal that still needs action remains visible.
