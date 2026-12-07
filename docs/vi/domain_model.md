# Mô hình miền nghiệp vụ (Domain Model)

> 🌐 **Tiếng Việt** · [English](../en/domain_model.md)

Mọi kiểu dữ liệu nghiệp vụ nằm hoàn toàn trong `src/domain/`, thuần Rust với derive `serde`, không phụ thuộc Dioxus, HTTP hay SQLite. Quy tắc kiểm tra nằm trong `validation.rs` và các phương thức `validate()` của command.

## Bản thiết kế đề thi (Format)

### `FormatId` & `ExamFormat`
- `FormatId`: `IeltsListening` | `HsgNational`. `FormatId::format()` trả về cấu hình preset chuẩn.
- `ExamFormat`: `id`, `name`, `total_points` (IELTS `40`, HSG `5.0`), `listening_minutes`, `check_minutes`, `parts: Vec<PartSpec>`, `candidate_fields: Vec<String>` (khối thông tin thí sinh in đầu bản DOCX toàn đề: HSG có `"Họ và tên"`, `"Số báo danh"`, `"Số phách"`, `"Điểm"`; IELTS để trống). `check_consistency()` kiểm tra đánh số câu liên tục từ `1`, mọi Part đều có task và đủ số giọng mặc định.

### `PartSpec`, `TaskSpec`, `TaskKind`, `WordLimit`
- `PartSpec`: `number`, `title`, `passage_kind` (`Conversation | Interview | Monologue | Excerpt`), `playback` (`Once | Twice`), `target_minutes_min/max`, `default_speakers`, `tasks: Vec<TaskSpec>`, `speaker_role_hint`.
- `TaskSpec`: `kind: TaskKind`, `first_item`, `last_item`, `topic_hint`. Các biến thể của `TaskKind`:
  - `TrueFalseNotGiven`, `WhoMentioned { guests }`, `MultipleSelect { choose, options }`, `MultipleChoice { options }`, `ShortAnswer(WordLimit)`, `SummaryCompletion(WordLimit)`, `NoteCompletion(WordLimit)`, `SentenceCompletion(WordLimit)`, `Matching { options }`.
- `WordLimit`: `max_words` + `allow_number` (`"NO MORE THAN n WORDS"` hoặc `"AND/OR A NUMBER"`).

## Nhân vật & Giọng đọc (Speakers & Voices)

- `SpeakerConfig`: `label` (`"Speaker A"`, `"Speaker B"`, ...), `gender` (`Female | Male`), `accent` (9 vùng tiếng Anh: Anh, Mỹ, Úc, Canada, New Zealand, Ireland, Scotland, Nam Phi, Ấn Độ), `role` (quyết định `delivery_style()` cố định trên mọi lượt thoại), `voice: VoiceChoice` (`Auto | Assigned(Voice) | Chosen(Voice)`).
- `Voice`: `id`, `name`, `gender`, `accent`, `description`, `source: VoiceSource` (`Library | Designed`).
- `VoiceDesignRequest`: `name` (1–60 ký tự), `description` (20–500 ký tự, tối thiểu 10 chữ cái mô tả tuổi, âm sắc, vùng miền, nhịp độ bằng tiếng Anh), `gender`, `accent`.

### Phát hiện lỗi thời bằng suy diễn (`Stale`)
- Kịch bản lưu nhóm người nói ban đầu ở `Passage.written_for`; phần thi lưu `ExamPart.recorded_for` và `ExamPart.recorded_lines`.
- `speakers_changed` / `recording_stale()` kiểm tra khi thay đổi nhân vật hoặc giọng đọc.
- Khi sửa hoặc tạo lại kịch bản, `ExamPart::script_recording_stale()` so sánh các dòng thoại hiện tại với `recorded_lines` (nếu có); trên UI trang Exam, `ExamState::audio_script_stale()` dùng kiểm tra này cho tất cả các Part và chỉ fallback về cờ `SavedExam.recording_stale` cho dữ liệu đề lưu từ phiên bản cũ.

