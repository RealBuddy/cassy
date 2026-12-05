### Fixed — Factory

- **A rate limit the CI watch trips no longer blocks merge admission or bug filing** — Was: one rate-limit response to a background poll (the CI watch, the history sync, a standing check-run read) held every `gh` call on the machine for 120 s, including the merge lookup and `report_cas_bug`. Now: it holds background polls only. Admission, release and bug filing still ask GitHub, and GitHub's own refusal to one of them holds every call as before. (GH #2376)
