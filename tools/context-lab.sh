#!/usr/bin/env bash
# SPDX-License-Identifier: CC0-1.0
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in clang readelf python3; do
    command -v "$tool" >/dev/null || { echo "BLOCKED missing $tool" >&2; exit 2; }
done
mkdir -p build/context-lab
clang --target=aarch64-none-elf -march=armv8-a -c arch/aarch64/entry.S -o build/context-lab/entry.o
python3 tools/context-lab.py build/context-lab/entry.o | tee build/context-lab/result.log
