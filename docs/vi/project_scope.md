# Phạm vi dự án (Project Scope)

> 🌐 **Tiếng Việt** · [English](../en/project_scope.md)

## Mục tiêu

Cung cấp cho giáo viên luyện thi một công cụ có thể tạo nhanh từ một chủ đề ra trọn bộ bản nháp đề thi Nghe (một phần hoặc cả 4 phần): kịch bản thoại, câu hỏi, đáp án kèm bằng chứng, bản transcript và file âm thanh. Giáo viên trực tiếp rà soát và chỉnh sửa; công cụ không tự nhận tạo ra đề thi chính thức.

## Trong phạm vi (In scope)

- **Định dạng đề thi dưới dạng dữ liệu:** Có sẵn **IELTS Listening** và **HSG Quốc gia (Listening)**; kiểu `ExamFormat` trong miền nghiệp vụ hỗ trợ định nghĩa tùy chỉnh, dù luồng sinh nội dung hiện tại ánh xạ `FormatId` vào hai preset dựng sẵn.
- **Sinh kịch bản theo ngữ cảnh:** Phù hợp loại bài nghe (hội thoại, phỏng vấn, độc thoại, trích đoạn) và các dạng câu hỏi sẽ sinh ở bước sau.
- **Sinh câu hỏi theo từng `TaskKind`:** Đi kèm bộ kiểm tra tự động ràng buộc đáp án điền từ theo ranh giới từ/số, kiểm tra giới hạn từ, chữ cái phương án, đánh số câu và sự xuất hiện nguyên văn của câu `evidence`.
- **Xuất tài liệu:** Xuất đề thi, đáp án và transcript ra Markdown và Microsoft Word (`.docx`).
- **Lưu trữ trên server:** Lưu đề thi đang soạn kèm chủ đề và tham chiếu bản thu âm vào SQLite để mở lại bất cứ lúc nào.
- **Âm thanh hoàn chỉnh:** Thu âm từng phần hoặc cả đề có đầy đủ nhạc hiệu, tiếng bíp, lời dẫn phát thanh viên, khoảng lặng chuyển ý và phát lại (cho Part nghe 2 lần) qua hàng đợi job chạy nền.
- **Giọng đọc đa vùng miền:** 9 giọng tiếng Anh bản ngữ (`British`, `American`, `Australian`, `Canadian`, `New Zealand`, `Irish`, `Scottish`, `South African`, `Indian`), tự động phân bổ không trùng lặp trong cùng một Part, hỗ trợ nghe thử, đổi giọng hoặc dùng Voice Design để tạo giọng mới từ mô tả; hỗ trợ thẻ diễn xuất phi ngôn ngữ (`<sigh>`, `<cough>`, `<laugh>`, `<chuckle>`) và phát hiện kịch bản/âm thanh bị cũ (`stale`).
- **Tùy chọn nhà cung cấp văn bản:** Dùng **Google Gemini** hoặc **Anthropic Claude** để viết văn bản (chọn qua `TEXT_PROVIDER` hoặc ngay trên giao diện), mỗi hãng dùng API key riêng. Thu âm, mẫu giọng và thiết kế giọng luôn chạy qua Gemini.
- **Minh bạch chi phí & tiết kiệm tài nguyên:** Đo lường chi phí thực tế từng bước và từng đề, cảnh báo ngân sách (`EXAM_BUDGET_USD`, không chặn), cache từng chunk giọng nói theo cơ chế single-flight (`IN_FLIGHT` lock) để không phải trả tiền lặp lại cho đoạn giống nhau.
- **Triển khai đa dạng:** Chạy qua Docker, bản Portable Windows `.exe` / Linux AppImage (`--portable`), hoặc dịch vụ nền Windows (NSSM `--service NAME`) mở qua **Cloudflare Tunnel (`PUBLIC_PORT` / `PUBLIC_HOST`) + Cloudflare Access**.

## Ngoài phạm vi (Out of scope)

- Chấm bài thi, lưu điểm học viên, tài khoản thí sinh hay thống kê kết quả học tập.
- Các kỹ năng Đọc (Reading), Viết (Writing), Nói (Speaking).
- Cam kết tương đương đề thi thật của các hội đồng khảo thí.
- Cộng tác chỉnh sửa đồng thời thời gian thực kiểu Google Docs.

## Không thuộc mục tiêu ngắn hạn (Non-goals)

- Tính năng SaaS đa người thuê (thu phí theo người dùng, quản lý tổ chức).
- Tự động fallback từ nhà cung cấp text này sang nhà cung cấp kia khi gặp lỗi (một lần chạy chỉ dùng đúng nhà cung cấp đã chọn).
- Fine-tune model riêng; chất lượng dựa vào prompt engineering và lớp kiểm tra hợp lệ.

## Tiêu chuẩn chất lượng

- Mọi đáp án/câu hỏi đều đi qua bộ kiểm tra và hiển thị rõ các vấn đề (`Error` / `Warning`) ngay cạnh bản nháp.
- Tầng `domain` và `export` được kiểm thử đơn vị độc lập, biên dịch được trên cả `wasm32` và `server`.
- Không ghi API key vào URL hay log; API key chỉ truyền qua header (`x-goog-api-key`, `x-api-key`) và không gửi ngược về trình duyệt.
- Các gọi Gemini gửi kèm `"store": false`. Anthropic Messages API không giữ trạng thái hội thoại nhưng tuân theo chính sách lưu giữ dữ liệu của tổ chức sở hữu key.
- Mục tiêu chi phí tham khảo ở bảng giá dự kiến 2027 là `≤ $0.70` cho 1 đề IELTS đầy đủ (số đo thực tế ở bản `0.8.0` là `$0.728` với Gemini và khoảng `$0.77` khi dùng Claude viết text — phần lớn nằm ở chi phí thu âm TTS).
- Hai nhân vật trong cùng một Part không bao giờ dùng chung một giọng đọc và mỗi giọng phải khớp giới tính đã cấu hình (bị chặn ngay trước khi khởi tạo job thu âm nếu vi phạm).
