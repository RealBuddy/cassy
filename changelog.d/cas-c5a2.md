### Fixed — Guards

- **Patch text is not a merge** — Was: the raw GitHub merge guard (H-25) read the body of an `apply_patch <<'PATCH'` heredoc as shell, so a patch that added, removed or quoted `gh pr merge` or a merge mutation name was refused and looked up on GitHub while independent QA was open. Now: `apply_patch` input is data like `patch` and `git apply`; a merge command outside the body, and any interpreter or shell heredoc, is still judged.
