### Fixed — Factory

- **Routed build tasks no longer sit unstaffed** — A build task is routed only to a peer whose store has pulled it since Cloud accepted it; otherwise it stays local. At the 15-minute route lifetime the daemon retires an ask that nobody staffed and re-routes it or queues a local worker, without a supervisor or re-spawn. A peer that receives an ask for a task it does not have refuses it back, and the sender re-routes or staffs locally.
