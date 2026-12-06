### Fixed — Commander New session

- **New session no longer lists throwaway scratch repos as projects** — Was:
  every `cas serve` inside a scratch checkout (`p1`, `proj-v460`, and the like
  under a configured `scratch_root` or `~/.cas/scratch`) registered it as a host
  project, so the New session picker offered it beside real projects. Now:
  registration skips any repo under a scratch root, `cas known-repos bind`
  refuses one, and rows already recorded under one are removed the next time a
  project registers. `cas update --register` on a scratch repo used to report
  success; it now says it was not registered and names the scratch root.
