# Hardware abstraction and BSP

One architecture-neutral kernel core, arch/aarch64, shared HAL contracts, vendor SoC drivers and board-specific BSP. Build separate images per target as required. Discover capabilities from boot data/DTB and architectural registers; do not probe unknown MMIO or assume PSCI/SCMI/GIC/SMMU availability.

| Contract | Operations |
|---|---|
| CPU | topology, ISA flags, capacity, online/offline |
| IRQ/timer | configure, acknowledge, deadline |
| Memory/DMA | map/unmap, alloc, sync, IOMMU, fence |
| Clock/power | query OPP, request validated state, suspend |
| Thermal | sensor read, limit state, emergency notification |
| GPU/NPU | capabilities, supported ops/dtypes, submit, poll, cancel, reset |
| Storage/display | async block I/O, surface present, vsync |
| Input/audio/camera | events, buffers, stream lifecycle |

Use standard Arm interfaces (PSCI, SCMI, GIC, SMMU) when firmware implements them; otherwise vendor-specific adapters. Backend must report unsupported explicitly. Never bypass secure firmware or write unvalidated voltage/clock registers. Firmware and SDK licensing required.

Proposed tree: arch/aarch64/, kernel/, hal/, soc/{qcom,mediatek,exynos,tensor,apple,rockchip,allwinner}/, boards/, drivers/, ai/, graphics/, services/, shell/, tests/. Paths are planned, not present. Board manifest includes SoC/revision, firmware requirements, capability flags, memory reservations, OPP source and driver status.

Bring-up sequence: serial/recovery → MMU/timer/GIC → allocator → storage → framebuffer/input → power/thermal → GPU/NPU → remaining peripherals. QEMU validates generic paths only. Each driver has unit/mock, fault injection, hardware acceptance and fallback test. No certification by family name.

## Foundation ABI

See [F0_FOUNDATION](F0_FOUNDATION.md) for typed result contracts and initial workspace; [ARM64_BOOT](ARM64_BOOT.md) for BootInfo v1 normalization. QEMU virt first; no assumption that physical phone firmware implements the same handoff.
