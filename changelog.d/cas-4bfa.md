### Fixed — CI

- **Pull requests from older branches pass the Mac-route step** — Was: with `CASSY_MAC_RUNNERS=enabled`, "Classify CI diff" failed with exit 127 on any pull request whose branch predated the Mac-route script, because the pull-request checkout did not contain it, and a pull request could rewrite the script that routes its own run. Now: the step runs the script from the pull request's base commit (the run's own commit for queue, push, schedule and dispatch runs), so routing is identical for every pull request; a base without the script runs the lanes hosted.
