#!/usr/bin/env bash
# SPDX-License-Identifier: CC0-1.0
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in clang readelf nm python3; do
    command -v "$tool" >/dev/null || { echo "BLOCKED missing $tool" >&2; exit 2; }
done
mkdir -p build/gguf-lab
clang -std=c11 -Wall -Wextra -Werror -O2 -shared -fPIC kernel/model/gguf.c -o build/gguf-lab/gguf.so
clang --target=aarch64-none-elf -march=armv8-a -mgeneral-regs-only -ffreestanding -fno-builtin -O2 -Wall -Wextra -Werror -c kernel/model/gguf.c -o build/gguf-lab/gguf.o
readelf -h build/gguf-lab/gguf.o | grep AArch64
if [[ -n "$(nm -u build/gguf-lab/gguf.o)" ]]; then echo 'FAIL unexpected ARM dependencies' >&2; exit 1; fi
python3 tools/gguf-lab.py "$(pwd)/build/gguf-lab/gguf.so" | tee build/gguf-lab/result.log
sha256sum build/gguf-lab/gguf.o
