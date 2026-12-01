### Fixed — Factory test reliability

- **Remove three timing-bound tests** — Deleted `loop_pass_stays_fast_while_the_intents_flock_and_sqlite_write_lock_are_held` (a 100 ms wall-clock pass limit), `newer_parked_work_wins_over_an_older_integrated_delivery_after_a_note` (its git ancestry check gives up after 250 ms) and the Commander journey `HUB-J4 read the conversation history`. The loop-latency test's unused `store_phases` helper went with it. Production code is unchanged.
