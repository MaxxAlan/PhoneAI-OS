#!/usr/bin/env bash
# SPDX-License-Identifier: CC0-1.0
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
image=phoneai-virtual:rust-1.85.1
engine=${CONTAINER_ENGINE:-}
if [[ -z "$engine" ]]; then
    for candidate in docker podman; do
        if command -v "$candidate" >/dev/null; then engine=$candidate; break; fi
    done
fi
if [[ -n "$engine" && "$engine" != docker && "$engine" != podman ]]; then
    echo 'Invalid container engine (use docker or podman)' >&2; exit 2
fi
require_engine(){
    if [[ -z "$engine" ]] || ! command -v "$engine" >/dev/null || ! "$engine" info >/dev/null 2>&1; then
        echo 'BLOCKED container engine unavailable' >&2; exit 2
    fi
}
require_image(){
    require_engine
    if ! "$engine" image inspect "$image" >/dev/null 2>&1; then
        echo 'BLOCKED image absent; prepare or import the verified image first' >&2; exit 2
    fi
}
case "${1:-doctor}" in
    doctor)
        uname -sm
        for tool in clang readelf python3 rustc cargo qemu-system-aarch64 docker podman; do
            if command -v "$tool" >/dev/null; then printf 'FOUND %s\n' "$tool"; else printf 'MISSING %s\n' "$tool"; fi
        done
        ready=0
        if [[ -n "$engine" ]] && "$engine" info >/dev/null 2>&1 && "$engine" image inspect "$image" >/dev/null 2>&1; then
            echo 'FOUND local development image'; ready=1
        fi
        if command -v rustc >/dev/null && command -v cargo >/dev/null && command -v qemu-system-aarch64 >/dev/null; then
            if RUSTUP_TOOLCHAIN=1.85.1 rustc --version 2>/dev/null | grep -q '^rustc 1\.85\.1 '; then
                libdir=$(RUSTUP_TOOLCHAIN=1.85.1 rustc --print target-libdir --target aarch64-unknown-none-softfloat 2>/dev/null || true)
                if [[ -n "$libdir" && -d "$libdir" ]] && compgen -G "$libdir/libcore-*.rlib" >/dev/null; then
                    echo 'FOUND native Rust target and QEMU'; ready=1
                fi
            fi
        fi
        if (( ready == 0 )); then echo 'BLOCKED virtual execution prerequisites'; exit 2; fi
        echo 'Preflight only; no boot acceptance implied'
        ;;
    prepare)
        require_engine
        # Explicit provisioning step: requires network access and package downloads.
        "$engine" build --pull -t "$image" -f infra/virtual/Dockerfile infra/virtual
        ;;
    test)
        require_image
        "$engine" run --rm --pull=never --network=none --cap-drop=ALL --security-opt=no-new-privileges --user "$(id -u):$(id -g)" --mount "type=bind,src=$root,dst=/workspace" "$image" bash tools/offline-check.sh --full
        ;;
    native-test)
        bash tools/offline-check.sh --full
        ;;
    export)
        require_image
        file=${2:?Provide an output image archive path}
        "$engine" save -o "$file" "$image"
        sha256sum "$file" > "$file.sha256"
        ;;
    import)
        require_engine
        file=${2:?Provide an image archive path}
        # The expected digest must be obtained through a trusted channel.
        expected=${3:?Provide the trusted SHA-256 digest}
        [[ "$expected" =~ ^[0-9a-fA-F]{64}$ ]] || exit 2
        actual=$(sha256sum "$file"); actual=${actual%% *}
        [[ "${actual,,}" == "${expected,,}" ]] || { echo 'FAIL archive hash mismatch' >&2; exit 1; }
        "$engine" load -i "$file"
        require_image
        ;;
    *) echo 'Usage: bash tools/virtual-env.sh {doctor|prepare|test|native-test|export FILE|import FILE SHA256}' >&2; exit 2;;
esac
