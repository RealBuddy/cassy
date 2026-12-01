### Fixed — CI

- **Pull requests from older branches pass the Mac-route step** — Was: with `CASSY_MAC_RUNNERS=enabled`, "Classify CI diff" failed with exit 127 on any pull request whose branch predated the Mac-route script, because the pull-request checkout did not contain it. Now: the step is skipped when the script is absent and the lanes run hosted, which is the route pull requests always take.
