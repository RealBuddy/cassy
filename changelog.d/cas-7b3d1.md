### Fixed — Factory

- **Spawning onto an epic that main has moved past** — Was: a worker spawn
  refused with EPIC BASE REFRESH REFUSED whenever main gained an unrelated
  merge the epic lacked, forcing a hand-merge first. Now: when the epic and
  main merge cleanly the worker is cut from the epic tip unchanged, with a
  notice; a real conflict still refuses and names the conflicting paths and a
  task-branch route a worker can finish.
