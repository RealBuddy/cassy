### Fixed — Release review

- **A corrected risk no longer strands a merged delivery's approval** — Was: a supervisor's risk-only `proof_scope_fix` on a merged delivery invalidated its pre-merge approval, and a later recovery reopen moved the same commit into a new delivery cycle, so the release cut held the member as `REVIEW_MISSING`. Now: a risk-only correction keeps the resolved approval, and release review still accepts a stamped approval of the exact delivered commit after an administrative correction or reopen. A declined commit or a later non-approving verdict still holds the member.
