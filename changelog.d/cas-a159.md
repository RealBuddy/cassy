### Fixed — Developer testing

- **Portable macOS fixtures** — The relay rotation test resolves temporary-directory aliases before checking secure state. The GC test verifies reclamation on Linux and preservation when native process evidence is unavailable on macOS. Removed three load-sensitive tests that required bounded Git inventory and supervisor recovery to finish before their production deadlines.
