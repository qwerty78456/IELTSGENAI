# Kiến trúc hệ thống (Architecture)

> 🌐 **Tiếng Việt** · [English](../en/architecture.md)

Một binary Rust duy nhất (Dioxus 0.7 fullstack) biến một **chủ đề (topic)** thành một **phần thi nghe (listening exam part)** hoặc cả bài thi hoàn chỉnh: kịch bản thoại, câu hỏi, đáp án kèm bằng chứng, transcript và âm thanh cho mọi định dạng bài thi được mô tả trong `domain`. Hệ thống đi kèm hai định dạng dựng sẵn: **IELTS Listening** và **HSG Quốc gia (Listening)**.

## Miền ngữ cảnh (Bounded Context)

**Tạo đề thi Nghe (Listening Assessment Generation):** Mọi tài liệu giáo viên cần để tổ chức một bài kiểm tra Nghe, được sinh ra ở dạng **bản nháp (draft)** để giáo viên rà soát. Ngoài phạm vi: chấm bài, quản lý thí sinh, cam kết chuẩn đề thi chính thức hay các kỹ năng khác.

```
                    ┌───────────────────────────────────────────┐
   giáo viên ─────► │  UI (Dioxus, wasm)                        │
                    │  ui/views/{home,exam,voices,navbar}.rs    │
                    └───────────────┬───────────────────────────┘
                                    │ #[server] calls (HTTP, serde); GET /audio/{job_id} & /voice-sample/{voice_id}
                    ┌───────────────▼───────────────────────────┐
                    │  Application (use cases)                  │
                    │  application/{topics,passages,tasks,audio}│
                    │  + voices, exams, usage, settings, naming │
                    └──────┬─────────────────────────┬──────────┘
                           │ kiểm tra với            │ thích ứng qua
                    ┌──────▼──────────┐       ┌──────▼──────────────────────┐
                    │  Domain (thuần) │       │  Infrastructure (server)    │
                    │  format, exam,  │       │  llm/gemini  llm/claude     │
                    │  passage, task, │       │  llm/text    prompts        │
                    │  speaker, voice,│       │  tts         audio (wav,    │
                    │  speech, usage, │       │  (voices)    program)       │
                    │  provider,      │       │  jobs        exams, usage   │
                    │  validation,    │       │  config      secrets        │
                    │  audio program  │       │  startup     rate_limiter   │
                    └─────────────────┘       │  ingress     instance       │
                           ▲                  └─────────────────────────────┘
                    ┌──────┴──────────┐
                    │  Export (thuần) │  markdown + docx + naming (paper / key / transcript)
                    └─────────────────┘
```

**Quy tắc phụ thuộc:** `ui → application → {domain, infrastructure}`, `infrastructure → domain`, `export → domain`. Tầng `domain` và `export` tuyệt đối không import Dioxus, `reqwest`, `sqlx` hay `tokio`, nên biên dịch được cho cả `wasm32` lẫn `server` và chạy unit test bằng lệnh `cargo test` thông thường.

## Bản đồ module (`src/`)