## Nội dung kịch bản & Câu hỏi (`Passage`, `Task`, `Item`, `Answer`)

### `Passage` & Ngôn ngữ đánh dấu (`speech.rs`)
- `Passage`: `part`, `topic`, `lines: Vec<Line { speaker, text }>`, `written_for: Vec<SpeakerConfig>`.
- **`Passage::parse` (chặt chẽ trong `v0.11.1`):** Đọc văn bản `"Speaker A: ..."`: nếu gặp dòng trông như nhãn người nói lạ (ví dụ `"Speaker C:"` trong Part chỉ có 2 người) hoặc nhãn thiếu dấu hai chấm (`"Speaker B Yes."`), hàm **báo lỗi rõ kèm số dòng** (1-based) thay vì gộp nhầm vào lời người nói trước; chuẩn hóa hoa/thường cho nhãn hợp lệ (`"speaker b:"` -> `"Speaker B"`), nhưng vẫn cho phép dòng tiếp nối hợp lệ như `"Time: ten sharp."`. `Passage::parse_edited` áp dụng thêm quy tắc phân biệt chính xác chữ hoa/thường khi giáo viên sửa tay.
- **Các góc nhìn văn bản:**
  - `script_text()`: giữ nguyên speech tag (hiển thị cho giáo viên trên UI).
  - `transcript_text()`: bỏ toàn bộ speech tag (dùng cho prompt sinh câu hỏi, in đề và tải transcript).
  - `plain_text()`: văn bản thuần dùng cho grounding đáp án.
  - `size_problem()`: báo lỗi nếu vượt `MAX_PASSAGE_LINES` (`200`), `MAX_PASSAGE_WORDS` (`3.000`) hoặc `MAX_PASSAGE_CHARS` (`30.000`).
- **Speech markup (`speech.rs`):** Chỉ xin `EXAM_SPEECH_TAGS` (`<sigh>`, `<cough>`, `<laugh>`, `<chuckle>`) ở giữa câu trong chế độ `expressive`; các thẻ bị model đọc thành chữ (`<long pause>`, `<whispers>`) và mọi thẻ/ghi chú sai cú pháp đều bị `markup_problems` cảnh báo hoặc loại bỏ trước khi in.

### `Task`, `Item`, `Answer`
- `Task`: `spec`, `instruction`, `shared_options`, `summary: Option<String>` (chứa các chỗ trống `(n)______`), `items: Vec<Item>`. Các phương thức `printed_summary()`, `prints_stems()`, `printed_shared_options()` quy định chính xác phần nào được in ra Markdown và DOCX.
- `Item`: `number`, `stem`, `options`, `answer: Answer`, `evidence` (trích dẫn nguyên văn từ kịch bản).
- `Answer`: `{ "kind": "letters" | "text" | "tfng", "value": ... }`. Với `text`, phần tử đầu tiên là đáp án chuẩn (canonical), các phần tử sau là biến thể chấp nhận.

## Thực thể gốc & Audio (`Exam`, `ExamPart`, `AudioTrack`, `AudioProgram`)

- `Exam`: `id: Uuid`, `format`, `title`, `theme`, `parts: Vec<ExamPart>`. `answer_key()` gom đáp án theo số thứ tự; `is_complete()` kiểm tra tính **đầy đủ về mặt cấu trúc** (mỗi Part đều có `passage` và mỗi `TaskSpec` đều có `Task` — không phản ánh đề đã sạch issue nội dung hay chưa).
- `ExamPart`: `spec`, `speakers`, `passage`, `tasks`, `audio`, `recorded_for`, `recorded_lines`.
- `AudioTrack`: `container`, `sample_rate`, `duration_ms`, `location` (lưu `job_id`, stream qua `/audio/{job_id}`).
- `AudioProgram::for_format(&ExamFormat)`: sinh danh sách đoạn âm thanh có thứ tự (`Music`, `Tone`, `Silence`, `Announcement`, `Passage`, phát lại cho Part `Twice`, thời gian kiểm tra cuối đề).

