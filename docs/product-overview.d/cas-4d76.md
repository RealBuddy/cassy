## Core Concepts

A push to `main` compiles cas once: its suite archive builds on one soundwave
`cas-ci-32core` slot with a warm, incremental target directory while that slot
is idle. While another run holds the slot, or the slot is offline, the push
builds the archive on a hosted runner at once, so no push waits on the slot.
The doctests, Clippy and macOS Check jobs no longer exist; the release gate
runs doctests itself and Release Prebuild proves macOS.
