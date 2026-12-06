### Changed — Agent-facing docs

- **Contributor and overview docs shrink to what only prose can say** — Was: `cas-cli/docs/CONTRIBUTING.md` was 371,921 bytes, most of it restating behaviour its owning code, `--help` or gate message already states, and `docs/PRODUCT_OVERVIEW.md` was 353,112 bytes of per-release fragments. Now: CONTRIBUTING is 22,273 bytes of policy and judgment plus a `Behaviour owners` table naming the owning code of each removed topic, and the overview is a 7,454 byte product map. `docs/branch-protection/README.md` went 16,905 to 9,479 bytes.

### Changed — Release prep

- **Overview fragments expire at release** — Was: `scripts/release.sh` appended every `docs/product-overview.d` fragment to `docs/PRODUCT_OVERVIEW.md`, so shipped-feature paragraphs piled up again after each release. Now: it deletes the fragments without appending them, the overview stays a product map, and the release-close gate counts a fragment deleted by a release commit as expired.

### Removed — Agent-facing docs

- **Retired release-train prose and dead design docs are gone** — Was: the overview, CONTRIBUTING and the branch-protection guide still described the release train, its freeze, auto-cut and queue-ejection recovery, and six design and ideation notes (74,038 bytes) plus `CAS-DEEP-DIVE.md` (29,809) and the adaptive QA design brief (38,723) described code that had since moved on. Now: those sections and files are deleted, and the pairing-proof, ideation and QA doc links that pointed at them are removed.

### Added — Release gate

- **Docs cannot name a retired feature or a stale default** — Was: nothing stopped an agent-facing doc from naming the retired release train or a retired gate code, or from stating a build-guard default the code no longer has. Now: `scripts/check-removed-terms.py` fails the `call-shapes` row when `AGENTS.md`, `CLAUDE.md`, `README.md`, the contributor docs, the overview or the branch-protection guide name one (each with a negative-control fixture), and a `config::meta` test compares the documented `factory.build_guard.*` defaults with the config registry and `Config::default()`.
