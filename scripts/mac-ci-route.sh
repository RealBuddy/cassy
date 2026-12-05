#!/usr/bin/env bash
# Route ci.yml's Commander journeys (cas-e870). Writes
# mac-runner=true to $GITHUB_OUTPUT only when one of prowl's cas-mac-runner
# slots starts a no-op probe run (mac-ci-runner-probe.yml) within
# MAC_PROBE_WAIT_SECONDS. GitHub never reassigns a job queued on an offline
# self-hosted runner, so every other case (an untrusted event, a release
# version change, busy or offline slots, an API error) writes mac-runner=false,
# cancels the unstarted probe, and the lanes run hosted.
set -euo pipefail
: "${REPO:?}" "${EVENT_NAME:?}" "${REF:?}" "${REF_NAME:?}" "${GITHUB_OUTPUT:?}"
wait_seconds="${MAC_PROBE_WAIT_SECONDS:-60}"

route() {
    echo "mac-runner=$1" >> "$GITHUB_OUTPUT"
    echo "Mac CI runner route: $1 ($2)" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
    exit 0
}

# Same events the slots' job-started hook admits; pull requests never route.
case "$EVENT_NAME:$REF" in
    merge_group:refs/heads/gh-readonly-queue/main/* | push:refs/heads/main | schedule:* | workflow_dispatch:*) ;;
    *) route false "untrusted $EVENT_NAME $REF" ;;
esac
# cas-1b63: a release version change makes prowl's release runner compile the
# macOS release at Interactive priority (release.yml on a main push,
# release-prebuild.yml on a queue entry) while these Background-priority slots
# would run the journeys. Both release merges of 2026-12-04 lost four journeys
# each to the stall at the compile's link and package step. VERSION_BASE_SHA is
# the commit this one lands on; an unreadable version also routes hosted.
version_at() { git show "$1:cas-cli/Cargo.toml" 2> /dev/null | sed -n 's/^version = "\([^"]*\)"/\1/p' | head -n 1; }
if [[ -n "${VERSION_BASE_SHA:-}" && "$(version_at "$VERSION_BASE_SHA")" != "$(version_at HEAD)" ]]; then
    route false "the release version changed, so prowl compiles the macOS release"
fi
if ! run_id="$(gh api -X POST "repos/$REPO/actions/workflows/mac-ci-runner-probe.yml/dispatches" \
        -f ref="$REF_NAME" -F return_run_details=true --jq .workflow_run_id)" || [[ -z "$run_id" ]]; then
    route false "probe dispatch failed"
fi
deadline=$((SECONDS + wait_seconds))
while ((SECONDS < deadline)); do
    state="$(gh api "repos/$REPO/actions/runs/$run_id/jobs" \
        --jq '.jobs[] | select(.name == "Mac CI runner probe") | "\(.status):\(.conclusion)"' || true)"
    case "$state" in
        in_progress:* | completed:success) route true "a slot started probe run $run_id" ;;
    esac
    sleep "${MAC_PROBE_POLL_SECONDS:-5}"
done
gh api -X POST "repos/$REPO/actions/runs/$run_id/cancel" > /dev/null || true
route false "no slot started probe run $run_id within ${wait_seconds}s"
