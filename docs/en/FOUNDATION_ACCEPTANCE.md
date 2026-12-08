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
| 47f8253 | [Actions run 47991878032](https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47991878032) | New Rust cross-build, controlled BRK, DTB memory/reservation parsing and page accounting; result pending at documentation time |

The new kernel is not presumed to pass based on the previous revision. Full F03–F05 acceptance still requires additional negative cases and limits review. QEMU configurations are not physical hardware benchmarks.
