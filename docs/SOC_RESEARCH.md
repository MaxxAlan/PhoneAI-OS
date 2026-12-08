# Mobile SoC research baseline

Research snapshot: 2026-12-08. Public vendor descriptions establish functional blocks, not register-level driver access. No chip is certified.

| Family | CPU | Graphics | AI | Porting risk |
|---|---|---|---|---|
| Snapdragon 8 Elite / Gen 5 / Gen 6 | Qualcomm Oryon ARM64 | Adreno | Hexagon NPU/DSP | Firmware, clocks, GPU/NPU ABI, boot |
| Dimensity 9300/9500/9600 Pro | Arm heterogeneous or all-big clusters | Arm GPU, generation-specific | MediaTek NPU | Vendor firmware, interconnect, DVFS |
| Exynos 2500/2600 | Arm CPU clusters | Xclipse | Samsung NPU | Board-specific drivers, firmware |
| Google Tensor G5/G6 | Arm CPU | Generation-specific GPU | Google TPU | Proprietary accelerator, boot chain |
| Apple A19 Pro / newer A-series | Apple ARM64 CPU | Apple GPU | Neural Engine and neural accelerators | Locked boot chain, proprietary device interfaces |
| Kirin / Unisoc | Model-specific ARM CPU | Model-specific GPU | Model-specific accelerator | Documentation and firmware availability |
| Rockchip / Allwinner | Arm Cortex clusters | Model-specific Mali or other GPU | Optional NPU | Candidate edge bring-up; evaluate per board |

## Common hardware layers

ARMv8-A/v9-A ISA, EL transitions, MMU/TLB, exception vectors, SIMD/NEON; feature detection for dot product/I8MM/SVE/SME where present. CPU topology and efficiency classes vary; do not hardcode big.LITTLE.

Cache hierarchy (L1/L2/shared/system cache), interconnect, LPDDR memory controller and bandwidth; non-coherent devices need explicit cache maintenance. GPU renders/compute; NPU executes supported tensor graphs; DSP/ISP/media accelerators process specialized streams. DMA/IOMMU, interrupt controllers, timers, clocks, resets, power domains, PMIC, storage, display, touch, audio, camera, modem and secure firmware vary by SoC/board.

## Research deliverable per SoC

Exact SoC and board revision; public technical reference and access status; boot handoff, memory map, DTB/firmware; CPU topology/ISA/cache; IRQ/GIC; DMA/SMMU; clocks/reset/OPP/power domains; thermal sensors; DRAM bandwidth counters; GPU/NPU firmware and command interface; UFS/eMMC; display/touch; PMIC; audio/camera/network/modem; secure boot/recovery. Mark unknown or restricted instead of inventing registers. Classify each block as documented, experimentally verified, restricted or unknown.

## Official sources

- https://www.arm.com/technologies/big-little
- https://www.arm.com/technologies/dynamiq
- https://www.qualcomm.com/smartphones/products/8-series/snapdragon-8-elite-gen-6-mobile-platform
- https://www.mediatek.com/products/smartphones/mediatek-dimensity-9600-pro
- https://www.mediatek.com/products/smartphones/mediatek-dimensity-9500
- https://semiconductor.samsung.com/processor/mobile-processor/exynos-2600/
- https://blog.google/products-and-platforms/devices/pixel/tensor-g5-pixel-10/
- https://www.apple.com/newsroom/2025/09/apple-unveils-iphone-17-pro-and-iphone-17-pro-max/

Apple Silicon is a research reference, not a promise to install on iPhones. Start with QEMU virt, then a documented edge board, then one unlockable smartphone with tested recovery.

## F0 continuation

See [SOC_PORTING_MATRIX](SOC_PORTING_MATRIX.md) for source-backed initial candidate dossiers and the block-by-block evidence requirements. Product-family names above are inventory leads, not certifications. Current reference target is QEMU virt; physical candidate selection and detailed per-SKU research are not complete.
