# PhoneAI-OS

**A bare-metal, AI-specialized mobile operating system for ARM64 and edge devices.**

PhoneAI-OS là hệ điều hành độc lập, với inference AI native trong kernel, kiến trúc Core-first đa chuyên gia và giao diện cảm ứng tối giản lấy cảm hứng từ iOS 17. Không phụ thuộc Linux/Android, agent CLI, dịch vụ inference ngoài hay một dự án huấn luyện cụ thể.

**Trạng thái: Pre-alpha — đặc tả thiết kế.** Chưa có kernel, GUI, driver, trọng số sản phẩm hoặc thiết bị được nghiệm thu. Phát triển OS không phải chờ huấn luyện LLM hoàn thành.

## Architecture

```mermaid
flowchart TD
  UI["Native graphical shell"] --> I["AI interaction and task service"]
  I --> A["Kernel AI runtime / Core"]
  A --> E["Reasoning / on-demand specialists"]
  I --> P["Capability broker / OS services"]
  UI --> G["Compositor / texture compression"]
  A --> R["Unified Resource Manager"]
  E --> R
  G --> R
  P --> R
  R --> K["ARM64 kernel / HAL"]
  K --> B["SoC-specific BSP"]
  B --> H["CPU / GPU / NPU / RAM / peripherals"]
```

Một kernel core, HAL chuẩn hóa và BSP riêng từng SoC/board. Core là đầu mối AI mặc định, chuyên gia nạp theo nhu cầu. Tool execution, quyền truy cập, tài nguyên và cập nhật đều do thành phần hệ thống xác định, không do model tự cấp quyền. UI và chức năng thiết yếu vẫn hoạt động khi chưa có AI.

## Documentation

- [Mục lục](docs/README.md)
- [Nghiên cứu SoC](docs/SOC_RESEARCH.md)
- [HAL, BSP và driver](docs/HARDWARE_ABSTRACTION.md)
- [Resource Manager](docs/RESOURCE_MANAGER.md)
- [Kiến trúc OS](docs/ARCHITECTURE.md)
- [Kernel AI](docs/KERNEL_AI.md)
- [AI interaction and durable tasks](docs/AI_INTERACTION.md)
- [PhoneAI model architecture](docs/PHONEAI_MODEL.md)
- [AI runtime contract](docs/AI_RUNTIME.md)
- [Adaptive AI](docs/ADAPTIVE_AI.md)
- [Native UI](docs/UI_DESIGN.md)
- [NTC graphics](docs/GRAPHICS_NTC.md)
- [Security](docs/SECURITY.md)
- [Build and acceptance](docs/BUILD_AND_TEST.md)
- [Implementation strategy](docs/IMPLEMENTATION_STRATEGY.md)
- [Roadmap](TASK.md)

Tham khảo kỹ thuật phần cứng/inference: embodiOS (Apache-2.0), NVIDIA RTXNTC. Không nhập code hoặc trọng số ở giai đoạn đặc tả. Host Linux có thể dùng cross-compile, không phải guest runtime. Chưa có lệnh build/flash PhoneAI-OS. Không flash điện thoại khi chưa có recovery. License riêng của dự án chưa được chọn.
