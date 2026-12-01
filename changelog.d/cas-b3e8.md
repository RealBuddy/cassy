### Fixed — Worker start

- **Start names the lane it recorded on a reused worker branch** — Was: when a reused worker lane was reset to a target whose recent commits belong to other tasks, start's close checks told the worker to push `factory/<worker>-<task>` while start recorded `factory/<worker>`, and the push guard refused the per-task ref (GH #2182). Now: the close checks name the branch start recorded for that worker; a lane that already resolves to a per-task branch is unchanged.
