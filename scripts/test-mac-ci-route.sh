#!/usr/bin/env bash
# Behavioral fixtures for scripts/mac-ci-route.sh: a fake gh answers the probe
# dispatch with run 42 (or fails) and the jobs query with the probe's
# "status:conclusion", and logs every call. The script runs inside a fixture
# repository whose HEAD is at version 1.0.1; base "same" is a commit at 1.0.1,
# "bump" one at 1.0.0 (a release merge), "-" leaves VERSION_BASE_SHA unset.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
source "$repo_root/scripts/cas-mktemp.sh"
script="$repo_root/scripts/mac-ci-route.sh"
tmp="$(cas_mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin"
cat > "$tmp/bin/gh" << 'EOF_GH'
#!/usr/bin/env bash
echo "$*" >> "$CALLS"
case "$*" in
    *dispatches*) [[ "$DISPATCH" == ok ]] && echo 42 || exit 1 ;;
    */runs/42/jobs*) [[ "$PROBE" == - ]] || echo "$PROBE" ;;
esac
EOF_GH
chmod +x "$tmp/bin/gh"

fixture="$tmp/repo"
mkdir -p "$fixture/cas-cli"
fixture_git() { git -C "$fixture" -c user.name=t -c user.email=t@t -c commit.gpgsign=false "$@"; }
fixture_git init -q
commit_version() {
    printf '[package]\nname = "cas"\nversion = "%s"\n' "$1" > "$fixture/cas-cli/Cargo.toml"
    fixture_git add -A
    fixture_git commit -qm "$2"
    fixture_git rev-parse HEAD
}
bump_base="$(commit_version 1.0.0 'v1.0.0')"
same_base="$(commit_version 1.0.1 'v1.0.1')"
echo ordinary > "$fixture/README"
commit_version 1.0.1 'ordinary change' > /dev/null

fail=0
# event, ref, dispatch, probe state ("-" = no probe job), version base -> route, cancelled
while read -r event ref dispatch probe base want_route want_cancel; do
    : > "$tmp/out"
    : > "$tmp/calls"
    case "$base" in
        same) version_base="$same_base" ;;
        bump) version_base="$bump_base" ;;
        *) version_base="" ;;
    esac
    (cd "$fixture" && PATH="$tmp/bin:$PATH" CALLS="$tmp/calls" DISPATCH="$dispatch" PROBE="$probe" \
        REPO=Richards-LLC/cassy EVENT_NAME="$event" REF="$ref" REF_NAME="${ref#refs/heads/}" \
        VERSION_BASE_SHA="$version_base" GITHUB_OUTPUT="$tmp/out" \
        MAC_PROBE_WAIT_SECONDS=1 MAC_PROBE_POLL_SECONDS=0.2 "$script" < /dev/null > /dev/null)
    got_route="$(sed -n 's/^mac-runner=//p' "$tmp/out")"
    got_cancel=no
    if grep -q 'runs/42/cancel' "$tmp/calls"; then got_cancel=yes; fi
    if [[ "$event" == pull_request || "$ref" == refs/heads/factory/* || "$base" == bump ]] && [[ -s "$tmp/calls" ]]; then
        got_route="dispatched"
    fi
    label="$event $ref dispatch=$dispatch probe=$probe base=$base"
    if [[ "$got_route $got_cancel" == "$want_route $want_cancel" ]]; then
        echo "ok   $label -> $want_route, cancel $want_cancel"
    else
        echo "FAIL $label: got $got_route, cancel $got_cancel; want $want_route, cancel $want_cancel"
        fail=1
    fi
done << 'CASES'
merge_group refs/heads/gh-readonly-queue/main/pr-1-abc ok in_progress:null - true no
push refs/heads/main ok completed:success - true no
push refs/heads/main ok queued:null - false yes
push refs/heads/main ok - - false yes
push refs/heads/main fail in_progress:null - false no
pull_request refs/pull/1/merge ok in_progress:null - false no
push refs/heads/factory/x ok in_progress:null - false no
push refs/heads/main ok in_progress:null same true no
push refs/heads/main ok in_progress:null bump false no
merge_group refs/heads/gh-readonly-queue/main/pr-2-def ok in_progress:null bump false no
CASES
exit "$fail"
