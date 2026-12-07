### Fixed — Tooling

- **Text ablation requires a passing macOS isolation preflight** — Run `scripts/text-ablation.py preflight --out <scratch>` before starting or grading a replicate. Seatbelt protects host and sibling run files, and judges start in an independent temporary directory with a fresh home.
