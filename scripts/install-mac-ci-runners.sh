#!/usr/bin/env bash
# Install the Cassy CI runner slots on an Apple Silicon Mac (cas-e870).
# ci.yml sends the macOS Check, and the OS-neutral queue jobs proven green on
# macOS, to label cas-mac-runner while repository variable CASSY_MAC_RUNNERS
# is `enabled`; otherwise they run hosted (docs/ci/self-hosted-runner-pilot.md).
#
# Jobs run as the hidden service account _cassyci. It is outside the staff
# group, so it cannot enter the login user's 750 home: no agent state, harness
# logins, ssh keys or keychain. Each slot is a LaunchDaemon at background
# priority, so the Mac's own agents get the CPU first. Run once with sudo from
# the trusted checkout; the registration token comes from a file, which is
# deleted after use, and is never printed:
#   sudo scripts/install-mac-ci-runners.sh --token-file FILE [--slots N]
set -euo pipefail

repo=Richards-LLC/cassy
user=_cassyci
id_num=480
root=/opt/cassy-ci # root-owned: bin/ and node/ stay out of the jobs' reach
home=$root/home
label_prefix=dev.cassy.mac-ci-runner
runner_version=2.338.2
runner_sha256=25a065af409ffa317ab4d5a3b614dd15fc9c40f2172bc1b35a1b1258e919a388
node_version=v24.22.3 # the hosted ubuntu-26.04 image's Node
node_sha256=ff6e17d4874b76d272212b908cc020d6e815fba5a6c7eaaa06add725840307fd

fail() { echo "error: $1" >&2; exit 1; }
slots=4 token_file=
while (( $# )); do
    case "$1" in
        --slots) slots="$2"; shift 2 ;;
        --token-file) token_file="$2"; shift 2 ;;
        *) fail "unknown argument $1" ;;
    esac
done
[[ "$(id -u)" -eq 0 && -n "${SUDO_USER:-}" ]] || fail "run with sudo from the login user"
[[ "$(uname -s)/$(uname -m)" == Darwin/arm64 ]] || fail "needs an Apple Silicon Mac"
[[ "$slots" =~ ^[1-9]$ ]] || fail "--slots must be 1-9"
[[ -f "$token_file" ]] || fail "--token-file must name a repository registration token file"
[[ -d /Applications/Xcode-26.3.0.app ]] || fail "the macOS Check needs /Applications/Xcode-26.3.0.app"
token="$(<"$token_file")"
rm -f "$token_file"
as_ci() { sudo -H -u "$user" "$@"; }

# Service account and group, hidden, without a login shell or password.
if ! dscl . -read "/Groups/$user" > /dev/null 2>&1; then
    dscl . -create "/Groups/$user" PrimaryGroupID "$id_num"
    dscl . -create "/Groups/$user" Password '*'
fi
if ! dscl . -read "/Users/$user" > /dev/null 2>&1; then
    dscl . -create "/Users/$user" UniqueID "$id_num"
    dscl . -create "/Users/$user" PrimaryGroupID "$id_num"
    dscl . -create "/Users/$user" NFSHomeDirectory "$home"
    dscl . -create "/Users/$user" UserShell /usr/bin/false
    dscl . -create "/Users/$user" RealName "Cassy CI runner"
    dscl . -create "/Users/$user" IsHidden 1
    dscl . -create "/Users/$user" Password '*'
fi
install -d -o root -g wheel -m 755 "$root" "$root/bin" "$root/node"
install -d -o "$user" -g "$user" -m 755 "$home" "$home/logs" "$home/cargo-target"

# Pinned Node matching the hosted image, and the pinned runner archive.
if [[ "$("$root/node/bin/node" --version 2> /dev/null)" != "$node_version" ]]; then
    curl -fsSL -o "$root/node.tar.gz" "https://nodejs.org/dist/$node_version/node-$node_version-darwin-arm64.tar.gz"
    echo "$node_sha256  $root/node.tar.gz" | shasum -a 256 -c -
    rm -rf "$root/node" && mkdir "$root/node"
    tar -xzf "$root/node.tar.gz" -C "$root/node" --strip-components 1
    rm "$root/node.tar.gz"
fi
archive="$home/actions-runner.tar.gz"
as_ci curl -fsSL -o "$archive" \
    "https://github.com/actions/runner/releases/download/v$runner_version/actions-runner-osx-arm64-$runner_version.tar.gz"
echo "$runner_sha256  $archive" | shasum -a 256 -c -

