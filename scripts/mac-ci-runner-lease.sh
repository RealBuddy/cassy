#!/usr/bin/env bash
# Keeps repository variable CASSY_MAC_RUNNERS in step with the Mac runner
# slots (cas-e870), so an offline Mac never holds a required queue check.
# GitHub cannot move a queued job off an offline self-hosted label, so ci.yml
# routes to cas-mac-runner only while the variable is `enabled`.
#   enabled, no cas-mac-runner listener online -> offline (jobs run hosted)
#   offline, a listener online again           -> enabled
#   disabled or unset                          -> untouched (operator's off switch)
# Runs from a soundwave user timer (ops/systemd/cassy-mac-ci-lease.timer).
set -euo pipefail

repo=Richards-LLC/cassy
var=CASSY_MAC_RUNNERS

state="$(gh variable get "$var" --repo "$repo" 2> /dev/null)" || exit 0
case "$state" in enabled | offline) ;; *) exit 0 ;; esac
online="$(gh api "repos/$repo/actions/runners?per_page=100" \
    --jq '[.runners[] | select(.status == "online" and any(.labels[]; .name == "cas-mac-runner"))] | length')"
case "$state:$online" in
    enabled:0) want=offline ;;
    offline:0) exit 0 ;;
    offline:*) want=enabled ;;
    *) exit 0 ;;
esac
gh variable set "$var" --repo "$repo" --body "$want"
echo "$var: $state -> $want ($online cas-mac-runner listeners online)"
