# Implementation roadmap

All tasks open. Hardware-first, then resource subsystem, then product.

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

Parallel development: H/K/R/G/N work does not wait on model training. Use explicit fixture backend until real compatible weights exist. See [implementation strategy](docs/IMPLEMENTATION_STRATEGY.md).
