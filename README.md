# PhoneAI-OS

**A bare-metal, AI-specialized mobile operating system for ARM64 and edge devices.**

PhoneAI-OS là hệ điều hành độc lập với hệ AI Grew Core-first tích hợp trực tiếp vào kernel, không Linux/Android runtime. Giao diện native cảm ứng tối giản, lấy cảm hứng từ iOS 17. NGU-cli là tham chiếu cho lớp tương tác AI, không phải giao diện sản phẩm.

**Trạng thái: Pre-alpha — nghiên cứu và đặc tả.** Chưa có kernel, GUI, model riêng, driver hoặc thiết bị được xác nhận. Ưu tiên nghiên cứu SoC và xây nền quản lý tài nguyên trước.

## Architecture
```mermaid
flowchart TD
  UI["Native UI"] --> NGU["Native AI interaction"]
  NGU --> AI["Grew Core (in-kernel)"]
  AI --> E["Reasoning / Specialists"]
  E --> R
  NGU --> P["Capability broker / OS services"]
  UI --> G["Compositor / NTC"]
  AI --> R["Unified Resource Manager"]
  G --> R
  P --> R
  R --> K["ARM64 kernel / HAL"]
  K --> B["SoC-specific BSP"]
  B --> H["CPU / GPU / NPU / RAM / peripherals"]
```

Một kernel core, HAL chuẩn hóa, BSP theo SoC/board. Không giả định mọi chip có thể boot cùng binary hoặc dùng chung driver. CPU baseline trước, GPU/NPU theo khả năng được kiểm chứng. CLI chỉ dùng bring-up/debug/recovery.

## Documentation

- [Mục lục](docs/README.md)
- [Nghiên cứu SoC](docs/SOC_RESEARCH.md)
- [HAL, BSP và driver](docs/HARDWARE_ABSTRACTION.md)
- [Resource Manager](docs/RESOURCE_MANAGER.md)
- [Kiến trúc OS](docs/ARCHITECTURE.md)
- [Kernel AI](docs/KERNEL_AI.md)
- [NGU interaction](docs/NGU_INTEGRATION.md)
- [Grew-based PhoneAI model system](docs/PHONEAI_MODEL.md)
- [Grew integration and deployment ABI](docs/GREW_INTEGRATION.md)
- [Adaptive AI](docs/ADAPTIVE_AI.md)
- [Native UI](docs/UI_DESIGN.md)
- [NTC graphics](docs/GRAPHICS_NTC.md)
- [Security](docs/SECURITY.md)
- [Build and acceptance](docs/BUILD_AND_TEST.md)
- [Roadmap](TASK.md)

Kiến trúc AI mục tiêu: Grew Core-first (self-improvement training lab do chủ dự án chỉ định). Chỉ tích hợp artifact đã nghiệm thu, không chạy toàn bộ lab trên điện thoại. Core là đầu mối mặc định; expert nạp theo nhu cầu; NGU là lớp tương tác. Chưa có checkpoint Grew được xác nhận chạy trên PhoneAI-OS.

Nền nghiên cứu: embodiOS (Apache-2.0) revision caad4c870a19d59915b452be0587c7d89a2f49d6; NVIDIA RTXNTC; NGU-cli. Chưa tích hợp code upstream. Host Linux có thể dùng cross-compile, không phải guest runtime. Chưa có lệnh build/flash PhoneAI-OS; không flash điện thoại khi chưa có recovery. License riêng của dự án chưa được chọn.
