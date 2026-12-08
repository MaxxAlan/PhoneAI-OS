# Implementation roadmap

Foundation work is in progress. Hardware-first, then resource subsystem, then product.

- [ ] H0 Research CPU/GPU/NPU/cache/interconnect/DRAM/PMIC/boot and drivers for each family; create per-SoC dossiers.
- [ ] H1 Select documented edge board and unlockable smartphone candidate; verify recovery.
- [ ] H2 Specify HAL/BSP manifests and mock interfaces; decide kernel/toolchain via ADR.
- [ ] K0 Audit pinned embodiOS; build ARM64 freestanding baseline, boot QEMU offline.
- [ ] R0 Implement page allocator accounting, shared buffer ledger, memory-pressure controller, admission and reclaim.
- [ ] R1 Implement QoS, heterogeneous CPU placement, compute backend broker and thermal/power mock governor.
- [ ] K1 Integrate verified embedded LLM and cancellable jobs; benchmark RAM/latency under pressure.
- [ ] G0 Native framebuffer/compositor/input and clean mobile shell.
- [ ] N0 Native AI interaction ABI, capability broker, durable state.
- [ ] M0 Define independent model release contract and typed plan schema; accept trained Core/expert weights only once available and independently evaluated.
- [ ] M1 Implement native tensor loader and freestanding inference operator parity; integrate Core-first routing with URM.
- [ ] M2 Validate sequential delegation, unavailable expert, load/eviction, pressure, cancellation and signed rollback. Keep host training outside guest.
- [ ] A0 Local memory and preference adaptation with consent/reset.
- [ ] H3 Port actual edge board and mobile drivers, validate power/thermal.
- [ ] G1 NTC asset pipeline and hardware-specific decoder/fallback.
- [ ] H4 Smartphone-specific image and recovery; sustained concurrent AI + UI acceptance.

Do not mark complete without artifacts and test logs. No claimed universal binary or GPU/NPU compatibility.

Parallel development: H/K/R/G/N work does not wait on model training. Use explicit fixture backend until real compatible weights exist. See [implementation strategy](docs/en/IMPLEMENTATION_STRATEGY.md).

## Personal AI product track (parallel with OS foundation)

- [ ] P0 Define profile/goal/interest/skill/project schemas, source provenance and encrypted per-user memory lifecycle.
- [ ] P1 Implement capability grants, revocation, impact classes, effect journal, restart reconciliation and emergency pause.
- [ ] P2 Implement event-driven proactive scheduler with simulated idle/charging/thermal, deadlines, work budget and checkpoint/resume.
- [ ] P3 Implement reviewable artifact staging, morning report, goal/task UI and rollback.
- [ ] P4 Define adaptive learning and creative/project workflow fixtures with verified outputs and tests.
- [ ] P5 Integrate approved production model only when available; test real planning, tool use, uncertainty, autonomy and foreground/overnight workloads on device.
- [ ] P6 Measure user-defined outcomes, learning transfer, project milestones, standby drain, energy/work and sustained performance; iterate without engagement optimization.

P0–P4 do not depend on training. P5–P6 require real evidence. Personal AGI remains the research vision, not a completed milestone.

## F0 baseline and next sprint

- [x] Write initial ARM64 boot, HAL policy, candidate dossiers and F01–F10 design baseline (documentation only).
- [ ] Complete per-SKU hardware dossiers and review architecture decisions; H0 remains open.
- [ ] Pin Rust/QEMU toolchain and build a minimal freestanding ARM64 ELF with serial diagnostics.
- [x] Run initial F01/F02 smoke on QEMU (C/assembly baseline, commit 973c103, Actions run 47990613591).
- [x] Implement Rust migration, EL1 BRK recovery, bounded DTB memory parser and physical page bitmap (commit 47f8253).
- [x] Verify Rust F01/F02 and scoped F03–F05 smoke at 256/512 MiB on QEMU (Actions run 47991878032; 5 Rust and 7 language host tests passed).
- [ ] Expand F03–F05 negative coverage, EL normalization, DTB constraints and full-pool exhaustion before complete acceptance.
- [ ] Implement remaining F03–F10 gates incrementally.

See [F0 foundation](docs/en/F0_FOUNDATION.md), [boot contract](docs/en/ARM64_BOOT.md), [porting matrix](docs/en/SOC_PORTING_MATRIX.md), [acceptance](docs/en/FOUNDATION_ACCEPTANCE.md).

## Universal language subsystem

- [x] Define extensible locale packs and independent UI/conversation/speech/input policy; add 22 draft starter packs and host tests.
- [x] Validate seven initial host language-policy tests and C/assembly ARM64 smoke through CI (run 47990613591).
- [ ] Integrate IANA/CLDR canonicalization, Unicode text shaping, fonts, RTL, input methods and accessibility.
- [ ] Implement local language detection, per-profile adaptive preferences and native language pack installation.
- [ ] Evaluate real AI/ASR/TTS/translation per locale; expand reviewed coverage without a fixed language cap.

