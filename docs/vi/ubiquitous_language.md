# Từ điển thuật ngữ (Ubiquitous Language)

> 🌐 **Tiếng Việt** · [English](../en/ubiquitous_language.md)

Các thuật ngữ chuẩn của miền nghiệp vụ **Tạo đề thi Nghe (Listening Assessment Generation)** dùng thống nhất trong mã nguồn, prompt, tài liệu và trao đổi. Tên kiểu dữ liệu trong `src/domain/` khớp với các thuật ngữ này.

| Thuật ngữ | Ý nghĩa | Không dùng |
|---|---|---|
| **Format (`ExamFormat`)** | Bản thiết kế của một đề thi: danh sách phần thi, quy tắc phát audio, kế hoạch câu hỏi, thời lượng. Hai định dạng có sẵn là IELTS Listening và HSG Quốc gia. | "template", "mode" |
| **Part (`PartSpec`)** | Một đoạn ghi âm cùng các block câu hỏi đi kèm. Đánh số 1–4 ở cả hai định dạng. | "section" (tên cũ của IELTS; không dùng trong code) |
| **Passage** | Kịch bản của một Part: các dòng thoại theo thứ tự gắn với nhãn người nói. | "script" chấp nhận được trên UI; tên kiểu là `Passage` |
| **Passage kind (`PassageKind`)** | Hội thoại (`Conversation`), Phỏng vấn (`Interview`), Độc thoại (`Monologue`), Trích đoạn bài nói (`Excerpt`). Đề thi và phát thanh viên dùng `description()`, UI và prompt dùng `label()`. | |
| **Playback (`PlayCount`)** | `Once` (nghe 1 lần) hoặc `Twice` (nghe 2 lần). Quyết định số lần phát lại trong chương trình audio. | |
| **Speaker (`SpeakerConfig`)** | Nhân vật xuất hiện trong bài nghe: nhãn + giới tính + giọng vùng miền + vai trò + lựa chọn giọng nói. Nhãn luôn là "Speaker A", không dùng tên riêng làm nhãn. | "voice" (đó là `Voice`) |
| **Voice (`Voice`)** | Giọng đọc TTS gán cho một Speaker, định danh bằng ID. Hai người nói trong cùng một Part không bao giờ dùng chung một giọng. | "speaker", "actor" |
| **Library voice (`VoiceSource::Library`)** | Giọng dựng sẵn của Google (Extended Voice Library như `en-gb-advisor-1`, hoặc giọng classic). | |
| **Designed voice (`VoiceSource::Designed`)** | Giọng tạo bằng Voice Design từ mô tả của giáo viên (`VoiceDesignRequest`: tên, mô tả, giới tính, giọng vùng miền; ID `voice_…`). Thuộc Google project của API key (tối đa 200 giọng, lưu 1 năm từ lần dùng cuối), luôn do giáo viên chủ động chọn (`Chosen`) và được đọc từng lượt trong request riêng. App chỉ xóa các giọng thiết kế do chính mình tạo. | "custom voice", "cloned voice" (thuộc Voice Replication, chưa làm) |
| **Voice pool** | Danh sách giọng danh mục theo một vùng miền và giới tính, sắp xếp theo mức độ tương phản ưu tiên. | |
| **Voice choice (`VoiceChoice`)** | Cách Speaker nhận giọng: `Auto` (chưa gán), `Assigned` (app tự gán), hoặc `Chosen` (giáo viên chọn, được giữ nguyên). | |
| **Voice catalogue (`VoiceCatalogue`)** | Toàn bộ giọng server cung cấp cho speaker và phát thanh viên: pool dựng sẵn cộng phần ghi đè từ `voices.json`. | "voice list" (được dùng ở UI) |
| **Voice sample (`VoiceSample`)** | Đoạn thu ngắn của một giọng, tạo một lần và lưu cache cho nút "Nghe thử". | "preview" |
| **Delivery style (`SpeakerRole::delivery_style`)** | Vài từ mô tả sắc thái nói ("polite and helpful"), gửi kèm văn bản nhưng không bị đọc thành tiếng; cố định cho mọi lượt nói của một vai (không đổi theo từng dòng để tránh trôi giọng). | "stage direction" |
| **Speech tag (`speech::SPEECH_TAGS`, `EXAM_SPEECH_TAGS`)** | Âm thanh phi ngôn ngữ viết trong ngoặc nhọn `<sigh>` để model TTS diễn thay vì đọc chữ. Kịch bản chỉ xin `<sigh>`, `<cough>`, `<laugh>`, `<chuckle>` ở giữa câu; bản transcript/câu hỏi/kiểm chứng đáp án sẽ loại bỏ thẻ này. | "[sigh]", "(laughs)", "emotion tag" |
| **Backchannel** | Phản hồi ngắn của người nghe xen giữa lượt nói người kia, viết `|mhm|`. Chỉ nhận diện trong request 2 giọng trên Flash TTS; không chủ động yêu cầu sinh và không in ra giấy. | |
| **Expressive script (`PassageRequest::expressive`)** | Kịch bản được phép chèn rải rác vài speech tag; mặc định bật cho tác vụ mới. | "emotional script" |
| **Transcript (`Passage::transcript_text`)** | Lời thoại người nghe thực sự nghe thấy (đã bỏ speech tag): dùng để in, xuất file và trích dẫn cho prompt sinh câu hỏi. Còn **script** (`script_text`) giữ nguyên tag để hiển thị cho giáo viên. | |
| **Task** | Một block câu hỏi dùng chung một hướng dẫn làm bài (`TaskKind`) trên một dải câu liên tiếp. | "exercise", "section" |
| **Task kind (`TaskKind`)** | Các dạng câu hỏi: T/F/NG, WhoMentioned, MultipleSelection, MultipleChoice, ShortAnswer, Summary/Note/SentenceCompletion, Matching. | |
| **Item** | Một câu hỏi đánh số kèm đáp án (`Key`) và trích dẫn bằng chứng (`evidence`). | "question" (dùng trên UI); kiểu là `Item` |
| **Key (`Answer`)** | Đáp án được chấp nhận của một câu hỏi. | "solution" |
| **Evidence** | Trích dẫn nguyên văn từ kịch bản chứng minh cho đáp án. | |
| **Word limit (`WordLimit`)** | Giới hạn dạng `"NO MORE THAN n WORDS AND/OR A NUMBER"`. Có `AND/OR A NUMBER` thì một con số được tính miễn phí ngoài số từ; không có thì mọi token dạng chữ số bị báo lỗi. | |
| **Exam** | Thực thể gốc (`Aggregate`): kết hợp một `ExamFormat` với các Part, kịch bản, câu hỏi và bản ghi âm. | "test" trong code |
| **Answer key** | Toàn bộ đáp án sắp xếp theo đúng thứ tự số câu trong đề thi. | |
| **Audio programme (`AudioProgram`)** | Kịch bản phát âm thanh đầy đủ: nhạc hiệu, tiếng bíp, lời dẫn, khoảng lặng, đoạn hội thoại, phát lại (nếu `Twice`) và thời gian kiểm tra bài. | |
| **Recording (`AudioTrack`)** | Siêu dữ liệu và vị trí lưu file WAV đã ghép (không chứa byte audio trực tiếp). | |
| **Written for (`Passage::written_for`)** | Cấu hình nhân vật mà kịch bản được viết cho. Nếu đổi giới tính/vùng miền/vai trò sau đó, UI cảnh báo để viết lại hoặc giữ nguyên kịch bản. | |
| **Recorded for (`ExamPart::recorded_for`)** | Cấu hình nhân vật (bao gồm cả ID giọng đọc) và `recorded_lines` của kịch bản lần thu âm gần nhất. | |
| **Stale (Lỗi thời / Cũ)** | Kịch bản hoặc bản thu không còn khớp với cấu hình người nói hiện tại hoặc nội dung kịch bản đã chỉnh sửa. Được suy diễn tự động từ `written_for`, `recorded_for` và `recorded_lines` (chỉ fallback về cờ `SavedExam.recording_stale` với các đề cũ chưa có `recorded_lines`). | "dirty", "invalid" |
| **Take / New take (`AudioRequest::fresh`)** | Một lượt tổng hợp giọng nói cho kịch bản. "New take" bỏ qua cache cho phần đó và tổng hợp mới (tính phí mới). | "re-record" (trên UI) |
| **Saved exam (`SavedExam`)** | Đề thi đang soạn được lưu trên server cùng chủ đề từng phần và tham chiếu job thu âm. | "final", "record" |
| **Draft** | Kết quả trả về từ AI kèm các cảnh báo/lỗi của validator (`ValidationIssue`). Mọi kết quả đều là bản nháp cho đến khi giáo viên rà soát. | "final" |
| **Issue (`ValidationIssue`)** | Phát hiện của validator: `Error` (đáp án không dùng được) hoặc `Warning` (cần xem lại). | "bug" |
| **Grounding** | Quy tắc đáp án dạng văn bản và câu `evidence` phải xuất hiện nguyên văn theo ranh giới từ/số trong kịch bản đã chuẩn hóa. | |
| **Text provider (`TextProvider`)** | Nhà cung cấp viết văn bản (chủ đề, kịch bản, câu hỏi, tóm tắt tên file): `Gemini` (Google) hoặc `Claude` (Anthropic). Mặc định qua `TEXT_PROVIDER`, chọn ghi đè được trên giao diện; không tự động chuyển sang hãng kia khi lỗi. Giọng nói luôn dùng Gemini. | "vendor", "backend" |
| **Usage (`Usage`, `ExamUsage`)** | Thống kê sử dụng API (số request, cache tái sử dụng, token đầu vào/cache/đầu ra/thinking, chi phí micro-USD) theo từng đề và tổng thể. | "billing", "credits" |
| **Budget** | Ngưỡng chi phí mục tiêu mỗi đề (`EXAM_BUDGET_USD`); vượt ngưỡng chỉ cảnh báo, không chặn thao tác. | "quota", "limit" |
| **Teacher (Giáo viên)** | Người sử dụng chính mà sản phẩm phục vụ. | "user" |
| **Local request (`ingress::Origin::Local`)** | Request từ trình duyệt trên chính máy chủ (loopback, cổng chính, không header proxy, `Host`/`Origin` hợp lệ, không phải cross-site/same-site). Chỉ nguồn Local mới được nhập API key trên web, xóa giọng thiết kế hoặc gọi `/instance`. | "admin", "localhost request" |
| **Published request (`ingress::Origin::Published`)** | Request đi qua cổng `PUBLIC_PORT` (Cloudflare Tunnel + Access) tới server bind loopback với `Host`/`Origin` thuộc `PUBLIC_HOST` và không cross-site. Cho phép tạo giọng thiết kế nhưng không được xóa giọng hoặc nhập key. | "tunnel user" |
| **Remote request (`ingress::Origin::Remote`)** | Các nguồn còn lại (máy khác qua bind mạng, proxy ở cổng chính, cross-site, DNS rebinding). Server bind loopback từ chối mọi Remote request trên server function. | "external" |

## Thuật ngữ theo định dạng đề

- **HSG Quốc gia (Listening, 5,0 điểm, 25/35 câu theo cấu hình preset, ~30 phút):** Part 1 phỏng vấn nghe 1 lần (`TrueFalseNotGiven` + `WhoMentioned` nhãn `S/A/B`), Part 2 bài nói nghe 1 lần (`MultipleSelect` + `MultipleChoice`), Part 3 trích đoạn nghe 2 lần (`ShortAnswer`), Part 4 trích đoạn nghe 2 lần (`SummaryCompletion`), cộng 2 phút kiểm tra bài.
- **IELTS Listening (40 câu, 30 phút + thời gian chép đáp án):** 4 Part đều nghe 1 lần (hội thoại đời sống, độc thoại đời sống, thảo luận học thuật, bài giảng đại học) với kế hoạch các dạng câu hỏi chuẩn IELTS.

## Thuật ngữ đã loại bỏ

`ListeningSection`, `Section1..4`, `GenerationRequest`, `ListeningScript`, `GenerationResult` (đã thay bằng `PartSpec`, `PassageRequest`, `Passage`, `PassageDraft` / `TaskDraft`).
