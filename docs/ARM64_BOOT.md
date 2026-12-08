# ARM64 boot contract v1

Design specification only. Target QEMU virt with direct ELF, not a Linux guest. QEMU documents that direct bare-metal boot provides DTB at RAM start 0x40000000; non-ELF -kernel images using its Linux boot protocol instead receive DTB pointer in x0. Do not conflate the two. Reference: https://www.qemu.org/docs/master/system/arm/virt.html

## Boot adapter

Direct ELF: initial proposed link base 0x40200000 (validate against DTB total size and ELF program segments before boot); reserve DTB, image, stack, page tables and firmware ranges before allocator use. The board adapter supplies DTB address explicitly. Raw Image/firmware adapters use their documented handoff and normalize it; do not blindly dereference x0. Example raw protocol reference: https://www.kernel.org/doc/html/v6.8/arch/arm64/booting.html (protocol only, no Linux dependency).

Internal BootInfo v1 fields: ABI version, board ID, CPU entry EL, DTB physical range, image range, stack range, memory map (base,length,type), reserved ranges, CPU topology, console descriptor, IRQ/timer descriptor, firmware-call conduit and supported features. Fixed-width integers, checked ranges, no untrusted raw pointers after validation. Memory regions sorted and non-overlapping after normalization; subtract reserved ranges with checked arithmetic. Invalid map stops with diagnostic.

## Entry sequence

1. Mask IRQ/FIQ; establish primary-core ownership and aligned stack; do not allow secondary cores to use shared stack.
2. Read CurrentEL; normalize supported EL2 entry to EL1 with correct trap/timer configuration and eret, accept supported EL1 entry; reject unsupported EL. No attempt to bypass EL3 firmware.
3. Clear BSS, initialize early serial, install aligned exception vectors, capture ESR/FAR/ELR/SPSR on faults.
4. Validate DTB header, totalsize, offsets, structure/string bounds and memory nodes; preserve reservations and normalize BootInfo.
5. Initialize physical page allocator from usable ranges; create stage-1 translations with explicit normal/device attributes, NX device/data and W^X code. Enable MMU/cache with required barriers and validate mapped addresses.
6. Configure generic timer and GIC based on discovered topology; test acknowledge/end of interrupt and rearm before unmasking. Verify one-shot then periodic ticks.
7. Start scheduler, task stacks and resource accounting. Preserve callee-saved registers and FP/SIMD state if enabled. Secondary cores via documented PSCI/board adapter only after UP gates.

## Proposed smoke configuration (not run)

```sh
qemu-system-aarch64 -machine virt,gic-version=2 -cpu cortex-a53 \
  -m 512M -smp 1 -nographic -monitor none -kernel build/phoneai.elf
```

Pin actual QEMU version and compatible versioned machine for CI. Guest ELF must be freestanding with no dynamic interpreter. Log build ID, board, entry EL, DTB validation, usable/reserved RAM, exception/timer/task results. Use a host timeout and explicit success marker, never treat timeout or a printed banner alone as PASS.

Negative gates: malformed DTB, overlapping reservations, unsupported EL/IRQ configuration, allocation exhaustion, deliberate controlled exception, duplicate free and timer IRQ storm. Use QEMU only until recovery and board safety requirements are established.
