### Fixed — Factory

- **Linux memory pressure during builds** — The build guard rechecks brief memory pressure spikes before refusing a worker spawn or capped build. Sustained stalls still block admission, and the refusal includes available memory.
