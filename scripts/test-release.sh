#!/usr/bin/env bash
set -euo pipefail
# A git hook (the pre-push fast rows) exports GIT_DIR and friends. A fixture
# `git init` would then reinitialise the real repository (cas-f95b), so drop
# every repository-local git variable before touching a fixture repository.
# shellcheck disable=SC2046
unset $(git rev-parse --local-env-vars)

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
ok() { printf 'ok   %s\n' "$1"; pass=$((pass + 1)); }
bad() { printf 'FAIL %s\n' "$1"; fail=$((fail + 1)); }
check() { if eval "$1"; then ok "$2"; else bad "$2"; fi; }

mkdir -p "$tmp/bin"
cat >"$tmp/bin/gh" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"${FAKE_GH_LOG:?}"
state="${FAKE_GH_STATE:?}"
case "$1 $2" in
  "repo view") echo example/repo ;;
  "release view") exit 1 ;;
  "release create") ;;
  "api repos/"*)
    if [[ "$2" == */pulls ]]; then echo '{}'
    elif [[ "${FAKE_MAIN_CI:-green}" == missing ]]; then echo '[{"check_runs":[]}]'
    else
      sha="$(git rev-parse origin/main)"
      jq -cn --arg sha "$sha" --arg result "${FAKE_MAIN_CI:-success}" \
        '[{check_runs:[{name:"Fast Validation",head_sha:$sha,status:"completed",conclusion:(if $result == "green" then "success" else $result end)}]}]'
    fi ;;
  "pr list") [[ -f "$state/pr" ]] && cat "$state/pr" || true ;;
  "pr create") echo 77 >"$state/pr"; echo https://example.test/pull/77 ;;
  "pr edit") ;;
  "pr merge") [[ "${FAKE_MERGE_EXIT:-0}" == 0 ]] && touch "$state/admitted"; exit "${FAKE_MERGE_EXIT:-0}" ;;
  "pr checks") cat "${FAKE_PR_CHECKS_JSON:?}" ;;
  "api graphql")
    if [[ -n "${FAKE_PR_STATE_JSON:-}" ]]; then cat "$FAKE_PR_STATE_JSON"
    elif [[ -f "$state/admitted" ]]; then echo '{"state":"OPEN","autoMergeRequest":null,"mergeQueueEntry":{"state":"QUEUED"}}'
    else echo '{"state":"OPEN","autoMergeRequest":null,"mergeQueueEntry":null}'; fi | jq --argjson config "${FAKE_QUEUE_CONFIG:-$(printf '%s' '{"maximumEntriesToMerge":1,"mergingStrategy":"ALLGREEN"}')}" '. + {queueConfiguration: $config}' ;;
  *) echo "unexpected fake gh invocation: $*" >&2; exit 2 ;;
esac
EOF
chmod +x "$tmp/bin/gh"

cat >"$tmp/bin/cas" <<'EOF'
#!/usr/bin/env bash
printf '%s\n' "$*" >>"${FAKE_CAS_LOG:?}"
[[ "$1 $2" == 'gates record-refusal' ]]
EOF
chmod +x "$tmp/bin/cas"
export CAS_BIN="$tmp/bin/cas" FAKE_CAS_LOG="$tmp/cas.log"
unset CAS_ROOT

export GH_BIN="$tmp/bin/gh"
export FAKE_GH_LOG="$tmp/gh.log"
export FAKE_GH_STATE="$tmp/state"
export RELEASE_DATE=2026-10-15
export GIT_AUTHOR_NAME=Test GIT_AUTHOR_EMAIL=test@example.com
export GIT_COMMITTER_NAME=Test GIT_COMMITTER_EMAIL=test@example.com
mkdir -p "$FAKE_GH_STATE"
export FAKE_PR_CHECKS_JSON="$tmp/checks-green.json"
echo '[{"name":"Scoped Validation (fast)","bucket":"pass","link":"https://example.test/actions/runs/1/job/11"},{"name":"Scoped Validation (factory/PR)","bucket":"skipping","link":"https://example.test/actions/runs/1/job/12"}]' >"$FAKE_PR_CHECKS_JSON"

crates=(cas-types cas-search cas-store cas-core cas-mcp)

