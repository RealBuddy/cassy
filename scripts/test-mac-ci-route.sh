#!/usr/bin/env bash
# Behavioral fixtures for scripts/mac-ci-route.sh: a fake gh answers the probe
# dispatch with run 42 (or fails) and the jobs query with the probe's
# "status:conclusion", and logs every call.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
script="$repo_root/scripts/mac-ci-route.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin"
cat > "$tmp/bin/gh" << 'EOF'
#!/usr/bin/env bash
echo "$*" >> "$CALLS"
case "$*" in
    *dispatches*) [[ "$DISPATCH" == ok ]] && echo 42 || exit 1 ;;
    */runs/42/jobs*) [[ "$PROBE" == - ]] || echo "$PROBE" ;;
esac
EOF
chmod +x "$tmp/bin/gh"

fail=0
# event, ref, dispatch, probe state ("-" = no probe job) -> route, cancelled
while read -r event ref dispatch probe want_route want_cancel; do
    : > "$tmp/out"
    : > "$tmp/calls"
    PATH="$tmp/bin:$PATH" CALLS="$tmp/calls" DISPATCH="$dispatch" PROBE="$probe" \
        REPO=Richards-LLC/cassy EVENT_NAME="$event" REF="$ref" REF_NAME="${ref#refs/heads/}" \
        GITHUB_OUTPUT="$tmp/out" MAC_PROBE_WAIT_SECONDS=1 MAC_PROBE_POLL_SECONDS=0.2 \
        "$script" > /dev/null
    got_route="$(sed -n 's/^mac-runner=//p' "$tmp/out")"
    got_cancel=no
    if grep -q 'runs/42/cancel' "$tmp/calls"; then got_cancel=yes; fi
    if [[ "$event" == pull_request || "$ref" == refs/heads/factory/* ]] && [[ -s "$tmp/calls" ]]; then
        got_route="dispatched"
    fi
    label="$event $ref dispatch=$dispatch probe=$probe"
    if [[ "$got_route $got_cancel" == "$want_route $want_cancel" ]]; then
        echo "ok   $label -> $want_route, cancel $want_cancel"
    else
        echo "FAIL $label: got $got_route, cancel $got_cancel; want $want_route, cancel $want_cancel"
        fail=1
    fi
done << 'CASES'
merge_group refs/heads/gh-readonly-queue/main/pr-1-abc ok in_progress:null true no
push refs/heads/main ok completed:success true no
push refs/heads/main ok queued:null false yes
push refs/heads/main ok - false yes
push refs/heads/main fail in_progress:null false no
pull_request refs/pull/1/merge ok in_progress:null false no
push refs/heads/factory/x ok in_progress:null false no
CASES
exit "$fail"
