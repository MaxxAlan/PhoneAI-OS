# SoC portability dossiers — initial source-backed research

No supported physical devices yet. Distinguish published capabilities from verified boot or driver support. Full register-level research remains open.

| Target | CPU / GPU / NPU | Evidence and path | Status |
|---|---|---|---|
| QEMU virt | Cortex-A53 selected; virtual UART/GIC/timer; no mobile GPU/NPU | QEMU documented DTB/boot, device discovery and virtual platform | Selected for first implementation, not boot tested |
| ROCK 5B / RK3588 | 4 Cortex-A76 + 4 Cortex-A55; Mali-G610; vendor-rated 6 TOPS NPU | Radxa board documentation and hardware design resources; Rockchip product page | Edge candidate; no purchase or boot |
| OnePlus 6 / SDM845 | Qualcomm ARM64; Adreno and Hexagon family | Prior community kernel port indicates device-specific firmware and audio work | Smartphone candidate only; exact boot/recovery and peripheral sources incomplete |
| Other Qualcomm, MediaTek, Exynos, Tensor, Kirin, Unisoc | Per SKU | Dossiers required | Research backlog |
| Apple A-series | Proprietary platform interfaces | Architecture reference only; boot chain restrictions | No supported port |

Sources checked for this baseline:
- https://www.qemu.org/docs/master/system/arm/virt.html
- https://docs.radxa.com/en/rock5/rock5b/getting-started/introduction
- https://docs.radxa.com/en/rock5/rock5b/download
- https://www.rock-chips.com/a/en/products/RK35_Series/2022/0926/1660.html
- https://gitlab.com/postmarketOS/pmaports/-/merge_requests/2206

## Per-block research checklist

| Layer | Required evidence | Initial implementation policy |
|---|---|---|
| CPU | ISA feature registers, MPIDR, cache topology, core capacity | Scalar baseline; SIMD feature detection; SMP separately |
| RAM/interconnect | DTB ranges, reservations, coherency, bandwidth counters | Unique page accounting; no blind DMA or assumed cache coherence |
| Interrupt/timer | GIC revision, interrupt map, counter frequency | Board HAL, validated IRQ and monotonic time |
| Boot/firmware | EL handoff, boot image format, secure services, recovery | No bypass; boot adapter and recovery gate |
| Power/thermal | PMIC, OPP tables, thermal zones, firmware control | Read-only telemetry first; no unvalidated voltage/frequency |
| GPU | Register/firmware ABI, command format, MMU, sync | CPU/framebuffer baseline; hardware backend optional |
| NPU/DSP | Firmware, tensor op support, dtype, DMA, graph compiler | Explicit unavailable until real tests; TOPS not LLM speed |
| Storage | Controller, block geometry, flush/ordering, recovery | Read-only first; verify power-loss and persistence |
| Display/input | Panel sequence, framebuffer, touch bus, vsync | Board-specific drivers, UI independent of accelerator |
| Radio/camera/audio | Firmware, regulatory/privacy/access constraints | Separate optional driver milestones |

## Physical candidate gates

ROCK 5B: acquire board revision and licensed boot artifacts, identify DDR init and firmware handoff, document serial and removable-media recovery, inspect DTB, validate clocks/reset/interrupt and reserved RAM; then run read-only boot. Vendor Linux driver presence is evidence to study, not a portable bare-metal implementation. Do not copy GPL source into CC0-only originals without compliance. NPU requires a separate ABI/firmware/operator audit.

OnePlus 6: document exact SKU, unlock policy, boot image format, recovery/backup and known working restore process before testing. Verify DTB and secure-world contracts, display, input, storage, modem, charging, thermal, GPU/NPU individually. No flashing until recovery is proven. No promise to support locked devices.

## Evidence statuses

UNKNOWN → DOCUMENTED → MOCK_VERIFIED → EMULATED_VERIFIED → HARDWARE_VERIFIED, with RESTRICTED/BLOCKED flags independently. A capability is not advertised as supported until its own acceptance test passes on the specific board/revision. The first two physical dossiers are incomplete; the remaining families need individual dossiers before any port.