write_tree() {
    local root="$1" version="$2" crate
    mkdir -p "$root/cas-cli" "$root/scripts" "$root/docs/release-notes"
    printf '[package]\nname = "cas"\nversion = "%s"\n\n[dependencies]\nserde = "1"\n' "$version" \
        >"$root/cas-cli/Cargo.toml"
    {
        printf 'version = 4\n\n'
        printf '[[package]]\nname = "cas"\nversion = "%s"\n\n' "$version"
        for crate in "${crates[@]}"; do
            mkdir -p "$root/crates/$crate"
            printf '[package]\nname = "%s"\nversion = "%s"\n' "$crate" "$version" >"$root/crates/$crate/Cargo.toml"
            printf '[[package]]\nname = "%s"\nversion = "%s"\n\n' "$crate" "$version"
        done
        printf '[[package]]\nname = "cas-diffs"\nversion = "0.1.0"\n'
    } >"$root/Cargo.lock"
    cat >"$root/CHANGELOG.md" <<EOF2
# Changelog

## [Unreleased]

### Fixed — Releases

- **Release preparation** — Prepare from main.

## [$version] - 2026-10-14

- The base release.
EOF2
    cp "$script_dir/release.sh" "$script_dir/release_changelog.py" "$script_dir/release-train-announce.py" "$script_dir/github_queue_health.py" "$script_dir/github-queue-health.graphql" "$script_dir/classify-ci-diff.sh" "$script_dir/doc-fragments.py" "$script_dir/find-release-prebuild.sh" "$root/scripts/"
    # Real, dependency-free npm boundary: the fixture build embeds the crate
    # version just as Commander's Vite config does. No npm/Git calls are mocked.
    mkdir -p "$root/hub-web/dist"
    printf 'base styles\n' >"$root/hub-web/dist/app.css"
    printf '{"name":"release-web-fixture","version":"1.0.0","private":true,"scripts":{"build":"node build.cjs"}}\n' >"$root/hub-web/package.json"
    printf '{"name":"release-web-fixture","version":"1.0.0","lockfileVersion":3,"packages":{"":{"name":"release-web-fixture","version":"1.0.0"}}}\n' >"$root/hub-web/package-lock.json"
    cat >"$root/hub-web/build.cjs" <<'JS'
const fs = require('node:fs');
const version = /^version = "([^"]+)"/m.exec(fs.readFileSync('../cas-cli/Cargo.toml', 'utf8'))[1];
const sources = fs.readdirSync('..').filter(name => name.endsWith('.txt')).sort().map(name => ({ name, content: fs.readFileSync(`../${name}`, 'utf8') }));
fs.mkdirSync('dist', { recursive: true });
fs.writeFileSync('dist/app.js', `const version = "${version}";\nconst sources = ${JSON.stringify(sources)};\n`);
JS
    echo base >"$root/app.txt"
    (cd "$root/hub-web" && node build.cjs)
}

write_valid_draft() {
    local path="$1" name="${1##*/}"
    name="${name%.md}" # a file name in the body would trip the hub's unattached-file rule
    cat >"$path" <<'EOF2'
```text
*Live on production — User — Cassy v{{VERSION}}*
Was: DRAFT_NAME release notes were harder to use. → Now: this release is easier to use.
```

```text
• *Clearer flow* — The release is easier to follow.
```

```text
*Live on production — Dev — Cassy v{{VERSION}}*
Was: release prep lacked one check. → Now: release prep runs it before the PR.
```

```text
• *Release check* — The release cut validates the draft before publishing.
```
EOF2
    sed "s/DRAFT_NAME/$name/" "$path" > "$path.tmp" && mv "$path.tmp" "$path"
}

git init --quiet --bare -b main "$tmp/origin.git"
git init --quiet -b main "$tmp/seed"
write_tree "$tmp/seed" 9.99.0
git -C "$tmp/seed" add -A
git -C "$tmp/seed" commit --quiet -m base
git -C "$tmp/seed" remote add origin "$tmp/origin.git"
git -C "$tmp/seed" push --quiet origin main
git -C "$tmp/seed" tag -a v9.99.0 -m v9.99.0
git -C "$tmp/seed" push --quiet origin v9.99.0

run() { (cd "$1" && shift && ./scripts/release.sh "$@"); }
fixture() {
    git clone --quiet "$tmp/origin.git" "$1"
    write_valid_draft "$tmp/notes.md"
    export FAKE_GH_STATE="$1/.git/fake-gh"
    mkdir -p "$FAKE_GH_STATE"
    : >"$FAKE_GH_LOG"
    : >"$FAKE_CAS_LOG"
}

