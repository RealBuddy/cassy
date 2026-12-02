### Added — Factory

- **Automatic supervisor instruction reloads** — After an in-place update,
  supervisors with a changed launch brief restart at an idle boundary, without
  restarting their workers. Unchanged briefs leave the supervisor running.
  Detection starts after the supervisor's first launch with digest support.
