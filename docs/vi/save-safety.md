# Cơ chế an toàn lưu dữ liệu đề thi (Save Safety)

> 🌐 **Tiếng Việt** · [English](../en/save-safety.md)

Hệ thống lưu đề thi áp dụng kiểm soát đồng thời lạc quan (optimistic concurrency) và lưu bản nháp cục bộ theo phiên làm việc. Layout dùng chung quản lý hàng đợi lưu (`SaveQueue`) và giữ trạng thái trang một phần (`One part`), giúp việc chuyển đổi giữa các đề hoặc giữa hai trang không làm mất dữ liệu đang chờ lưu. Bản nháp chưa lưu lên server chỉ nằm trong RAM của tab; đóng hoặc tải lại tab sẽ mất phần chưa gửi kịp (trình duyệt có hiển thị cảnh báo rời trang mang tính khuyến nghị).

## Giao thức lưu dữ liệu

`SaveRequest` bắt buộc mang ảnh chụp nhanh (`snapshot`), `expected_revision` và một `mutation_id` dạng UUID. Revision `0` tạo đề mới; đề đã lưu trên server bắt đầu từ revision `1`. Mỗi lần cập nhật đều so khớp `expected_revision` và tăng revision lên `1`. Thời gian cập nhật, số revision và siêu dữ liệu bản thu âm do server làm chuẩn và ghi đè giá trị từ client.

Cặp `mutation_id` và mã băm nội dung cuối cùng tạo thành biên lai chống gửi trùng (retry receipt). Nếu phản hồi mạng bị thất lạc, client gửi lại đúng yêu cầu cũ trước khi gửi các chỉnh sửa mới hơn: cùng `mutation_id` + cùng nội dung sẽ trả về revision đã tạo; nội dung khác trên cùng `mutation_id` bị từ chối; và nếu có thao tác khác chen ngang trên server, retry cũ không thể ghi đè.

Khi xảy ra xung đột phiên bản (`conflict`), chỉ hàng đợi của đề đó bị tạm dừng. Bảng điều khiển phiên (`SaveStatusPanel`) cho phép người dùng: mở xem bản nháp cục bộ, ghi đè có xác nhận (lấy revision mới nhất vừa đọc), hoặc tải lại bản mới nhất từ server.

Thao tác xóa đề chờ mọi lệnh lưu đang chạy cho đề đó kết thúc, kiểm tra revision rồi ghi một bia mộ vĩnh viễn chỉ chứa ID (`deleted_exams` tombstone) trong cùng một transaction SQLite. Xóa một ID chưa từng được lưu lên server cũng ghi bia mộ để các request lưu đến trễ không vô tình hồi sinh nó. Các chỉnh sửa phát sinh sau khi xác nhận xóa được giữ lại như một bản nháp mới có thể lưu dưới ID khác. Hệ thống không có thùng rác khôi phục hay đồng bộ nháp giữa nhiều tab.

## Vòng đời bản thu âm (Recording Lifetime)

Các thao tác lưu, xóa đề và dọn dẹp đều chạy trong transaction `BEGIN IMMEDIATE` ngắn:
- Khi lưu đề, hệ thống ghim (`pin`) job thu âm tương ứng hoặc gỡ tham chiếu nếu job đã mất (kèm cảnh báo nhưng vẫn lưu phần chữ của đề).
- Khi xóa đề, đường dẫn file WAV chỉ trả về để xóa sau khi SQLite commit thành công; lỗi xóa file được ghi log chứ không làm quay ngược dữ liệu đã xóa trong DB. File WAV bị thiếu trên đĩa không bị biến thành track 0 giây giả tạo.

Chỉ các job đã kết thúc (`finished_at_secs` có giá trị — khi hoàn tất, lỗi hoặc qua bước quét job treo lúc khởi động) mới được tính hết hạn. Tiến trình dọn dẹp chạy mỗi giờ xóa nguyên tử tối đa `100` job hết hạn không còn đề nào tham chiếu bằng `DELETE ... RETURNING`. Khi đặt `AUDIO_RETENTION_HOURS=0`, việc xóa các bản ghi âm không còn tham chiếu sẽ bị tắt (tuy nhiên vòng lặp nền vẫn dọn `SPEECH_CACHE_HOURS` và mẫu giọng 30 ngày).

## Nâng cấp và khôi phục (Upgrade & Rollback)

1. Dừng ứng dụng và sao lưu **toàn bộ** thư mục `data/` trước khi nâng cấp.
2. Cập nhật đồng thời binary server và thư mục asset trình duyệt (`public/`), đồng thời tải lại các tab trình duyệt đang mở.
3. Quá trình migration lúc khởi động bổ sung cột revision/retry, bảng `deleted_exams` và mốc kết thúc job theo transaction (an toàn khi chạy lặp lại). Các job đã kết thúc từ bản cũ nhận mốc thời gian migrate làm `finished_at_secs` để tránh bị dọn ngay lập tức.
4. Để khôi phục về bản cũ, phải trả lại đồng bộ cả file chạy cũ lẫn bản sao lưu `data/` trước nâng cấp — không chạy binary cũ trên database đã nâng cấp schema.

## Kiểm thử xác minh

- Các unit test Rust kiểm tra `SaveQueue`, tranh chấp ghi SQLite đồng thời, race condition giữa xóa/lưu và dọn dẹp/ghim job, retry receipt, dùng chung recording và migration dữ liệu cũ trên database tạm (không gọi Gemini).
- Kịch bản trình duyệt `packaging/save-safety.cjs` dùng Playwright + trình duyệt nhân Chromium chạy trên bundle release thực tế với endpoint sinh nội dung giả lập HTTP 503:
  - Ở `v0.11.1` (xem [biên bản kiểm thử v0.11.1](../portable-verification-v0.11.1.md)), toàn bộ **12/12 nhóm kiểm thử** đều đạt (bao gồm Nhóm 11: bảo toàn nội dung khi tái sinh lỗi ở `F1`, và Nhóm 12: giữ cảnh báo bản thu cũ qua hủy chờ / sửa kịch bản / Check again ở `F2`), cùng **375** server-feature unit tests đạt.
