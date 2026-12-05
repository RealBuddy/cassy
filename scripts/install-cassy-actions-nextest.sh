#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/cas-mktemp.sh"

version=0.9.152
asset="cargo-nextest-$version-x86_64-unknown-linux-gnu"
release="https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-$version"
# The downloaded archive and its checksum are kept per version; every run re-checks them
# before extracting, so a missing or damaged cache entry only costs a download.
cache="${RUNNER_TOOL_CACHE:-$HOME/.cache}/cassy-nextest/$version"
destination="$(cas_mktemp -d "${RUNNER_TEMP:?}/nextest.XXXXXX")"
cd "$destination"
if cp -- "$cache/$asset.tar.gz" "$cache/$asset.sha256" . 2>/dev/null && sha256sum --check --status "$asset.sha256"; then
    echo "Using cached nextest $version from $cache"
else
    rm -f -- "$asset.tar.gz" "$asset.sha256"
    curl --proto '=https' -fsSL --retry 3 --retry-all-errors -O "$release/$asset.tar.gz" -O "$release/$asset.sha256"
    sha256sum --check --status "$asset.sha256"
    # Best effort and atomic per file: concurrent lane slots share the cache, and a
    # read-only cache must not fail a job whose download already verified.
    mkdir -p "$cache" 2>/dev/null && for file in "$asset.tar.gz" "$asset.sha256"; do
        cp -- "$file" "$cache/.$file.$$" && mv -f -- "$cache/.$file.$$" "$cache/$file"
    done || true
fi
tar -xzf "$asset.tar.gz" cargo-nextest
rm -- "$asset.tar.gz" "$asset.sha256"
./cargo-nextest --version
printf '%s\n' "${CARGO_HOME:-$HOME/.cargo}/bin" "$destination" >> "${GITHUB_PATH:?}"
