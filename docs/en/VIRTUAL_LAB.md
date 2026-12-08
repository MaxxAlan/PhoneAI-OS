# Virtual development lab

Goal: develop and validate the operating system without physical hardware purchases or GitHub Actions usage. Linux x86_64 is only the development host. QEMU virt uses software CPU emulation (TCG) and boots the PhoneAI-OS ELF directly, not Linux or Android. No KVM, GPU or nested hardware virtualization required. Existing guest profiles: one Cortex-A53 core, GICv2, 256/512 MiB. Future multicore and peripheral profiles need separate kernel support and tests.

## Reusable toolchain

The image recipe in [infra/virtual/Dockerfile](../../infra/virtual/Dockerfile) uses Rust 1.85.1, aarch64-unknown-none-softfloat, QEMU, binutils, Clang, Make and Python. The Rust version is pinned, while the base image digest and Debian package versions are not yet locked. Record them after provisioning. A connected host is required once to build the image. Subsequent tests use the local image without network or package downloads; alternatively use the native toolchain. No automatic CI run or paid infrastructure deployment is requested.

From repository root:

```sh
bash tools/virtual-env.sh doctor
bash tools/virtual-env.sh prepare
bash tools/virtual-env.sh test
# On a host with the native prerequisites:
bash tools/virtual-env.sh native-test
# Archive and transfer through an authorized trusted channel:
bash tools/virtual-env.sh export phoneai-virtual.tar
bash tools/virtual-env.sh import phoneai-virtual.tar TRUSTED_SHA256
```

The import digest must come from a trusted source, not merely the same untrusted archive. The test runs with no network, no extra capabilities and a writable workspace for build logs. No third-party or paid execution service is provisioned. Results are recorded by tools/offline-check.sh. A successful preflight is not a guest pass.

## Current cloud observation

Linux x86_64 Debian 13; 5.8 GiB reported RAM, about 30 GiB free filesystem space. Clang, readelf and Python available. Rust, Cargo, QEMU ARM64, Docker and Podman missing. DNS/direct downloads from official Rust and Debian endpoints failed. Shell syntax and actual doctor invocation passed their intended checks; doctor returned exit 2 (BLOCKED virtual execution prerequisites). Image build and full guest boot NOT RUN in this host. The recipe does not magically install missing tools. Next acceptance requires a cloud execution environment with package access or a trusted prebuilt toolchain/image plus compatible runtime.

Physical SoC validation remains a later research milestone, not a prerequisite for virtual development. Emulator tests cannot establish real GPU/NPU, thermal, battery or mobile driver performance.

## Restricted-host instruction lab

`bash tools/context-lab.sh` compiles the actual AArch64 vector assembly and interprets its object-code subset using Python, with external dispatch calls replaced by explicit test callbacks. The lab is bounded to the compiled IRQ/synchronous context-frame paths. It does not run the Rust kernel, model the MMU or hardware timer, or emulate a full SoC. It is a supplemental regression check, not a QEMU replacement.

Observed cloud result on source revision 65ae7fe (entry.S Git blob 0ac1b52ac329df1bcf4ff24048ff5e3a2599a564): 120 modeled context switches across three stacks; 3,960 restored register/status values checked; one synchronous exception frame; two negative mutations rejected (invalid opcode and wrong saved register). Object SHA256 9709c52e96031fc4cb4c08c1f87827b0d0f6807ac8d11267f21a83833a0f5fa1. Rust and QEMU remain unavailable; no guest boot was attempted. No Actions run requested.