# Hosted Linux steps probe Chromium with ldd; otool -L answers the same
# question here, and lists no "not found" library.
printf '#!/bin/sh\nexec /usr/bin/otool -L "$@"\n' > "$root/bin/ldd"
# Second trust boundary, after the runner is assigned: only this repository's
# trusted events (workflow_call reports its caller's event); never a pull request.
cat > "$root/bin/job-started.sh" <<HOOK
#!/bin/bash
case "\$GITHUB_REPOSITORY:\$GITHUB_EVENT_NAME" in
    $repo:push | $repo:merge_group | $repo:schedule | $repo:workflow_dispatch) exit 0 ;;
esac
echo "cas-mac-runner refuses \$GITHUB_EVENT_NAME from \$GITHUB_REPOSITORY (\$GITHUB_REF)" >&2
exit 1
HOOK
chmod 755 "$root/bin/ldd" "$root/bin/job-started.sh"
# ci.yml's macOS Check sets DEVELOPER_DIR to the hosted image's Xcode path.
[[ -e /Applications/Xcode_26.3.app ]] || ln -s /Applications/Xcode-26.3.0.app /Applications/Xcode_26.3.app

host="$(scutil --get LocalHostName)"
for n in $(seq 1 "$slots"); do
    dir="$root/runner-$n" label="$label_prefix-$n"
    plist="/Library/LaunchDaemons/$label.plist"
    launchctl bootout "system/$label" 2> /dev/null || true
    if [[ ! -f "$dir/.runner" ]]; then
        install -d -o "$user" -g "$user" -m 755 "$dir"
        as_ci tar -xzf "$archive" -C "$dir"
        (cd "$dir" && as_ci ./config.sh --unattended --replace --url "https://github.com/$repo" --token "$token" \
            --name "$host-cas-mac-ci-$n" --labels cas-mac-runner --work "$home/work-$n" > /dev/null)
    fi
    as_ci tee "$dir/.path" > /dev/null <<< "$root/bin:$root/node/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin"
    as_ci tee "$dir/.env" > /dev/null <<ENV
LANG=en_US.UTF-8
HOME=$home
CARGO_TARGET_DIR=$home/cargo-target
SCCACHE_SERVER_PORT=$((4300 + n))
ACTIONS_RUNNER_HOOK_JOB_STARTED=$root/bin/job-started.sh
ENV
    as_ci cp "$dir/bin/runsvc.sh" "$dir/runsvc.sh"
    cat > "$plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>$label</string>
  <key>UserName</key><string>$user</string>
  <key>GroupName</key><string>$user</string>
  <key>ProgramArguments</key><array><string>$dir/runsvc.sh</string></array>
  <key>WorkingDirectory</key><string>$dir</string>
  <key>EnvironmentVariables</key>
  <dict>
    <key>ACTIONS_RUNNER_SVC</key><string>1</string>
    <key>HOME</key><string>$home</string>
  </dict>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>ProcessType</key><string>Background</string>
  <key>Nice</key><integer>10</integer>
  <key>LowPriorityIO</key><true/>
  <key>SoftResourceLimits</key><dict><key>NumberOfFiles</key><integer>65536</integer></dict>
  <key>HardResourceLimits</key><dict><key>NumberOfFiles</key><integer>65536</integer></dict>
  <key>StandardOutPath</key><string>$home/logs/runner-$n.log</string>
  <key>StandardErrorPath</key><string>$home/logs/runner-$n.log</string>
</dict>
</plist>
PLIST
    chown root:wheel "$plist"
    chmod 644 "$plist"
    plutil -lint "$plist" > /dev/null
    launchctl bootstrap system "$plist"
done
rm -f "$archive"

# Permission check only: list as the service account, never read contents.
owner_home="$(dscl . -read "/Users/$SUDO_USER" NFSHomeDirectory | awk '{print $2}')"
dsmemberutil checkmembership -U "$user" -G staff
leaks=0
for path in "$owner_home"/.cas "$owner_home"/.claude* "$owner_home"/.codex* "$owner_home"/.ssh "$owner_home"/Library/Keychains; do
    [[ -e "$path" ]] || continue
    if as_ci test -r "$path" || as_ci test -x "$path"; then
        echo "READABLE by $user: $path"; leaks=1
    else
        echo "denied to $user: $(as_ci /bin/ls -ld "$path" 2>&1)"
    fi
done
(( leaks == 0 )) || fail "$user can reach the login user's private files"
echo "installed $slots slots; check: gh api repos/$repo/actions/runners --jq '.runners[] | [.name, .status] | @tsv'"
