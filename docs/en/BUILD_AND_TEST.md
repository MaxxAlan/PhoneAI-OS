# Build and acceptance

An initial Makefile and CI workflow exist. The first QEMU-only prototype is C/assembly with Clang/LLD; it does not normalize EL, parse DTB beyond magic or implement a scheduler. Host Linux may provide cross-toolchain and QEMU; guest remains freestanding ARM64. Evaluate embodiOS at pinned revision, retain license, validate toolchain and model hashes, create reproducible build and offline boot gate. No flashing until recovery proven.

| Gate | Evidence |
|---|---|
| H0 | Per-SoC dossier, unknowns, board choice and recovery plan |
| K0 | ARM64 ELF build, source/toolchain/model hashes |
| K1 | QEMU boot, real embedded LLM output, scalar/NEON parity |
| R0 | URM allocation/pressure/QoS/timeout mock and QEMU tests |
| G0 | Native framebuffer/touch/compositor, frame deadlines under AI |
| N0 | Native typed tools, consent, task restart |
| M0 | Approved PhoneAI-compatible model release, schema/tokenizer/graph validation and scalar native parity |
| M1 | Core-only, expert-only and separately integrated Core-first routing gates |
| M2 | Expert admission/eviction, failed calls, cancellation, signed upgrade and rollback |
| H1 | Real board boot, drivers, thermals, power, recovery |
| G1 | NTC/fallback quality and memory tests |
| H2 | Smartphone port, full device acceptance |

Production gates remain pending; see CI evidence for individual foundation smoke results. QEMU is not proof of physical mobile performance. Record logs, hashes, commands, configurations and pass/fail/blocked. Define resource/performance thresholds per board before evaluation.

Model-independent gates K0/R0/G0/N0 may proceed with no production checkpoint. K1 may use a clearly labeled inference fixture. M0–M2 require compatible real model artifacts for production acceptance; simulated results never satisfy these gates.

## Personal intelligence and autonomy gates (planned)

| Gate | Evidence |
|---|---|
| P0 | Goal/profile schema, provenance, correction/deletion, cross-profile isolation |
| P1 | Standing permissions, revocation during execution, effect journal and restart |
| P2 | Overnight scheduler simulation, energy budget, foreground preemption and morning artifact report |
| P3 | Real model on device: verified learning pack, incremental project patch, creative plan and partial failure |
| P4 | Independent user studies: learning retention/transfer, project milestones, usefulness, accessibility and sustained hardware performance |

P0–P2 use deterministic fixtures before production weights; P3–P4 require real artifacts and hardware. No gate certifies AGI or guarantees human outcomes. See [PRODUCT_VISION](PRODUCT_VISION.md).

## Foundation 0.1

See [FOUNDATION_ACCEPTANCE](FOUNDATION_ACCEPTANCE.md) for F01–F10 and [ARM64_BOOT](ARM64_BOOT.md) for the proposed boot configuration. All remain NOT RUN. These gates do not require a trained LLM.

Run `make`, `make test`, and `make boot` on a host with the required tools. The QEMU semihosting exit is test-only. Language host tests cover pack loading, lookup and preference policy, not real detection or multilingual model quality.