- `src/main.rs`: Điểm vào khởi tạo route; bản server gọi `infrastructure::startup::run(App)`.
- `src/domain/`: Thuần Rust, chạy trên cả WASM và server:
  - `format.rs`: `ExamFormat` (+ `candidate_fields`), `PartSpec`, `TaskSpec`, `TaskKind`, `WordLimit`, `PlayCount`, `PassageKind` và hai preset `ExamFormat::ielts_listening()`, `ExamFormat::hsg_national()`.
  - `speaker.rs`: `SpeakerConfig` (nhãn, giới tính, giọng vùng miền, vai trò, `VoiceChoice`), 9 `Accent`, `SpeakerRole::delivery_style()`.
  - `voice.rs`: `Voice`, `VoiceSource` (`Library | Designed`), `VoiceChoice`, `assign_voices`, `assign_exam_voices`, `voice_conflicts`, `speaker_change`, `VoiceDesignRequest`.
  - `passage.rs`: `Passage` / `Line`, parser đọc kịch bản `"Speaker A: ..."` (từ chối nhãn lạ hoặc thiếu dấu `:` ngay tại dòng lỗi và chuẩn hóa chữ hoa/thường cho nhãn hợp lệ), `written_for` + `speakers_changed`, `size_problem` (200 lượt, 3.000 từ, 30.000 ký tự).
  - `speech.rs`: Ngôn ngữ đánh dấu giọng nói (`SPEECH_TAGS`, `EXAM_SPEECH_TAGS`, `display_text`, `speech_text`, `markup_problems`).
  - `task.rs`: `Task`, `Item`, `Choice`, `Answer` (`letters | text | tfng`), các phương thức quyết định phần được in ra giấy (`printed_summary`, `prints_stems`, `printed_shared_options`) dùng chung giữa Markdown và DOCX.
  - `usage.rs`: `Usage` (tokens + micro-USD), `UsageStep`, `ExamUsage`.
  - `provider.rs`: `TextProvider { Gemini, Anthropic }` (`TEXT_PROVIDER`, env names, `resolve(choice, default)` không fallback tự động sang hãng kia).
  - `exam.rs`: Thực thể gốc `Exam`, `ExamPart` (lưu `recorded_for` và `recorded_lines` để tính `recording_stale()` và `script_recording_stale()`), `answer_key()`, `is_complete()`.
  - `audio.rs`: `AudioTrack`, `AudioProgram` (nhạc hiệu, tiếng bíp, khoảng lặng, lời dẫn, phát lại suy diễn từ format).
  - `validation.rs`: Bất biến miền nghiệp vụ (`validate_speakers`, `validate_passage`, `validate_task`, `validate_exam`) -> `Vec<ValidationIssue>`, kiểm tra grounding theo ranh giới token (`occurs_in_normalized`), kiểm tra từng biến thể đáp án `Answer::Text` và tương đương số nguyên (`"100"` ↔ `"one hundred"`).
  - `commands.rs`: `PassageRequest`, `TaskRequest`, `AudioRequest`, `ExamAudioRequest`.
- `src/application/`: Các hàm `#[server]` (mọi hàm đều gọi `ingress::require_app_access()?` ở đầu — được bảo vệ bởi unit test `application::tests::every_server_function_checks_app_access`):
  - `topics.rs` (`suggest_topic`), `passages.rs` (`generate_passage`), `tasks.rs` (`generate_task`), `naming.rs` (`summarize_topics`): đều nhận `provider: Option<TextProvider>` giao cho `TextClient::from_config`.
  - `audio.rs` (`start_part_audio`, `start_exam_audio`, `audio_job_status`), `usage.rs` (`exam_usage`, `usage_totals`), `settings.rs` (`api_key_status`, `set_api_key`), `voices.rs` (`voice_catalogue`, `voice_preview`, `design_voice`, `designed_voices`, `delete_voice`), `exams.rs` (`save_exam`, `list_exams`, `load_exam`, `delete_exam`).
- `src/infrastructure/`: Chỉ biên dịch khi bật feature `server`:
  - `config.rs`, `secrets.rs`, `startup.rs`, `ingress.rs`, `instance.rs`, `rate_limiter.rs`, `pricing.rs`.
  - `llm/gemini.rs`, `llm/claude.rs`, `llm/text.rs` (`TextClient`), `prompts/`.
  - `tts/`: `voices.rs` (`default_voices.json` + ghi đè `voices.json` v2), `synthesize.rs` (`plan_passage`), `cache.rs` (single-flight theo từng đường dẫn cache qua khóa `IN_FLIGHT`), `samples.rs`, `designed.rs`.
  - `audio/`: `wav.rs` (xử lý PCM16 thuần Rust, không phụ thuộc crate ngoài), `program.rs` (`render_program`).
  - `jobs/`: `store.rs`, `worker.rs` (`spawn_part_audio`, `spawn_exam_audio`, `take_usage_and_seal` / `flush_late_usage` cho chunk trễ, dọn dẹp theo lịch mỗi giờ), `serve.rs` (Axum route stream WAV hỗ trợ `Range` với `Cache-Control: private, no-cache`).
  - `exams.rs`, `usage.rs`: Lưu trữ SQLite (`data/jobs.db`).
