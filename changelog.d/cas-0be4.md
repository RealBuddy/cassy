### Fixed — Factory

- **Short Linux memory pressure bursts stop holding up healthy workers** — Build admission uses the one-minute PSI average when available. It still refuses sustained pressure or low available memory and reports both PSI averages and available memory on a PSI refusal. (GH #2194)