First C/assembly boot smoke passed. Rust revision independently passed its own scoped acceptance run. MMU, timer/IRQ and two-task switching now have scoped passing evidence. Next: generalize task and VM ownership, HAL and resource accounting.

## Virtual memory and preemptive scheduling sprint

- [x] Implement QEMU-only EL1 stage-1 MMU, code/data permissions and dynamic alias mapping.
- [x] Implement controlled permission and translation fault probes with exact ESR/FAR/ELR checks.
- [x] Implement GICv2 board adapter, physical generic timer and two-task preemptive context switching.
- [x] Verify this revision on both QEMU RAM profiles (25a3b7c, Actions run 47993377008: 120 IRQs/switches per profile, MMU and VM fault probes, 5 Rust and 7 language host tests).
- [ ] Expand to per-address-space map ownership, stack guards, task lifecycle, IRQ routing, SMP and FP/SIMD context before production use.

## Task policy and resource ownership sprint

- [x] Implement bounded weighted scheduler policy, task lifecycle transitions and FIFO mailbox.
- [x] Connect weighted scheduling and nonblocking IPC to three actual preempted EL1 workloads.
- [x] Implement physical-page lease ownership, quota, stale-handle rejection and cancellation cleanup; test with guest allocator.
- [x] Previous GitHub Actions run 47995673813 completed successfully on acd6bb8; no new Actions run requested.
- [ ] Implement actual blocking/wakeup/exit dispatch, dynamic task stacks, guard pages, EL0 address spaces and syscall permissions.
- [ ] Generalize HAL capability probing and resource accounting; shared leases, pressure and accelerator support remain open.

## Offline validation

- [x] Add host-only and full offline acceptance runner; disable automatic Actions triggers while quota is constrained.
- [x] Cloud host: verify the assembly and 24 language source/data files against Git blob IDs, compile AArch64 assembly and run seven language tests.
- [ ] Provision pinned Rust 1.85.1, aarch64-unknown-none-softfloat target and QEMU on a network-independent cloud host; current cloud lacks these and cannot resolve GitHub.
- [ ] Run full offline guest acceptance; record logs before marking subsequent kernel changes verified.

## Virtual-only development infrastructure

- [x] Define a reusable development image and offline QEMU launcher, with hash-checked image import/export.
- [x] Run cloud preflight; Clang, readelf and Python present; Rust, Cargo, QEMU, Docker and Podman absent. Exit 2 (BLOCKED).
- [ ] Provision the image on an accessible execution host; run both guest RAM profiles offline. No physical hardware purchase is a prerequisite for Foundation.

- [x] Add restricted-host ARM64 context instruction lab; compile the hash-verified source and verify 120 modeled context switches, one sync frame and two negative mutations. This is not full guest acceptance.

## FP/SIMD context sprint (feature branch)

- [x] Implement eager save/restore of all 32 128-bit vector registers and FPCR/FPSR; define checked Rust frame layout.
- [x] Compile actual AArch64 exception assembly and pass 120 modeled context switches, 8,040 register/status comparisons, synchronous frame and three negative mutations in restricted-host lab.
- [ ] Cross-compile Rust integration and verify actual QEMU EL1 enablement and task vector/control sentinels on both RAM profiles; do not merge into main before full offline acceptance.
- [ ] Benchmark eager context overhead and consider safe lazy/context-on-demand policy; SVE/SME, EL0 and SMP remain separate gates.

## Native integer tensor primitives (feature branch)

- [x] Add Rust scalar INT8/Q4×Q8 reference APIs and ARMv8-A baseline NEON dot product assembly.
- [x] Compile tensor assembly and execute its instruction subset in the restricted-host lab: 10,037 INT8 and 4,096 packed-Q4 fixture comparisons; two negative mutations rejected.
- [ ] Compile Rust scalar/wrapper integration and run 2,048 actual scalar/NEON parity checks in each QEMU guest profile.
- [ ] Implement scale application, quantized model loader, tensor matrix operators and numerical/performance validation. No real model execution yet.

## Restricted GGUF and scaled dequantization (feature branch)

- [x] Implement bounded little-endian GGUF v3 tensor index and exact Q4_0/Q8_0 FP16-scale dequantization in a small freestanding C module; compile native x86_64 and ARM64.
- [x] Run native C tests: 2 valid fixtures, 16 negative cases, 488 truncations, 10,000 input mutations with bounds invariants, 4,063,232 bit-exact binary32 comparisons, 3 decoder negatives.
- [ ] Verify Rust FFI, archive link and guest acceptance on 256/512 MiB when the pinned Rust/QEMU toolchain is available.
- [ ] Add streaming/storage, architecture and tokenizer metadata validation, signed model admission, Q4_K/Q8 variants, matrix operators and inference graph. Do not load production models before those gates.
