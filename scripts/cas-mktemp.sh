#!/usr/bin/env bash

cas_mktemp() {
    local root="${TMPDIR:-/tmp}"
    if [[ "${1:-}" == -d ]]; then
        mktemp -d "${2:-${root%/}/cassy.XXXXXX}"
    else
        mktemp "${1:-${root%/}/cassy.XXXXXX}"
    fi
}
