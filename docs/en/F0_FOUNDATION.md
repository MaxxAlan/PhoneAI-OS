# F0 — Foundation 0.1 design baseline

Status: initial specification, C/assembly boot smoke passed, Rust foundation scoped smoke passed on QEMU at 256 and 512 MiB. Decisions selected by technical lead for the first low-cost milestone; subject to review. Hardware-first, no dependency on trained AI, no Linux or Android guest.

## Architecture decisions

| ID | Decision | Rationale |
|---|---|---|
| ADR-001 | ARM64 little-endian, freestanding Rust no_std + minimal assembly; audited C only when required | Explicit ownership and smaller unsafe boundary; portable ARM baseline |
| ADR-002 | QEMU virt first; initially single CPU, GICv2, Cortex-A53, 512 MiB | Repeatable CPU-only build gate; no device purchase |
| ADR-003 | Board-specific boot adapters normalize to internal BootInfo v1 | Avoid assuming identical firmware/boot protocols across phones |
| ADR-004 | DTB-driven discovery with validated board-specific early console fallback | Discover RAM, IRQ, MMIO, topology; do not hardcode mobile registers |
| ADR-005 | 4 KiB pages for initial target, with page granule behind architecture boundary | Simple allocator/MMU; other granules require separate validation |
| ADR-006 | Deterministic hardware policy, resource leases, no LLM dependency | Keep essential services safe and measurable |
| ADR-007 | Original sources CC0; external components keep their own notices/licenses | Do not silently relicense imported code |
| ADR-008 | Direct ELF for first QEMU boot; raw Image/firmware adapters later | Avoid mixing boot handoff contracts |

Rust target proposed: aarch64-unknown-none-softfloat for early kernel until FP/SIMD enable and context management are explicit. Separate inference build profile may use hardware floating point only after ABI and context preservation tests. Rust 1.85.1 and target aarch64-unknown-none-softfloat are pinned. QEMU and package versions are logged but not yet pinned. Source: https://doc.rust-lang.org/stable/rustc/platform-support/aarch64-unknown-none.html

## Planned workspace

```text
arch/aarch64/     entry, exception vectors, MMU, context switch
kernel/           bootinfo, allocator, scheduler, IPC
hal/              interfaces, capability discovery, resource handles
boards/qemu-virt/  boot adapter, console, virtual device profile
soc/              SoC-family-specific controllers
drivers/          UART, IRQ, timer, storage, graphics, accelerators
resource/         accounting, admission, QoS, reclaim
tests/            host unit and guest integration
tools/            build, boot, log verification
```

Paths are proposed, not existing code. First slice: entry + serial + panic; second: validated DTB/BootInfo + memory; third: exceptions/timer/GIC and allocator; fourth: task switch + accounting + CI. SMP follows single-core parity. No networking, NPU, GUI, phone flashing or production model in first boot gate.

## Interfaces and invariants

HAL returns typed results: Ok, Unsupported, Invalid, Busy, Timeout, OutOfMemory, DeviceFault. Hardware handles are scoped and validated. Separate physical address, virtual address, DMA address and byte length types; check arithmetic overflow/alignment. Driver ownership governs register access, barriers, IRQ and DMA cleanup. No runtime scanning unknown MMIO.

URM v0 consumes allocator statistics, per-task CPU time, job queue and memory leases. Accounting invariant: physical pages are free, reserved or allocated, never double counted; reservations and pinned pages cannot be reclaimed; cancellation must release resources. Mock thermal/power data is labelled synthetic.

## Next work

Implement reproducible host toolchain and first ELF serial boot. Then progressively enable gates F01–F10 in [FOUNDATION_ACCEPTANCE](FOUNDATION_ACCEPTANCE.md). The first implementation sprint starts only after the baseline is reviewed; hardware dossiers for non-QEMU devices remain partial.

Implementation note: the initial C/assembly slice passed boot smoke. The current Rust-first revision replaces it with Rust no_std, assembly entry/vectors and no external crates. Single-core EL1 only; physical memory discovery and allocation are bounded to one RAM region up to 512 MiB. MMU, SMP, interrupts and scheduler are still open. The new revision independently passed 5 Rust host tests, 7 language tests and both guest smoke runs; see the acceptance evidence ledger.
