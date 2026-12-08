# Ngôn ngữ phổ quát và bản địa hóa thích nghi

[English](../en/LANGUAGE.md) · [Mục lục](README.md)

Mục tiêu là mọi người có thể sử dụng hệ điều hành bằng ngôn ngữ phù hợp, kể cả ngôn ngữ vùng miền, thiểu số, ngôn ngữ ký hiệu và giao tiếp đa ngôn ngữ. Đây là mục tiêu mở, chưa phải khả năng đã đạt.

Tách riêng ngôn ngữ giao diện, hội thoại AI, nhận dạng giọng nói, tổng hợp giọng, bàn phím và quy ước vùng. Tùy chọn rõ ràng của người dùng luôn ưu tiên. AI nhận diện ngôn ngữ cục bộ khi có thể; chỉ tự đổi sau các quan sát đủ tin cậy, không đổi toàn bộ giao diện vì một câu ngoại ngữ. Tự đổi giao diện cần bật riêng. Không suy đoán quốc tịch hay dân tộc.

Gói ngôn ngữ dùng mã BCP 47, UTF-8, dữ liệu CLDR và cơ chế dự phòng; giữ khác biệt chữ viết, hỗ trợ chữ phải sang trái, chữ kết hợp, font và bộ gõ. Mỗi gói có phiên bản, nguồn, giấy phép, trạng thái kiểm thử và khả năng theo từng phương thức. Thiếu ngôn ngữ phải báo rõ; không coi bản dịch máy là thông báo an toàn đã duyệt. Ngôn ngữ ký hiệu cần hệ thống hình ảnh và kiểm thử riêng.

Hiện có bộ gói giao diện mẫu với bốn thông điệp, cùng logic tham chiếu chạy trên máy phát triển. Chưa có nhận diện ngôn ngữ thật, bộ dựng chữ native, bộ gõ, giọng nói hay AI đa ngôn ngữ được nghiệm thu. Xem [đặc tả kỹ thuật chuẩn](../en/LANGUAGE.md).
