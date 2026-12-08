# Build and acceptance

An initial Makefile and CI workflow exist. The initial C/assembly prototype passed QEMU smoke; the current version is Rust no_std plus AArch64 assembly. It accepts EL1 only, parses a bounded subset of DTB memory/reservations, implements a single-owner physical bitmap allocator, and implements initial EL1 MMU, GICv2 timer preemption and bounded IPC. Host Linux may provide cross-toolchain and QEMU; guest remains freestanding ARM64. Evaluate embodiOS at pinned revision, retain license, validate toolchain and model hashes, create reproducible build and offline boot gate. No flashing until recovery proven.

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

See [FOUNDATION_ACCEPTANCE](FOUNDATION_ACCEPTANCE.md) for F01–F10 and [ARM64_BOOT](ARM64_BOOT.md) for the proposed boot configuration. See the evidence ledger for revision-specific results. These gates do not require a trained LLM.

Run `make`, `make test`, and `make boot` on a host with the required tools. The QEMU semihosting exit is test-only. Language host tests cover pack loading, lookup and preference policy, not real detection or multilingual model quality.

## Rust foundation revision

Install Rustup with access to the pinned toolchain and target, GNU Make, Python 3, QEMU ARM64 and binutils. `make test` runs Rust host unit tests and language tests. `make` builds the freestanding ELF; `make boot RAM=256` or `make boot RAM=512` runs the guest smoke. The current CI checks recovery from a controlled BRK, RAM size, reservation-safe allocation and freeing. A passing result does not imply arbitrary DTB support, EL2 normalization, full allocator concurrency, or real hardware support.

Baseline evidence: https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47990613591 (C/assembly smoke and seven language tests passed). Rust revision: https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47991878032 (completed successfully; 5 Rust host tests, 7 language host tests, 256/512 MiB QEMU smoke).

Guest evidence: 256 MiB: 65,250 free pages, 286 reserved; 512 MiB: 130,786 free pages, 286 reserved. Both reported EL1, EXCEPTION_RECOVERY_OK, DTB_VALIDATED, ALLOCATOR_OK and PHONEAI_BOOT_OK. The guest exhaustion check uses a two-page fixture; no full physical-pool stress, MMU, interrupt scheduling or real device acceptance yet.

The current execution sprint adds EL1 MMU, alias mapping/protection faults and a two-task GICv2 timer-driven preemption proof. CI validated 120 interrupts/switches on both RAM profiles in revision 25a3b7c. See [kernel execution](KERNEL_EXECUTION.md). Previous evidence applies to its exact revision only.

## Execution sprint evidence

[Actions run 47993377008](https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47993377008) passed cross-build, five Rust host tests, seven language host tests and both guest runs. First attempt (e0f4e0b, run 47993258163) failed Rust compilation because a mutable static field projection required unsafe; fix 25a3b7c uses raw aligned stack addresses. The passing revision checks EL1 MMU activation, alias coherence, permission/translation fault recovery, timer monotonicity and 120 IRQ-driven switches per profile. Both tasks advanced independently and register sentinels survived. No general-purpose scheduler, SMP, userspace, or hardware performance claim.

## Offline development (Actions quota constrained)

Run `bash tools/offline-check.sh --host-only` for language tests and optional ARM64 assembly compilation. Run `bash tools/offline-check.sh --full` for locked offline Rust host tests, freestanding cross-build, ELF checks and both guest RAM profiles. Exit codes: 0 for requested scope passed, 1 for failure, 2 for blocked prerequisites. Host-only is never a full kernel pass. Logs are stored in `build/offline/`. Full mode requires preinstalled Rust 1.85.1, the aarch64-unknown-none-softfloat target, QEMU ARM64, binutils, Python and coreutils. The runner does not install or download packages. GitHub Actions is now manual-only; no automatic push/PR runs. See [offline evidence](OFFLINE_VALIDATION.md).

## Virtual-only development

See [virtual lab](VIRTUAL_LAB.md). Software-emulated ARM64 is the required Foundation target; no physical phone, ARM server, GPU or KVM is required. The development image recipe is available but has not been built in the current restricted cloud host.
