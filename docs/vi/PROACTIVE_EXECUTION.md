# Thực thi chủ động và làm việc qua đêm

[English](../en/PROACTIVE_EXECUTION.md) · [Mục lục](README.md)

Bộ lập lịch là dịch vụ hệ điều hành gốc, không phải vòng lặp LLM chạy hết công suất. Dịch vụ xử lý mục tiêu, sự kiện đã đăng ký, nhiệm vụ có thể phục hồi và cổng tài nguyên/quyền xác định. Hoạt động không cần AI đám mây; công cụ mạng là quyền tùy chọn, không tự gửi dữ liệu riêng tư. Chỉ gọi model khi có ích.

## Sự kiện và giao thức thực thi

Sự kiện gồm yêu cầu rõ ràng, mục tiêu được duyệt có bước tiếp theo, thời hạn, thay đổi vùng làm việc hoặc khung giờ rảnh/qua đêm. Không mặc định suy đoán giấc ngủ bằng cảm biến; dùng giờ yên tĩnh, trạng thái sạc/rảnh và chính sách người dùng chọn. Loại sự kiện trùng, giới hạn thời hạn, khoảng nghỉ và lần thử lại.

Kế hoạch gồm ID mục tiêu, nguồn, yêu cầu, tiêu chí nghiệm thu, đồ thị phụ thuộc, vùng làm việc, quyền, ước tính thời gian CPU/GPU/NPU, ngân sách RAM/lưu trữ/mạng/năng lượng, hạn, chính sách thử lại, điểm lưu và mức tác động. Cổng tiếp nhận xác định. Chia việc thành bước nhỏ có thể hủy. Trạng thái: đề xuất → tiếp nhận → hàng đợi → chạy → xác minh → lưu bản nháp/hoàn tất; hoặc tạm dừng, bị chặn, lỗi, hủy. Ghi nhật ký trước tác động, dùng khóa chống lặp và đối chiếu sau khởi động. Giới hạn vòng lặp, bước và token. Lưu kết quả dần. Dừng khi hết ngân sách, quyền bị thu hồi, quá nhiệt, người dùng cần thiết bị, thiếu quyết định hay không có tiến triển.

## Quyền thường trực

Người dùng có thể cấp quyền định kỳ giới hạn cho đọc cục bộ, soạn bài học, sửa dự án trong vùng cô lập, build/test và nghiên cứu; chọn thư mục, thời hạn, chi phí, mạng, mức tác động. Không hỏi lại thao tác ít rủi ro đã được cấp quyền. Kiểm tra quyền trước mỗi tác động. Người nhận mới, công bố ra ngoài, chi tiền, đổi thông tin xác thực, xóa không thể phục hồi và tác động lớn khác cần quyền rõ ràng hoặc chính sách hẹp phù hợp; không vượt bảo mật. Dùng nhánh nháp/bản chụp, giữ bản gốc. Không chạy lệnh không tin cậy trong tài liệu. Không tự cập nhật OS đặc quyền khi không có người giám sát.

## Điều phối qua đêm

Người dùng chọn bật/tắt, giờ yên tĩnh, chỉ khi sạc hoặc ngưỡng pin, hạn hoàn thành, mạng, ngân sách năng lượng và dự án cho phép. Mặc định ưu tiên sạc và đủ khoảng an toàn nhiệt. Khi khóa lưu trữ không truy cập được, tạm dừng thay vì làm yếu mã hóa. Khi rút sạc, nóng, pin thấp, cuộc gọi hoặc cần tương tác, lưu trạng thái và nhường tài nguyên. Chỉ đánh thức theo chính sách, không làm sáng màn hình hay ảnh hưởng giấc ngủ. Giới hạn cứng do bộ điều khiển phần cứng giữ. Có thể ngủ sâu nếu không còn việc hữu ích.

## Bàn giao buổi sáng

Theo mục tiêu: sản phẩm và liên kết thực tế, thay đổi/kiểm thử, trạng thái hoàn tất/một phần/bị chặn, bằng chứng, thời gian và tài nguyên, bước tiếp theo, quyết định cần thiết. Người dùng xem, áp dụng, hoàn tác, tiếp tục, tạm dừng hoặc bỏ. Không giả vờ xong hay làm trùng; nếu hết giờ, ghi rõ phụ thuộc và điểm lưu.

## Tình huống

- Thi cử: dùng giáo trình/ghi chú được phép để tìm lỗ hổng, tạo lộ trình, bài tập, lời giải và bài tự kiểm. Kiểm chứng bài tập, không gian lận kỳ thi đang diễn ra.
- Phát triển game: mở rộng ý tưởng thành nguyên tắc thiết kế, phạm vi, kiến trúc, danh sách tài sản, nguyên mẫu hoặc bản vá nếu đủ công cụ/ngân sách. Chạy kiểm thử; lộ trình không phải game AAA hoàn thiện.
- Dự án dang dở: kiểm tra vùng được cấp quyền, chẩn đoán lỗi, đề xuất bản vá, chạy test, giữ thay đổi trong vùng cô lập, cung cấp diff và trạng thái trung thực.
- Ý tưởng mới: thu thập bằng chứng được phép, so sánh phương án, tạo giả thuyết và thử nghiệm tiếp theo; phân biệt ý tưởng gốc với gợi ý AI.

Nghiệm thu: mô phỏng đồng hồ/rảnh/sạc, quyền bị từ chối/thu hồi, gián đoạn/khởi động lại, sự kiện trùng, hết tài nguyên, nhường tác vụ tiền cảnh, kết quả qua đêm một phần, không đánh thức khi không có việc, tính toàn vẹn sản phẩm buổi sáng. Sau đó lặp với model và thiết bị thật; bộ giả lập không chứng minh tự chủ.
