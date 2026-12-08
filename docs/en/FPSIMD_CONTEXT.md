# FP/SIMD context preservation

Feature branch, not yet integrated into the validated main kernel.

The EL1-only QEMU prototype needs FP/Advanced SIMD for future AI compute. Retain the softfloat Rust ABI, enable EL1 FP access after architectural feature checks, and preserve all vector registers on every synchronous exception and IRQ. CPACR_EL1.FPEN=01 permits EL1 access while EL0 remains trapped (Arm Cortex-A55 TRM, https://documentation-service.arm.com/static/5e7e1405b471823cb9de57ae#page=308). No SVE/SME or EL2/EL3 trap negotiation implemented.

| Offset | Size | Field |
|---:|---:|---|
| 0 | 248 | x0–x30 |
| 248 | 8 | ELR_EL1 |
| 256 | 8 | SPSR_EL1 |
| 264 | 8 | Padding |
| 272 | 512 | q0–q31 |
| 784 | 8 | FPCR |
| 792 | 8 | FPSR |

Frame size 800 bytes, 16-byte alignment. Compile-time Rust assertions protect the assembly ABI; fresh task frames seed unique 128-bit vector sentinels and valid rounding/status settings. The IRQ dispatcher compares every sentinel on every completed slice. Initial boot and guest tests require FPSIMD_EL1_ENABLED and FPSIMD_CONTEXT_OK in addition to existing acceptance markers.

Eager preservation is deliberately simple and correctness-first. It adds 528 bytes per exception frame; existing 16 KiB stacks remain provisioned, but stack high-water and overhead need measurement. No kernel SIMD tensor operator, actual AI inference, userspace isolation, lazy FP ownership or multicore support is claimed.

Restricted-host lab passed assembly compilation and 120 modeled transitions; Rust callbacks, register access privilege and interrupt arrival are modeled, not executed in a full guest. Rust/QEMU missing in cloud. Keep main stable until actual Rust build and both guest tests pass.
