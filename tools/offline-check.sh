#!/usr/bin/env bash
# SPDX-License-Identifier: CC0-1.0
# No package downloads, GitHub Actions, or external inference services.
set -uo pipefail
cd "$(dirname "$0")/.."
mode=${1:---full}
case "$mode" in --full|--host-only) ;; *) echo 'Usage: bash tools/offline-check.sh [--full|--host-only]' >&2; exit 2;; esac
out=build/offline
mkdir -p "$out" || exit 1
failed=0; blocked=0
report(){ printf '%s %s\n' "$1" "$2" | tee -a "$out/status.txt"; }
: > "$out/status.txt"
if git rev-parse --verify HEAD > "$out/revision.txt" 2>/dev/null; then
    git status --porcelain > "$out/working-tree.txt"
else
    echo 'No Git checkout; record source hashes separately.' > "$out/revision.txt"
fi
run(){ local name=$1; shift; if "$@" > "$out/$name.log" 2>&1; then report PASS "$name"; else report FAIL "$name"; failed=1; fi; }
if command -v python3 >/dev/null; then
    run language python3 -m unittest discover -s language/tests -v
else report BLOCKED language; blocked=1; fi
if command -v clang >/dev/null && command -v readelf >/dev/null; then
    run assembly bash -c 'clang --target=aarch64-none-elf -march=armv8-a -c arch/aarch64/entry.S -o build/offline/entry.o && readelf -h -SW build/offline/entry.o > build/offline/entry-elf.txt && grep -q AArch64 build/offline/entry-elf.txt && grep -Eq "\.text\.vectors +PROGBITS.* 2048$" build/offline/entry-elf.txt'
    run tensor_model bash tools/tensor-lab.sh
    run gguf_native bash tools/gguf-lab.sh
else report SKIPPED assembly_optional; fi
if [[ "$mode" == --host-only ]]; then
    report NOT_RUN rust_and_guest
    (( failed == 0 )) || exit 1
    (( blocked == 0 )) || exit 2
    exit 0
fi
export CARGO_NET_OFFLINE=true RUSTUP_TOOLCHAIN=1.85.1
target=aarch64-unknown-none-softfloat
rust_ok=0
if command -v rustc >/dev/null && command -v cargo >/dev/null && rustc --version 2>/dev/null | grep -q '^rustc 1\.85\.1 '; then
    libdir=$(rustc --print target-libdir --target "$target" 2>/dev/null || true)
    if [[ -n "$libdir" && -d "$libdir" ]] && compgen -G "$libdir/libcore-*.rlib" >/dev/null; then rust_ok=1; fi
fi
if (( rust_ok )); then
    run rust_host cargo test --offline --locked --lib
    run cross_build cargo build --offline --locked --release --target "$target"
else report BLOCKED rust_1_85_1_or_bare_metal_target_missing; blocked=1; fi
if (( rust_ok && failed == 0 )) && command -v readelf >/dev/null && command -v sha256sum >/dev/null; then
    run elf bash -c 'readelf -h -l target/aarch64-unknown-none-softfloat/release/phoneai > build/offline/elf.txt && grep -q AArch64 build/offline/elf.txt && ! grep -q INTERP build/offline/elf.txt && sha256sum target/aarch64-unknown-none-softfloat/release/phoneai > build/offline/sha256.txt'
elif (( rust_ok && failed == 0 )); then report BLOCKED elf_tools; blocked=1; fi
if (( rust_ok && failed == 0 && blocked == 0 )) && command -v qemu-system-aarch64 >/dev/null && command -v timeout >/dev/null; then
    for ram in 256 512; do
        name=guest-$ram
        if timeout 30s qemu-system-aarch64 -machine virt,gic-version=2 -cpu cortex-a53 -m "${ram}M" -smp 1 -nographic -monitor none -semihosting-config enable=on,target=native -kernel "target/$target/release/phoneai" > "$out/$name.log" 2>&1; then
            tr -d '\r' < "$out/$name.log" > "$out/$name.normalized.log"
            log="$out/$name.normalized.log"
            ok=1
            for marker in PHONEAI_BOOT_OK ENTRY_EL=1 EXCEPTION_RECOVERY_OK DTB_VALIDATED ALLOCATOR_OK MMU_ENABLED VM_ALIAS_OK VM_PERMISSION_FAULT_OK VM_UNMAPPED_FAULT_OK FPSIMD_EL1_ENABLED FPSIMD_CONTEXT_OK TENSOR_NEON_PARITY_OK TENSOR_PARITY_CASES=2048 GGUF_INDEX_OK GGUF_DEQUANT_OK GIC_TIMER_OK SCHEDULER_OK QOS_WEIGHTED_OK IPC_FIFO_OK TASK_LIFECYCLE_POLICY_OK URM_LEASE_QUOTA_OK URM_CANCEL_CLEANUP_OK HAL_CAPS_OK IRQ_TICKS=121 TASK_SWITCHES=121 TASK0_SLICES=60 TASK1_SLICES=40 TASK2_SLICES=20 "RAM_BYTES=$((ram*1024*1024))"; do
                grep -Fxq "$marker" "$log" || ok=0
            done
            for task in 0 1 2; do grep -Eq "^TASK${task}_PROGRESS=[1-9][0-9]*$" "$log" || ok=0; done
            grep -Eq '^IPC_RECEIVED=[1-9][0-9]*$' "$log" || ok=0
            if grep -Eq 'BOOT_FAIL|PANIC' "$log"; then ok=0; fi
            if (( ok )); then report PASS "$name"; else report FAIL "$name"; failed=1; fi
        else report FAIL "$name"; failed=1; fi
    done
else report BLOCKED guest_not_run; blocked=1; fi
(( failed == 0 )) || exit 1
(( blocked == 0 )) || exit 2
report PASS full_offline_acceptance
