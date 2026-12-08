#!/usr/bin/env bash
# SPDX-License-Identifier: CC0-1.0
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in clang readelf python3; do
    command -v "$tool" >/dev/null || { echo "BLOCKED missing $tool" >&2; exit 2; }
done
mkdir -p build/tensor-lab
clang --target=aarch64-none-elf -march=armv8-a -c arch/aarch64/tensor.S -o build/tensor-lab/tensor.o
python3 tools/tensor-lab.py build/tensor-lab/tensor.o | tee build/tensor-lab/result.log
