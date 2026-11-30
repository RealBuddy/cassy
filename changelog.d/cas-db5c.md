### Fixed — Factory

- **Spawn names a stale receiver when routing fails** — If a spawn needs to route and no peer can accept it, the refusal names a stale peer and the age of its last presence when the directory still lists that peer, even if other peers are online but full. Staffed or parked tasks get a refusal and keep their existing routes when the receiver disappears; unclaimed tasks release the route and stay local.
