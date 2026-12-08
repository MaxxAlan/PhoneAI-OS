# EL1 virtual memory and task execution

Initial implementation passed QEMU acceptance on revision 25a3b7c. QEMU virt, Cortex-A53, GICv2, one CPU, EL1 and 256/512 MiB only.

## Memory

39-bit TTBR0 address space with 4 KiB translation granule; TTBR1 disabled. Identity map RAM with 2 MiB blocks, split the image block into 4 KiB pages for read-only executable text, read-only NX rodata and RW NX data. Device mappings for the two QEMU UART/GIC windows use Device-nGnRnE. No EL0 access, WXN enabled. Static tables are included in reserved image memory. The VM test allocates one physical page, maps a separate virtual alias, checks coherence via read/write, changes permissions with break-before-make and TLB invalidation, checks exact permission and translation faults, unmaps and frees without accounting drift.

Limitations: one address space, one dynamic alias slot, no general map/unmap API or user processes; no guard pages, no DTB no-map enforcement, no physical-device support. Identity mappings of ordinary RAM are RW NX; alias read-only is not a global physical-page ownership claim. Fault recovery accepts only the controlled probe instructions and expected syndrome/address; other faults fail.

## Interrupt and scheduler

QEMU board-specific GICv2 distributor/CPU interface and nonsecure physical timer PPI 30. Read architectural counter/frequency, arm deadline, acknowledge, validate IRQ, rearm or stop timer and EOI. Two tasks have separate 16 KiB stacks, counters and register sentinels. IRQ entry saves x0–x30, ELR and SPSR on current stack; Rust selects next saved frame; assembly restores and eret. The first IRQ saves the boot frame, and IRQ 120 stops the test and resumes boot. Counter monotonicity, frame bounds, sentinel preservation and task progress are checked on every task IRQ. Runtime counter deltas are coarse elapsed counter ticks, not exact task CPU time.

No FP/SIMD, EL0, SMP, arbitrary task creation, priorities, IPC, blocking/wakeup or general IRQ dispatch. This is an initial two-task preemption proof, not a production scheduler.

References: https://www.qemu.org/docs/master/system/arm/virt.html ; https://github.com/qemu/qemu/blob/master/hw/arm/virt.c ; https://support.arm.com/documentation/ddi0601/2024-06/AArch64-Registers/TCR-EL1--Translation-Control-Register--EL1-

## Acceptance

Both RAM profiles must report MMU_ENABLED, VM_ALIAS_OK, VM_PERMISSION_FAULT_OK, VM_UNMAPPED_FAULT_OK, IRQ_TICKS=120, TASK_SWITCHES=120, nonzero independent task progress, GIC_TIMER_OK, SCHEDULER_OK and PHONEAI_BOOT_OK. Host tests from the previous revision must still pass. No emulator timing is a physical performance benchmark.

## Observed results

Source: [Foundation run 47993377008](https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47993377008); job 147230749041, successful on 2026-12-08. First attempt failed compile (E0133); corrected raw stack addresses in 25a3b7c before acceptance.

| Metric | 256 MiB | 512 MiB |
|---|---:|---:|
| Free pages before VM test | 65,234 | 130,770 |
| Reserved pages | 302 | 302 |
| Counter frequency (Hz) | 62,500,000 | 62,500,000 |
| Acknowledged timer IRQs | 120 | 120 |
| Context switches | 120 | 120 |
| Task 0 elapsed counter ticks | 37,785,081 | 37,749,407 |
| Task 1 elapsed counter ticks | 37,142,428 | 37,104,768 |
| VM alias, RO and unmapped fault probes | PASS | PASS |
| Final boot marker | PASS | PASS |

Five Rust host tests and seven language tests passed. Task loop counts and counter deltas are emulator observations, not chip throughput measurements. Reserved pages include the kernel, tables, stacks and boot regions; they are not full OS RAM use.
