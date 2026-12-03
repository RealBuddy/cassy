#!/usr/bin/env bash
# Behavioral fixtures for scripts/heavy-suite-archive.sh: a fake gh serves
# the heavy job's state, one fixture line per poll, and the archive listing.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
script="$repo_root/scripts/heavy-suite-archive.sh"
pass=0
fail=0
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin"
cat >"$tmp/bin/gh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
case "$*" in
    *'/attempts/2/jobs'*)
        [[ -s "$FAKE_STATES" ]] || exit 1
        state="$(head -n 1 "$FAKE_STATES")"
        (( $(wc -l <"$FAKE_STATES") > 1 )) && sed -i 1d "$FAKE_STATES"
        [[ "$state" == error ]] && exit 1
        IFS=' ' read -r status conclusion age <<<"$state"
        [[ "$conclusion" == - ]] && conclusion=null || conclusion="\"$conclusion\""
        created="$(date -u -d "@$(( $(date -u +%s) - age ))" +%Y-%m-%dT%H:%M:%SZ)"
        printf '{"jobs":[{"name":"Fast Validation — suite archive build","status":"completed","conclusion":"success","created_at":"2000-01-01T00:00:00Z"},'
        printf '{"name":"%sFast Validation — suite archive build (heavy slot)","status":"%s","conclusion":%s,"created_at":"%s"}]}\n' \
            "${FAKE_PREFIX:-}" "$status" "$conclusion" "$created"
        ;;
    *'/runs/77/artifacts?name=fast-validation-suite-archive'*) printf '{"total_count":%s}\n' "$FAKE_ARTIFACTS" ;;
    *) echo "unexpected gh call: $*" >&2; exit 1 ;;
esac
EOF
chmod +x "$tmp/bin/gh"

# run <mode> <artifact count> <state lines...>; prints the GITHUB_OUTPUT value.
run() {
    local mode="$1" artifacts="$2"; shift 2
    printf '%s\n' "$@" >"$tmp/states"
    : >"$tmp/output"
    PATH="$tmp/bin:$PATH" GITHUB_REPOSITORY=o/r GITHUB_RUN_ID=77 GITHUB_RUN_ATTEMPT=2 \
        GITHUB_OUTPUT="$tmp/output" FAKE_STATES="$tmp/states" FAKE_ARTIFACTS="$artifacts" \
        HEAVY_POLL_SECONDS=0 "$script" "$mode" >"$tmp/log" 2>&1
    cat "$tmp/output"
}

expect() {
    local label="$1" expected="$2" actual="$3"
    if [[ "$actual" == "$expected" ]]; then
        printf 'ok   %s\n' "$label"; pass=$((pass + 1))
    else
        printf 'FAIL %s: expected %q, got %q\n' "$label" "$expected" "$actual" >&2
        sed 's/^/     /' "$tmp/log" >&2
        fail=$((fail + 1))
    fi
}

expect 'adopts a successful heavy build that uploaded the archive' 'adopted=true' \
    "$(run adopt 1 'queued - 10' 'in_progress - 60' 'completed success 200')"
expect 'takes over when the heavy job succeeded without the archive' 'adopted=false' \
    "$(run adopt 0 'completed success 280')"
expect 'takes over when the heavy build failed' 'adopted=false' \
    "$(run adopt 1 'completed failure 120')"
expect 'takes over when the heavy job was skipped' 'adopted=false' \
    "$(run adopt 0 'completed skipped 5')"
expect 'waits for a slot inside the pickup budget' 'adopted=true' \
    "$(run adopt 1 'queued - 110' 'completed success 400')"
expect 'takes over a job still queued after the pickup budget' 'adopted=false' \
    "$(run adopt 1 'queued - 120')"
expect 'reads the heavy job under a merge-queue caller prefix' 'adopted=true' \
    "$(FAKE_PREFIX='Merge queue proof / ' run adopt 1 'completed success 200')"
expect 'takes over a job still running after the total budget' 'adopted=false' \
    "$(run adopt 1 'in_progress - 600')"
expect 'keeps polling through API errors, then takes over' 'adopted=false' \
    "$(HEAVY_PICKUP_SECONDS=1 run adopt 1 error)"
expect 'builds when picked up early' 'skip=false' "$(run late 0 'in_progress - 30')"
expect 'skips when picked up near the takeover deadline' 'skip=true' "$(run late 0 'in_progress - 90')"
expect 'skips when its own state is unreadable' 'skip=true' "$(run late 0 error)"

printf '%s passed, %s failed\n' "$pass" "$fail"
(( fail == 0 ))
