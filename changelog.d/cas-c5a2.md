### Fixed — Guards

- **Patch text is not a merge** — Was: the raw GitHub merge guard (H-25) read the body of an `apply_patch <<'PATCH'` heredoc as shell. A patch that added, removed or quoted `gh pr merge` or a merge mutation name was therefore refused and looked up on GitHub while independent QA was open. Now: `apply_patch` input is data, like `patch` and `git apply`. For `apply_patch` and the other data consumers, the guard skips a body only where bash itself reads that text as heredoc input.
  - The opener must be a real one, so a `<<` inside quotes, a comment or `sh -c` text opens nothing.
  - The delimiter must be a plain word that is wholly quoted or escaped (`'PATCH'`, `"PATCH"`, `\PATCH`), or the whole body must contain neither a dollar sign nor a backtick.
  - The body must end at a line that is exactly the delimiter. Only `<<-` strips leading tabs, so `EOF` followed by a space, a tab or a carriage return does not end it.
  - A missing terminator, an opener line ending in a backslash, a construct the guard does not follow, or a body line like `EOF)` inside `$(…)` makes the guard keep everything after the opener.
  - A merge outside the body, and any interpreter or shell heredoc, is still judged.