## Nhà cung cấp văn bản & Chi phí (`TextProvider`, `Usage`)

- `TextProvider`: `Gemini` | `Anthropic`, `resolve(choice, default)` chọn theo giao diện hoặc `TEXT_PROVIDER` (không tự động chuyển sang hãng kia khi gặp lỗi).
- `Usage`: lưu số `requests`, `reused`, `input_tokens`, `cached_tokens`, `output_tokens`, `thinking_tokens`, `micro_usd`, `unpriced`.
- `UsageStep`: `Topic` | `Script` | `Questions` | `Recording` | `Voices` | `Naming`.
- `ExamUsage`: tổng hợp chi phí theo từng bước (bao gồm cả các lần chạy lỗi hoặc đã bị thay thế) kèm ngưỡng cảnh báo `budget_micro_usd`.

## Lệnh & Quy tắc kiểm tra (`commands.rs`, `validation.rs`)

- **Các command (`validate()` trước khi gọi AI):**
  - `PassageRequest`: kiểm tra độ dài chủ đề (`10–500` ký tự), số lượng/nhãn nhân vật, cờ `expressive`.
  - `TaskRequest`: kịch bản không rỗng và không vượt `size_problem`, nhãn sử dụng khớp cấu hình.
  - `AudioRequest` / `ExamAudioRequest`: kịch bản không vượt quá giới hạn, mọi nhân vật đã có giọng cụ thể (cấm `Auto`, cấm dùng chung giọng trong một Part, cấm sai giới tính, kiểm tra quyền sở hữu designed voice trên project API key hiện tại), cờ `fresh` cho chế độ "New take". (Lưu ý: hiện tại pipeline sinh đề ánh xạ `FormatId` sang preset tích hợp sẵn.)
- **Grounding & Quy tắc đáp án (`validation.rs`):**
  - `occurs_in_normalized` bắt buộc khớp theo **ranh giới từ và số** (khoảng trắng hoặc đầu/cuối chuỗi sau khi chuẩn hóa và bỏ speech tag), loại bỏ lỗi khớp chuỗi con (`"art"` trong `"department"`, `"5"` trong `"15"`).
  - Với `Answer::Text`: kiểm tra **từng biến thể** trong danh sách đáp án — đáp án chính (`variants[0]`) không khớp trả về **`Error`**, biến thể phụ (`variants[1..]`) không khớp trả về **`Warning`**; chấp nhận tương đương số đếm/dấu phẩy (`parse_cardinal_value`, ví dụ `"100"` ↔ `"one hundred"`, `"2,500"` ↔ `"2500"`).
  - Kiểm tra `WordLimit` (khi có `"AND/OR A NUMBER"`, một token số hoặc dãy từ số đếm được tính miễn phí).
  - Kiểm tra cấu trúc in ấn: thiếu `(n)______` trong `summary`, thiếu `___` trong `SentenceCompletion`, cảnh báo phần thừa không được in.
  - **Giới hạn thiết kế:** Với `MultipleChoice`, `TrueFalseNotGiven`, `Matching` và `WhoMentioned`, validator kiểm tra chặt cấu trúc, chữ cái phương án và sự tồn tại nguyên văn của câu `evidence`, chứ **không** xác minh tính suy luận logic giữa `evidence` và đáp án.

## Lỗi miền (`DomainError`)

`DomainError::{InvalidRequest, InvalidPassage, InvalidTask}(String)` trả về thông điệp thân thiện cho giáo viên (không chứa mã HTTP hay stack trace). Các lỗi hạ tầng (`LlmError`, `TtsError`, `AudioError`) được chuyển đổi tại tầng `application`.
