# PhoneAI-OS

[English](README.md) · [Tiếng Việt](README.vi.md)

**Hệ điều hành di động lấy AI làm nền tảng, chạy trực tiếp trên phần cứng ARM64 và thiết bị điện toán biên.**

*Dành cho mọi người. Dành cho tương lai.*

[![Giấy phép CC0](https://img.shields.io/badge/License-CC0%201.0-lightgrey)](LICENSE)
[![Ủng hộ qua PayPal](https://img.shields.io/badge/Donate-PayPal-003087?logo=paypal)](https://paypal.me/ManhHoang950)

## Tầm nhìn

Mỗi người xứng đáng có một AI cá nhân hiểu rõ mục tiêu, sở thích, khó khăn và khát vọng của mình. PhoneAI-OS hướng tới biến điện thoại từ công cụ thụ động thành người đồng hành chủ động trong học tập, sáng tạo và công việc.

Khi được người dùng cho phép, hệ thống ghi nhớ ý tưởng dang dở, nghiên cứu cơ hội, lập kế hoạch, xây dựng và kiểm chứng sản phẩm trong thời gian rảnh hoặc qua đêm. Khi trở lại, người dùng nhận được kết quả hữu ích, tài liệu học tập, thay đổi có thể xem xét và báo cáo trung thực về việc còn lại.

Trí tuệ nhân tạo tổng quát cá nhân (AGI) là tầm nhìn nghiên cứu dài hạn, chưa phải năng lực đã đạt. Hệ thống hướng tới tăng quyền tự chủ của con người, giảm rào cản tiếp cận tri thức, khai thác phần cứng hiệu quả mà không đánh đổi quyền riêng tư, an toàn và độ tin cậy.

## Kiến trúc

```mermaid
flowchart TD
  UI["Giao diện cảm ứng"] --> I["Dịch vụ tương tác và nhiệm vụ"]
  I --> L["Trí tuệ cá nhân và bộ nhớ mục tiêu"]
  L --> S["Bộ lập lịch chủ động"]
  S --> A["Nhân suy luận AI / Core"]
  I --> A
  A --> E["Suy luận và chuyên gia"]
  I --> P["Kiểm soát quyền và dịch vụ hệ thống"]
  UI --> G["Bộ tổng hợp đồ họa / nén kết cấu"]
  S --> R["Bộ quản lý tài nguyên hợp nhất"]
  A --> R
  E --> R
  G --> R
  P --> R
  R --> K["Nhân ARM64 / HAL"]
  K --> B["BSP riêng theo SoC"]
  B --> H["CPU / GPU / NPU / RAM / ngoại vi"]
```

Một nhân ARM64 dùng chung, lớp trừu tượng phần cứng và gói hỗ trợ riêng từng bo mạch. AI suy luận trực tiếp trong nhân theo kiến trúc Core và nhiều chuyên gia; tài nguyên, quyền truy cập và điều khiển thiết bị được quản lý bằng cơ chế xác định. Giao diện cảm ứng tối giản lấy cảm hứng từ iOS 17. Không phụ thuộc Linux, Android, dịch vụ suy luận bên ngoài hay dự án huấn luyện cụ thể khi vận hành.

## Trạng thái

**Tiền alpha: thiết kế và nghiên cứu.** Kho mã hiện chứa đặc tả và nguyên mẫu khởi động độc lập đầu tiên, bản nguyên mẫu C/Assembly đã khởi động thành công trên QEMU; bản Rust mới đã vượt qua kiểm thử khởi động trên QEMU với RAM 256 và 512 MiB, phục hồi ngoại lệ và cấp phát trang nhớ. Chưa nghiệm thu nhân đầy đủ, trình điều khiển, giao diện, model sản phẩm hay thiết bị thật. Phát triển hệ điều hành không cần chờ huấn luyện model.

Mốc đầu tiên là Foundation 0.1: nhân ARM64 độc lập khởi động trên QEMU, có phát hiện bộ nhớ, cấp phát, xử lý ngoại lệ, ngắt, lập lịch và thống kê tài nguyên. F01/F02 đã đạt; F03–F07 có bằng chứng thử nghiệm giới hạn, chưa nghiệm thu đầy đủ.

- [Mục lục tài liệu tiếng Việt](docs/vi/README.md)
- [Tầm nhìn sản phẩm](docs/vi/PRODUCT_VISION.md)
- [Trí tuệ cá nhân](docs/vi/PERSONAL_INTELLIGENCE.md)
- [Thực thi chủ động và qua đêm](docs/vi/PROACTIVE_EXECUTION.md)
- [Học tập và sáng tạo](docs/vi/HUMAN_DEVELOPMENT.md)
- [Tài liệu kỹ thuật chuẩn (tiếng Anh)](docs/en/README.md)
- [Lộ trình triển khai (tiếng Anh)](TASK.md)

## Hỗ trợ ngôn ngữ

Hệ điều hành hướng tới mọi ngôn ngữ thông qua gói mở rộng và cơ chế thích nghi do người dùng kiểm soát. Hiện có 22 mã ngôn ngữ/chữ viết với bốn thông điệp giao diện mẫu; chưa nghiệm thu đầy đủ giao diện, giọng nói, bộ gõ và AI. Xem [đặc tả ngôn ngữ](docs/vi/LANGUAGE.md).

## Đóng góp

Hoan nghênh đóng góp về nghiên cứu, kỹ thuật hệ thống, trình điều khiển, tài liệu, kiểm thử và phần cứng. Cần báo cáo bằng chứng thay vì tuyên bố hỗ trợ thiết bị chưa kiểm chứng.

Tài liệu tham khảo gồm embodiOS (Apache-2.0) và NVIDIA RTXNTC. Chưa nhập mã nguồn hay trọng số từ bên ngoài. Máy phát triển có thể dùng Linux, nhưng hệ điều hành đích độc lập. Không cài thử trên điện thoại trước khi xác minh phương án phục hồi.

## Ủng hộ dự án

PhoneAI-OS là dự án nghiên cứu độc lập dành cho cộng đồng, hiện thiếu kinh phí, tài nguyên tính toán, thiết bị thử nghiệm và nhân lực. Mọi đóng góp đều tự nguyện, hỗ trợ hạ tầng phát triển, thiết bị ARM64 và nghiên cứu; không phải điều kiện sử dụng hay cam kết thời hạn hoặc tính năng.

[Ủng hộ qua PayPal](https://paypal.me/ManhHoang950)

Nếu chưa thể hoàn thành hôm nay, hy vọng những người đến sau có thể tiếp tục phát triển dự án.

## Bản quyền

Nội dung nguyên gốc thuộc quyền sở hữu dự án được hiến tặng cho phạm vi công cộng theo [CC0 1.0 Universal](LICENSE), trong phạm vi pháp luật cho phép. Mọi người có thể sử dụng, sao chép, sửa đổi và phân phối, kể cả thương mại, không bắt buộc ghi công. Thành phần bên thứ ba vẫn theo giấy phép gốc. CC0 không cấp quyền sáng chế hay nhãn hiệu. Dự án được cung cấp nguyên trạng, không bảo hành.

**Dành cho mọi người. Dành cho tương lai.**

MMU EL1, ánh xạ trang, ngắt GICv2, bộ định thời ARM và chuyển ngữ cảnh hai tác vụ đã vượt qua kiểm thử trên QEMU 256 và 512 MiB. Mỗi cấu hình có 120 lần ngắt và chuyển ngữ cảnh. Chưa hỗ trợ đa lõi, tiến trình người dùng hoặc thiết bị thật. [Kết quả kiểm thử](https://github.com/MaxxAlan/PhoneAI-OS/actions/runs/47993377008).
