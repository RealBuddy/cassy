#!/usr/bin/env bash
set -euo pipefail

version=0.9.152
asset="cargo-nextest-$version-x86_64-unknown-linux-gnu"
release="https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-$version"
destination="$(mktemp -d "${RUNNER_TEMP:?}/nextest.XXXXXX")"
cd "$destination"
curl --proto '=https' -fsSL --retry 3 -O "$release/$asset.tar.gz" -O "$release/$asset.sha256"
sha256sum --check --status "$asset.sha256"
tar -xzf "$asset.tar.gz" cargo-nextest
rm -- "$asset.tar.gz" "$asset.sha256"
./cargo-nextest --version
printf '%s\n' "${CARGO_HOME:-$HOME/.cargo}/bin" "$destination" >> "${GITHUB_PATH:?}"
