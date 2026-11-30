#!/usr/bin/env bash
# Behavioral fixtures for scripts/mac-ci-runner-lease.sh: a fake gh serves the
# variable and the runner listing, and records any variable it sets.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
script="$repo_root/scripts/mac-ci-runner-lease.sh"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin"
cat > "$tmp/bin/gh" << 'EOF'
#!/usr/bin/env bash
set -euo pipefail
case "$1 $2" in
    'variable get') [[ "$FAKE_STATE" != unset ]] || exit 1; echo "$FAKE_STATE" ;;
    'variable set') echo "${@: -1}" > "$FAKE_SET" ;;
    'api repos/Richards-LLC/cassy/actions/runners?per_page=100')
        printf '{"runners":[{"status":"online","labels":[{"name":"cas-ci-32core"}]},%s]}' \
            "{\"status\":\"$FAKE_MAC\",\"labels\":[{\"name\":\"self-hosted\"},{\"name\":\"cas-mac-runner\"}]}" |
            jq "${@: -1}" ;;
    *) echo "unexpected gh call: $*" >&2; exit 1 ;;
esac
EOF
chmod +x "$tmp/bin/gh"

fail=0
# state, Mac listener status -> variable written ("-" for none)
while read -r state mac want; do
    rm -f "$tmp/set"
    PATH="$tmp/bin:$PATH" FAKE_STATE="$state" FAKE_MAC="$mac" FAKE_SET="$tmp/set" "$script" > /dev/null
    got="$(cat "$tmp/set" 2> /dev/null || echo -)"
    if [[ "$got" == "$want" ]]; then
        echo "ok   $state + mac $mac -> $want"
    else
        echo "FAIL $state + mac $mac: wrote $got, want $want"; fail=1
    fi
done << 'CASES'
enabled offline offline
enabled online -
offline online enabled
offline offline -
disabled online -
unset online -
CASES
exit "$fail"