- `src/export/`: `markdown.rs`, `docx.rs` (`docx-rs`), `naming.rs`.
- `src/ui/`: Components (`DebugInfoBox`, `KeySetup`, `SpeakerCards`, `TextProviderPicker`, `VoicePicker`, `ScriptEditor`, `TaskEditModal`, `SaveStatusPanel`,...) và các trang (`home`, `exam`, `voices`, `navbar` hiển thị phiên bản `v0.11.1`).

## Luồng sinh đề & xác thực chất lượng

1. **Sinh văn bản (`topics`, `passages`, `tasks`, `naming`):** Gọi đồng bộ qua `TextClient` tới Gemini Interactions API (`POST /v1beta/interactions`, `store: false`, `gemini-3.8-flash` / `gemini-3.5-flash-lite`) hoặc Anthropic Messages API (`POST /v1/messages`, không đọc `ANTHROPIC_BASE_URL`/`ANTHROPIC_AUTH_TOKEN`, không theo redirect để tránh rò rỉ `x-api-key`).
2. **Bảo toàn dữ liệu khi tái sinh lỗi (`v0.11.1`):** Trong `exam.rs` và `home.rs`, các thao tác tạo lại kịch bản (`run_part_script`), câu hỏi (`run_part_tasks`) hoặc thu âm (`run_exam_audio`) giữ nguyên dữ liệu cũ khi gọi API thất bại hoặc bị hủy; nhánh lỗi không tự động `auto_save` bản nháp rỗng hay gọi prefetch đặt tên file.
3. **Kiểm tra hợp lệ (`validation.rs`):**
   - Đáp án điền từ và câu `evidence` phải xuất hiện trong kịch bản đã chuẩn hóa theo ranh giới từ/số (`occurs_in_normalized` chặn khớp nhầm `"art"` trong `"department"`, `"5"` trong `"15"`), chấp nhận tương đương số nguyên. Mọi biến thể trong `Answer::Text` đều bị kiểm tra (đáp án chính lỗi là `Error`, biến thể phụ lỗi là `Warning`).
   - **Giới hạn đã biết:** Với các dạng MCQ, T/F/NG, Matching và WhoMentioned, bộ kiểm tra xác thực chặt cấu trúc, chữ cái lựa chọn và sự tồn tại nguyên văn của `evidence`, chứ **không** kiểm chứng suy luận ngữ nghĩa rằng `evidence` thực sự dẫn ra đúng đáp án. Giáo viên cần đọc rà trước khi sử dụng.
   - Dù `ExamFormat` serialize được trong `SavedExam`, các request sinh đề và `jobs/worker.rs` hiện ánh xạ `FormatId` (`IeltsListening` / `HsgNational`) vào hai preset dựng sẵn.

## Tổng hợp giọng nói, Cache & Job chạy nền

- Mỗi giọng nằm trong pool vùng miền mở rộng của Google (`default_voices.json`), đảm bảo trong một Part không bao giờ có hai nhân vật dùng chung giọng nói.
- `plan_passage` chia kịch bản thành các chunk `<= 200` từ và tối đa 2 giọng `Library` mỗi request (`Designed` voice luôn đọc từng lượt riêng).
- `tts/cache.rs` dùng khóa `IN_FLIGHT` (`Arc<tokio::sync::Mutex<()>>`) theo từng đường dẫn cache để gộp các yêu cầu `Reuse::Allow` trùng khóa đang chạy song song thành một lần gọi TTS duy nhất; nút "New take" (`Reuse::Refresh`) bỏ qua tái sử dụng để tạo bản thu mới.
- Khi job ghi âm thất bại giữa chừng, `GeminiClient::take_usage_and_seal` + `flush_late_usage` chốt phần chi phí của các chunk đang chạy dở khi chúng hoàn tất mà không đếm trùng.
- Mỗi giờ từ lúc khởi động, tác vụ nền dọn các job không còn được `SavedExam` tham chiếu quá `AUDIO_RETENTION_HOURS` (nếu đặt `= 0`, việc xóa recording bị tắt nhưng vòng lặp nền vẫn tiếp tục dọn `SPEECH_CACHE_HOURS` và voice sample quá 30 ngày).