fixture "$tmp/release"
main="$(git -C "$tmp/release" rev-parse HEAD)"
run "$tmp/release" --hotfix --notes "$tmp/notes.md" >"$tmp/release.log" 2>&1 || { cat "$tmp/release.log"; exit 1; }
check '[[ "$(git -C "$tmp/release" branch --show-current)" == release/v9.99.1 ]] && [[ "$(git -C "$tmp/release" rev-parse HEAD^)" == "$main" ]]' 'release commit starts from exact green main'
prepared_version="$(python3 -c 'import sys,tomllib;print(tomllib.load(open(sys.argv[1],"rb"))["package"]["version"])' "$tmp/release/cas-cli/Cargo.toml")"
check '[[ "$prepared_version" == 9.99.1 ]] && grep -q 9.99.1 "$tmp/release/hub-web/dist/app.js"' 'version and embedded Commander assets agree'
check '[[ "$(git -C "$tmp/origin.git" rev-parse refs/heads/release/v9.99.1)" == "$(git -C "$tmp/release" rev-parse HEAD)" ]] && grep -q "^pr create --base main --head release/v9.99.1 " "$FAKE_GH_LOG" && [[ "$(grep -c "^pr merge " "$FAKE_GH_LOG")" == 1 ]]' 'release branch pushed and admitted through main queue once'
check '[[ "$(cat "$tmp/release/.git/cas/release-branch")" == release/v9.99.1 ]]' 'worker guards get the computed release branch'
prepared="$(git -C "$tmp/release" rev-parse HEAD)"
run "$tmp/release" --hotfix --notes "$tmp/notes.md" >"$tmp/retry.log" 2>&1 || { cat "$tmp/retry.log"; exit 1; }
check '[[ "$(git -C "$tmp/release" rev-parse HEAD)" == "$prepared" ]] && [[ "$(grep -c "^pr merge " "$FAKE_GH_LOG")" == 1 ]]' 'prepared retry neither commits nor enqueues twice'

for result in failure missing; do
    fixture "$tmp/$result"
    before="$(git -C "$tmp/$result" rev-parse HEAD)"
    status=0
    FAKE_MAIN_CI="$result" run "$tmp/$result" --hotfix --notes "$tmp/notes.md" >"$tmp/$result.log" 2>&1 || status=$?
    check '[[ "$status" != 0 ]] && [[ "$(git -C "$tmp/$result" rev-parse HEAD)" == "$before" ]] && [[ "$(git -C "$tmp/$result" branch --show-current)" == main ]] && ! grep -Eq "^pr (create|merge) " "$FAKE_GH_LOG"' "$result main CI refuses before branch, commit or PR mutation"
done
fixture "$tmp/source"
git -C "$tmp/source" checkout --quiet -b factory/source
status=0
run "$tmp/source" --hotfix --notes "$tmp/notes.md" >"$tmp/source.log" 2>&1 || status=$?
check '[[ "$status" != 0 ]] && ! grep -Eq "^pr (create|merge) " "$FAKE_GH_LOG"' 'delivery branch cannot cut a release'

fixture "$tmp/queue-refusal"
status=0
FAKE_MERGE_EXIT=1 run "$tmp/queue-refusal" --version 9.99.2 --notes "$tmp/notes.md" >"$tmp/queue-refusal.log" 2>&1 || status=$?
check '[[ "$status" != 0 ]] && [[ "$(git -C "$tmp/queue-refusal" branch --show-current)" == release/v9.99.2 ]]' 'queue refusal preserves prepared branch for retry'
run "$tmp/queue-refusal" --version 9.99.2 --notes "$tmp/notes.md" >"$tmp/queue-retry.log" 2>&1 || { cat "$tmp/queue-retry.log"; exit 1; }
check '[[ "$(git -C "$tmp/queue-refusal" rev-list --count origin/main..HEAD)" == 1 ]]' 'queue retry reuses the version commit'

git -C "$tmp/release" checkout --quiet main
git -C "$tmp/release" merge --quiet --no-ff -m 'queue landing' release/v9.99.1
git -C "$tmp/release" push --quiet origin main
landed="$(git -C "$tmp/release" rev-parse HEAD)"
export FAKE_GH_STATE="$tmp/release/.git/fake-gh"
mkdir -p "$tmp/assets"
printf 'linux fixture\n' >"$tmp/assets/cas-x86_64-unknown-linux-gnu.tar.gz"
printf 'macos fixture\n' >"$tmp/assets/cas-aarch64-apple-darwin.tar.gz"
(cd "$tmp/release" && GITHUB_REPOSITORY=example/repo "$script_dir/release-publish.sh" \
    --version 9.99.1 --sha "$landed" --assets "$tmp/assets" --notes-out "$tmp/published.md") >"$tmp/publish.log" 2>&1 || { cat "$tmp/publish.log"; exit 1; }
check '[[ "$(git -C "$tmp/origin.git" rev-parse "refs/tags/v9.99.1^{}")" == "$landed" ]] && grep -q "^release create v9.99.1 " "$FAKE_GH_LOG"' 'publisher tags and publishes the landed main commit'

printf '\n%s passed, %s failed\n' "$pass" "$fail"
test "$fail" -eq 0
