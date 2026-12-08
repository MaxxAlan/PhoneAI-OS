# SPDX-License-Identifier: CC0-1.0
FROM rust:1.85.1-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
    qemu-system-arm binutils clang make python3 ca-certificates git \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add aarch64-unknown-none-softfloat --toolchain 1.85.1 \
    && rustc --version && qemu-system-aarch64 --version
ENV RUSTUP_TOOLCHAIN=1.85.1 CARGO_NET_OFFLINE=true CARGO_HOME=/tmp/phoneai-cargo
WORKDIR /workspace
CMD ["bash", "tools/offline-check.sh", "--full"]