## Lưu trữ đề thi & Triển khai (Deployment + Ingress)

- Đề thi đang soạn được tự động lưu (`SaveQueue`, optimistic concurrency) vào bảng `exams` trong SQLite. Trạng thái bản thu âm cũ do kịch bản đổi được tính từ `ExamPart::recorded_lines` (`ExamState::audio_script_stale`), chỉ fallback về cờ `SavedExam.recording_stale` đối với đề lưu ở phiên bản cũ.
- Mọi request vào `#[server]` đều qua `ingress::require_app_access()`:
  - **Local:** Server bind loopback, cổng chính, không header proxy, `Host`/`Origin` là máy cục bộ, không đến từ trang khác (`Sec-Fetch-Site`). Cho phép mọi thao tác bao gồm nhập API key trên trình duyệt, xóa giọng thiết kế và `/instance`.
  - **Published:** Đi qua `PUBLIC_PORT` với `Host`/`Origin` khớp `PUBLIC_HOST` (dành cho Cloudflare Tunnel + Access). Cho phép thiết kế giọng nhưng cấm nhập key, xóa giọng hoặc dừng server.
  - **Remote:** Mọi nguồn còn lại (bao gồm cross-site/same-site, DNS rebinding, hoặc kết nối trên bind mạng `0.0.0.0`). Server bind loopback từ chối mọi Remote request.
- Khi cổng hoặc khóa thư mục dữ liệu (`DATA_DIR/instance.lock`) bị tiến trình khác của chính app chiếm giữ trên loopback, launcher tương tác hỏi `[y/N]` để tiếp quản (`POST /instance/stop` có token bí mật trong `instance.json`; với Windows Service sẽ dựng một helper PowerShell bật lại service sau khi bản chạy tay kết thúc).
- Trên giao diện, thanh `#navbar` hiển thị phiên bản `v0.11.1`, cả hai trang có hộp `DebugInfoBox` hỗ trợ sao chép nhanh ngữ cảnh chẩn đoán an toàn (không chứa API key). Workflow `.github/workflows/ci.yml` chạy `cargo fmt --check`, 3 target `cargo check --locked` và 2 bộ unit test miễn phí trên mỗi push/PR.

## Lộ trình sản phẩm theo thứ tự

1. Xuất âm thanh MP3 qua `ffmpeg`.
2. Xác thực người dùng (mật khẩu chung hoặc kiểm JWT của Cloudflare Access `B4`) và giới hạn tài nguyên theo người dùng.
3. Tạo lại từng câu hỏi riêng lẻ kèm thông tin lỗi từ validator đưa ngược vào prompt.
4. Hỗ trợ lưu trạng thái trên trang Một phần (`One part`).
5. Rà soát thính giác mù (blind listening review) bởi PO cho một số giọng vùng miền tạm giữ theo nhãn danh mục và cập nhật `default_voices.json`.
6. Voice Replication (nhân bản giọng nói từ mẫu ghi âm thật — chưa đưa vào lộ trình ngắn hạn vì Voice Design đã đáp ứng nhu cầu mô tả bằng chữ).
7. Tối ưu Claude text sau khi đo bằng paid probe: structured outputs cho JSON câu hỏi, prompt caching phần tiền tố dùng chung trong Part, streaming, tách thống kê chi phí theo từng hãng, và lưu lựa chọn nhà cung cấp text trên trang Một phần.
