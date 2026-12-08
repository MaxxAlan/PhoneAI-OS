# PhoneAI-OS

[English](README.md) · [Tiếng Việt](README.vi.md)

**A bare-metal, AI-native mobile operating system for ARM64 and edge devices.**

*For everyone. For the future.*

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0%201.0-lightgrey)](LICENSE)
[![Status: Design](https://img.shields.io/badge/Status-Pre--alpha-orange)](docs/en/README.md)
[![Donate via PayPal](https://img.shields.io/badge/Support-PayPal-003087?logo=paypal)](https://paypal.me/ManhHoang950)

## Vision

Every person deserves a personal AI that understands their goals, interests, difficulties and ambitions. PhoneAI-OS aims to turn mobile devices from passive tools into active partners in learning, creativity and work.

With the user's permission, the system should remember unfinished ideas, research opportunities, plan tasks and build or verify deliverables during idle time or overnight. When the user returns, they should receive useful results, learning materials, reviewable changes and honest reports of remaining work.

Personal artificial general intelligence (AGI) is the long-term research vision, not an achieved capability. The system should expand human agency, reduce barriers to knowledge and make the most of available hardware without compromising privacy, safety or reliability.

## Architecture

```mermaid
flowchart TD
  UI["Native graphical shell"] --> I["AI interaction and task service"]
  I --> L["Personal intelligence / goal memory"]
  L --> S["Proactive scheduler / durable tasks"]
  S --> A["Kernel AI runtime / Core"]
  I --> A
  A --> E["Reasoning / on-demand specialists"]
  I --> P["Capability broker / OS services"]
  UI --> G["Compositor / texture compression"]
  S --> R["Unified Resource Manager"]
  A --> R
  E --> R
  G --> R
  P --> R
  R --> K["ARM64 kernel / HAL"]
  K --> B["SoC-specific BSP"]
  B --> H["CPU / GPU / NPU / RAM / peripherals"]
```

One shared ARM64 kernel, a portable hardware abstraction layer and board-specific support packages. Native inference uses a Core-first, multi-specialist architecture; resource management, permission checks and device controls remain deterministic. The graphical shell is touch-first and minimal, inspired by iOS 17. No Linux, Android, external inference service or particular training project is required at runtime.

## Project status

**Pre-alpha: design and research.** The repository contains specifications and an initial freestanding boot prototype; the first C/assembly smoke boot passed on QEMU. The Rust kernel revision passed cross-build and QEMU smoke at 256 MiB and 512 MiB, including controlled exception recovery and physical page allocation. No production model, full kernel, driver, GUI or physical device has been validated. Development of the operating system does not depend on completion of model training.

The first milestone is Foundation 0.1: a freestanding ARM64 kernel booting on QEMU, with validated memory discovery, allocation, exceptions, interrupts, scheduling and resource accounting. F01/F02 pass on the Rust revision; F03–F07 have scoped positive smoke evidence, not full acceptance. MMU and two-task timer-driven preemption passed on both RAM profiles. [Latest CI evidence](https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47993377008).

| Area | Documentation |
| --- | --- |
| Product | [Vision](docs/en/PRODUCT_VISION.md) · [Personal intelligence](docs/en/PERSONAL_INTELLIGENCE.md) · [Proactive execution](docs/en/PROACTIVE_EXECUTION.md) · [Human development](docs/en/HUMAN_DEVELOPMENT.md) |
| Hardware | [SoC research](docs/en/SOC_RESEARCH.md) · [Porting matrix](docs/en/SOC_PORTING_MATRIX.md) · [HAL and BSP](docs/en/HARDWARE_ABSTRACTION.md) |
| Kernel | [Architecture](docs/en/ARCHITECTURE.md) · [Foundation 0.1](docs/en/F0_FOUNDATION.md) · [ARM64 boot](docs/en/ARM64_BOOT.md) · [Resource manager](docs/en/RESOURCE_MANAGER.md) |
| Intelligence | [Kernel AI](docs/en/KERNEL_AI.md) · [Model architecture](docs/en/PHONEAI_MODEL.md) · [Runtime](docs/en/AI_RUNTIME.md) · [Interaction](docs/en/AI_INTERACTION.md) · [Adaptive AI](docs/en/ADAPTIVE_AI.md) |
| Experience | [Native UI](docs/en/UI_DESIGN.md) · [Neural texture compression](docs/en/GRAPHICS_NTC.md) |
| Engineering | [Security](docs/en/SECURITY.md) · [Implementation strategy](docs/en/IMPLEMENTATION_STRATEGY.md) · [Build and test](docs/en/BUILD_AND_TEST.md) · [Foundation acceptance](docs/en/FOUNDATION_ACCEPTANCE.md) |

[Documentation index](docs/en/README.md) · [Roadmap](TASK.md) · [Localization](docs/README.md) · [Runtime language packs](language/README.md)

## Universal language support

The runtime is designed for extensible language packs and user-controlled adaptive language selection, independently of documentation locales. Initial draft UI resources cover 22 language/script tags and four messages; full UI, speech, input and AI coverage remain unverified. See [language subsystem](language/README.md).

## Build the first prototype

On a development host with Rustup (pinned Rust 1.85.1), GNU Make, Python and QEMU ARM64: `make`, `make test`, `make boot`. The prototype targets QEMU virt, single core, EL1, with initial EL1 MMU and two-task preemption verified; it does not support physical phones. CI records build and serial evidence.

## Contribute

Research, systems engineering, driver development, documentation, testing and hardware expertise are welcome. Start with the roadmap and acceptance criteria. Report evidence rather than claiming support for untested hardware.

Technical references include embodiOS (Apache-2.0) and NVIDIA RTXNTC. No upstream code or model weights have been imported. A Linux development host is permitted; the target OS remains independent. Do not flash a phone before a verified recovery path exists.

## Support the project

PhoneAI-OS is an independent public-domain research project with limited funding, compute resources, test devices and contributors. Voluntary contributions help support development infrastructure, ARM64 hardware and research. Donations are not required to use the project and do not guarantee any delivery date or feature.

[Donate via PayPal](https://paypal.me/ManhHoang950)

If we cannot finish this work today, we hope those who come after us can continue it.

## License

Original project materials are dedicated to the public domain under [CC0 1.0 Universal](LICENSE), to the extent permitted by law. They may be used, modified and redistributed, including commercially, without mandatory attribution. Third-party code, models, data, firmware and assets retain their own terms. CC0 does not grant patent or trademark rights. The project is provided as is, without warranty.

**For everyone. For the future.**
