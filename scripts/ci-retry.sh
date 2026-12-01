#!/usr/bin/env bash
set -eu

for delay in 1 2 4; do
  if "$@"; then
    exit 0
  fi
  sleep "$delay"
done
exec "$@"
