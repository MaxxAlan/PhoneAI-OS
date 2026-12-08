# Foundation 0.1 acceptance contract

Gates remain pending until build/guest evidence is recorded. No production AI needed. Initial target QEMU virt single core; SMP and physical mobile tests separate. The following thresholds are initial engineering targets selected for CI, not observed results.

| Gate | Required evidence | Pass condition |
|---|---|---|
| F01 | Build log, ELF headers, SHA256 | clean cross-build; AArch64 ELF; no dynamic interpreter or host runtime |
| F02 | Serial boot transcript | explicit kernel boot marker within 30s host timeout; no panic |
| F03 | exception test transcript | EL1, correct vector alignment; controlled exception captured and expected recovery |
| F04 | DTB/reserved map report | correct usable RAM for two configurations (256/512 MiB), no image/DTB/stack overlap |
| F05 | allocator tests | unique aligned pages, reserve preserved, exhaustion safe, free/reuse and double-free detection |
| F06 | timer/IRQ log | monotonic counter and at least 100 acknowledged ticks with no storm |
| F07 | task test | two kernel tasks advance independently through at least 100 switches with preserved register state |
| F08 | HAL probe report | explicit capabilities and unsupported devices; no arbitrary MMIO |
| F09 | accounting report | page totals reconcile; task CPU deltas monotonic; allocation/cancellation cleanup |
| F10 | GitHub Actions | clean build and guest log assertions pass from checkout; failure logs retained |

30s is a preliminary smoke timeout, not boot latency claim. Record toolchain version, machine version, source revision, CPU, RAM, command line, exit status and guest log. F01/F02 first, then F03/F04/F05, F06/F07, F08/F09 and F10. Model-independent gates must pass without weight files. A fake banner or host-only test cannot pass guest gate.

Negative matrix: invalid ELF/boot info, malformed DTB, insufficient RAM, allocator exhaustion, unexpected IRQ, unknown capability, panic and timeout. Fail closed or recover according to documented invariant. Physical boards require separate recovery, boot, thermal/power and peripheral tests.

Initial smoke implementation checks entry EL, DTB magic and serial completion only. This does not satisfy full DTB validation, EL normalization, exception, allocator or scheduling gates.

## Evidence ledger

| Revision | Evidence | Scope |
|---|---|---|
| 973c103 | [Actions run 47990613591](https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47990613591) | F01/F02 initial C/assembly smoke passed; DTB magic and EL1 only; 7 language tests passed |
| 47f8253 | [Actions run 47991878032](https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47991878032) | New Rust cross-build, controlled BRK, DTB memory/reservation parsing and page accounting; PASS for scoped smoke at 256/512 MiB; 5 Rust and 7 language host tests passed |

The new kernel is not presumed to pass based on the previous revision. Full F03–F05 acceptance still requires additional negative cases and limits review. QEMU configurations are not physical hardware benchmarks.

| Gate | Current disposition |
|---|---|
| F01 | PASS — Rust freestanding AArch64 ELF |
| F02 | PASS — 256/512 MiB QEMU smoke |
| F03 | PARTIAL — EL1 vector alignment and controlled BRK recovery verified; additional fault and entry cases pending |
| F04 | PARTIAL — DTB memory sizes and reservations on two QEMU configurations; wider DTB validation pending |
| F05 | PARTIAL — real guest allocation/free/reuse, small-pool exhaustion and host unit tests; full-pool stress pending |
| F06 | PASS (initial QEMU scope) — 120 acknowledged timer IRQs, monotonic counter, both profiles |
| F07 | PASS (initial QEMU scope) — two independent tasks, 120 IRQ-driven switches, checked register sentinels and frame bounds |
| F08–F09 | PARTIAL — QEMU board adapter and coarse counter/page accounting; general HAL capabilities and per-task resource ownership pending |
| F10 | PARTIAL — current CI green, full Foundation gate set not implemented |

No production-ready kernel or physical device claim is made.

New implementation: [kernel execution](KERNEL_EXECUTION.md). [Actions run 47993377008](https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47993377008) on 25a3b7c passed both RAM profiles and all scoped markers. MMU and controlled VM faults passed. F06/F07 are accepted for this two-task QEMU proof only. Broader F03–F05, F08–F10 and production gates remain open.

Task/resource extension under validation: [task policy and resource leases](TASK_RESOURCE.md). F08/F09 remain partial until general capability discovery and actual task-owned resource lifecycle are verified.
