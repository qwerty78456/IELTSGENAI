# IELTS & HSG National Listening Exam Generator (`vmq_mvp`)

> **Phiên bản hiện tại / Current version:** `v0.11.1` (Closed Alpha) · **Ngôn ngữ / Language:** [Tiếng Việt](#tiếng-việt) · [English](#english)

Ứng dụng web & thực thi portable viết bằng **Rust + Dioxus 0.7** giúp tạo trọn bộ đề thi Nghe (**IELTS Listening** 4 phần / 40 câu và **HSG Quốc gia** 4 phần / 25 câu): từ gợi ý chủ đề, viết kịch bản hội thoại/độc thoại có gắn nhãn giọng đọc & âm thanh bối cảnh, sinh câu hỏi kèm đáp án + trích dẫn bằng chứng (`evidence`) + giải thích, đến thu âm đa giọng nói và xuất gói ZIP gồm Markdown, Word (`.docx`) và tệp âm thanh.

A full-stack **Rust + Dioxus 0.7** web application and portable executable that generates complete listening exams (**IELTS Listening** 4 parts / 40 questions and **Vietnam HSG National** 4 parts / 25 questions): from topic prompts and multi-speaker tagged scripts to validated questions with verbatim evidence quotes, multi-voice recordings with cues/ambience, and ZIP downloads containing Markdown, Word (`.docx`), and audio tracks.

---

## Tiếng Việt

### Cốt lõi dự án

- **Hai định dạng đề chuẩn hóa:**
  - **IELTS Listening:** 4 Part (hội thoại 2 người, độc thoại hướng dẫn/tham quan, thảo luận học thuật, bài giảng đại học), 40 câu hỏi với 7 dạng câu hỏi IELTS chuẩn.
  - **HSG Quốc gia (HSG National):** 4 Part, 25 câu hỏi gồm Điền từ/Hoàn thành ghi chú, Trắc nghiệm, Đúng/Sai/Không có thông tin (TFNG) và Ai đã nhắc đến (WhoMentioned).
- **Quy trình 3 chặng có thể chỉnh sửa từng phần:** `Chủ đề & Kịch bản` → `Câu hỏi & Đáp án` → `Thu âm & Xuất đề`. Người dùng có thể sửa kịch bản hoặc câu hỏi, hệ thống tự tính trạng thái cũ (`stale`) dựa trên phần kịch bản đã thu âm của từng Part và chỉ thu lại khi cần.
- **Đa nhà cung cấp AI cho phần văn bản, Gemini cho giọng nói:**
  - Sinh văn bản (chủ đề, kịch bản, câu hỏi, tóm tắt tên file): hỗ trợ **Google Gemini** (Interactions API) hoặc **Anthropic Claude** (Messages API), chọn mặc định qua `TEXT_PROVIDER` hoặc chọn trực tiếp cho từng lần chạy trên giao diện.
  - Thu âm & thiết kế giọng nói: dùng **Google Gemini TTS / Voices API** với bộ giọng có sẵn cho từng vùng/vai (`tts/default_voices.json`) và tính năng thử giọng / thiết kế giọng tùy chỉnh (`Voices` page).
- **Quản lý chi phí & độ bền dữ liệu (Save Safety):**
  - Theo dõi chi phí thực tế từng bước và từng đề vào **SQLite** (`data/usage.db` / bảng giá `src/infrastructure/pricing.rs`), lưu nháp an toàn có kiểm tra xung đột phiên bản (`revision`), cache giọng nói theo từng đoạn (chunk) tránh trùng lặp yêu cầu đồng thời (`single-flight`), và dọn dẹp tài nguyên theo lịch.
- **Triển khai linh hoạt:** Chạy dưới dạng một file `.exe` portable trên Windows (không cần cài đặt, tự hỏi API key qua terminal có ẩn ký tự hoặc trên trình duyệt localhost), Docker, hoặc dịch vụ nền Windows kết hợp **Cloudflare Tunnel + Cloudflare Access**.

### Kiến trúc tổng quan

```mermaid
flowchart LR
    UI["Dioxus UI (WASM + SSR)"] -->|Server Functions| APP["Application Layer (#[server] + Ingress Gate)"]
    APP --> DOMAIN["Domain Layer (Exam, Format, Passage, Validation)"]
    APP --> JOBS["Background Jobs & Worker Queue"]
    JOBS --> TEXT["TextClient (Gemini / Claude)"]
    JOBS --> TTS["Gemini TTS + Chunk Cache + Mixer"]
    APP --> DB["SQLite (Usage Ledger & Saved Exams)"]
    APP --> EXPORT["Export Layer (Markdown, DOCX, ZIP)"]
```

| Tầng | Đường dẫn | Vai trò chính |
| :--- | :--- | :--- |
| **Domain** | `src/domain/` | Định nghĩa đề thi, định dạng IELTS/HSG, 9 loại task, parser kịch bản, bộ kiểm tra hợp lệ (`validation.rs`). Độc lập hoàn toàn với UI và server. |
| **Application** | `src/application/` | Các `#[server]` function, xác thực quyền truy cập qua `ingress::require_app_access()`, điều phối job và chẩn đoán phiên bản (`DebugInfoBox`). |
| **Infrastructure** | `src/infrastructure/` | Client Gemini (text, TTS, Voices API), Claude (text), cache speech (`IN_FLIGHT` lock), trộn audio + hiệu ứng nền, job worker, SQLite, cấu hình & bảo mật `.env`. |
| **Export** | `src/export/` | Xuất đề và đáp án ra Markdown, Microsoft Word (`.docx` qua `docx-rs`), đóng gói ZIP kèm audio. |
| **UI** | `src/ui/` | Giao diện tạo đề (`home`), soạn/chỉnh sửa đề (`exam`), quản lý giọng nói (`voices`), bảng theo dõi chi phí và thanh điều hướng (`navbar`). |

### Điểm mới trong `v0.11.1` (Chuẩn bị Closed Alpha)

Phiên bản `v0.11.1` tập trung khắc phục toàn bộ 6 nhóm lỗi trọng yếu được phát hiện trong đợt kiểm toán alpha ([báo cáo kiểm toán](docs/vi/mvp-audit-2026-10-20.md)):

1. **Tái sinh không phá dữ liệu cũ (Non-destructive regeneration):** Nếu sinh kịch bản, câu hỏi hoặc thu âm bị lỗi/hủy giữa chừng, nội dung đang có của Part hoặc đề vẫn được giữ nguyên; không tự lưu đè bản nháp rỗng.
2. **Phát hiện âm thanh lỗi thời theo kịch bản (`recorded_lines`):** Lưu lại các dòng thoại đã thu theo từng Part để tính chính xác trạng thái `stale` kể cả sau khi tải lại trang hoặc nâng cấp dữ liệu cũ.
3. **Kiểm tra đáp án theo ranh giới từ & tương đương số học:** Không nhận nhầm chuỗi con (`"art"` trong `"department"`, `"5"` trong `"15"`), kiểm tra từng biến thể đáp án trong `Answer::Text` và hỗ trợ quy đổi số đếm (`"100"` ↔ `"one hundred"`, `"2,500"` ↔ `"2500"`).
4. **Parser kịch bản chặt chẽ:** Từ chối nhãn người nói lạ hoặc dòng thiếu dấu `:` ngay tại dòng lỗi thay vì gộp nhầm vào lượt thoại trước; chuẩn hóa hoa/thường cho nhãn hợp lệ.
5. **Single-flight TTS Cache & ghi nhận chi phí đầy đủ:** Khóa theo từng tệp cache đang tổng hợp để tránh gọi API trùng lặp song song; ghi nhận nốt token/audio của chunk chạy dở khi job thất bại mà không đếm trùng.
6. **Chẩn đoán Alpha & CI tự động:** Hiển thị phiên bản trên thanh điều hướng (`v0.11.1`), hộp `DebugInfoBox` cho phép người thử nghiệm sao chép nhanh ngữ cảnh lỗi an toàn (không lộ API key), cùng GitHub Actions CI chạy miễn phí trên Ubuntu.

### Bắt đầu nhanh

#### Cách 1: Chạy file Portable trên Windows (Dễ nhất)

1. Tải `listening-exam-generator-0.11.1-windows-x64.exe` từ trang [Releases](https://github.com/qwerty78456/IELTSGENAI/releases).
2. Chạy file `.exe` bằng Command Prompt/PowerShell hoặc nhấp đúp:
   - Nếu chưa có `GEMINI_API_KEY`, ứng dụng sẽ hỏi trực tiếp trong terminal (ẩn ký tự, kiểm tra miễn phí với Google, tự lưu vào `.env` chỉ chủ sở hữu đọc được trên NTFS) hoặc mở trang nhập key tại `http://127.0.0.1:8080`.
   - Muốn dùng thêm **Claude** để viết văn bản, đặt `TEXT_PROVIDER=anthropic` và nhập `ANTHROPIC_API_KEY`.
3. Tham số dòng lệnh portable:
   - `--takeover` / `--no-takeover`: thay thế tiến trình cũ đang giữ cổng.
   - `--non-interactive`: không hỏi nhập key ở console (dùng cho service/script tự động).
   - `--service NAME`: gắn tên dịch vụ Windows khi chạy nền.

#### Cách 2: Chạy từ mã nguồn

Yêu cầu **Rust 1.92.0+**, target `wasm32-unknown-unknown` và **Dioxus CLI (`dx` 0.7.x)**:

```powershell
# Cài target WebAssembly và Dioxus CLI (nếu chưa có)
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.9

# Tạo file cấu hình
copy .env.example .env
# Điền GEMINI_API_KEY=... (và tùy chọn ANTHROPIC_API_KEY=...)

# Chạy môi trường phát triển (mặc định http://localhost:8080)
dx serve
```

Kiểm tra build và chạy bộ unit test miễn phí (không gọi API trả phí):

```powershell
cargo fmt --check
cargo check --locked
cargo check --features server --no-default-features --locked
cargo check --target wasm32-unknown-unknown --locked
cargo test --locked
cargo test --features server --no-default-features --locked
```

> [!WARNING]
> Các test đánh dấu `#[ignore]` (`live_probe`, `voice_live_probe`, `claude_paid_probe`, `text_provider_compare_probe`) và `tools/voice_lab.py` (ngoại trừ `catalog` và `report` không kèm `--ear`) sẽ gọi API trả phí thật. Chỉ chạy khi bạn chủ động muốn kiểm thử với API thật.

#### Cách 3: Chạy bằng Docker

```bash
cp .env.example .env
# Điền GEMINI_API_KEY trong .env
docker compose up -d --build
```

Dữ liệu (`.db`, âm thanh, cache) được lưu trong `./data`.

#### Cách 4: Chạy dịch vụ Windows + Cloudflare Tunnel (Closed Alpha)

Xem chi tiết kiến trúc triển khai và danh sách cổng kiểm tra tại [Lộ trình triển khai](docs/vi/roadmap.md) và hướng dẫn [Cấu hình & An toàn truy cập](#cấu-hình--bảo-mật-truy-cập).

### Cấu hình & Bảo mật truy cập

#### Các biến môi trường chính

| Biến | Mặc định | Ý nghĩa |
| :--- | :--- | :--- |
| `GEMINI_API_KEY` | *(bắt buộc để tạo đề/thu âm)* | Khóa API Google Gemini. |
| `ANTHROPIC_API_KEY` | *(tùy chọn)* | Khóa API Anthropic Claude (chỉ dùng viết văn bản). |
| `TEXT_PROVIDER` | `gemini` | Nhà cung cấp văn bản mặc định (`gemini` hoặc `anthropic`). |
| `IP` / `PORT` | `127.0.0.1` / `8080` | Địa chỉ và cổng chính của server. |
| `PUBLIC_PORT` | *(trống)* | Cổng nội bộ riêng cho Cloudflare Tunnel / reverse proxy công khai. |
| `PUBLIC_HOST` | *(trống)* | Danh sách tên miền hợp lệ (cách nhau bằng dấu phẩy) khi bật `PUBLIC_PORT`. |
| `AUDIO_RETENTION_HOURS` | `72` | Số giờ giữ bản thu âm không còn được đề nào tham chiếu (`0` = tắt xóa bản thu, tác vụ nền vẫn dọn cache/sample). |
| `SPEECH_CACHE_HOURS` | `168` | Thời gian lưu cache từng đoạn TTS. |

#### Ma trận phân loại truy cập (`ingress.rs`)

Mọi `#[server]` function đều kiểm tra nguồn request qua `ingress::require_app_access()` và chặn mọi request cross-site (`Sec-Fetch-Site: cross-site` hoặc `same-site`):

| Nguồn (`OriginClass`) | Điều kiện nhận diện | Quyền hạn |
| :--- | :--- | :--- |
| **Local** | Bind loopback, cổng chính, không header proxy, `Host`/`Origin` là máy cục bộ | Toàn quyền: tạo/thu âm, thiết kế/xóa giọng tùy chỉnh, nhập API key qua trình duyệt, `GET /instance`, `POST /instance/stop`. |
| **Published** | Tới qua `PUBLIC_PORT` và khớp `PUBLIC_HOST` | Tạo đề, thu âm, tải xuống, thiết kế giọng nói; **không** được xóa giọng, nhập API key hoặc dừng instance. |
| **Remote** | Bind mạng (`0.0.0.0`) không đi qua cổng công khai | Tạo đề, thu âm, tải xuống; cần tự đặt lớp xác thực phía trước (như Cloudflare Access). Nếu server bind loopback (`127.0.0.1`), mọi request Remote bị từ chối hoàn toàn để chống DNS rebinding. |

### Chi phí tham khảo & Giới hạn Alpha hiện tại

- **Chi phí ước tính:** Sinh văn bản bằng Gemini Flash / Pro hoặc Claude Sonnet tốn khoảng vài cent cho một Part và thường từ vài cent đến khoảng `$0.15–$0.40` cho cả đề 4 Part tùy model text và độ dài hội thoại thu âm TTS; mọi lần gọi đều được ghi cụ thể vào sổ chi phí SQLite (`Usage Ledger`).
- **Giới hạn đã biết ở giai đoạn Closed Alpha:**
  - Bộ kiểm tra (`validation.rs`) xác minh chặt cấu trúc đề, ranh giới từ đáp án điền từ và sự tồn tại nguyên văn của câu `evidence` trong kịch bản, nhưng **chưa** kiểm chứng ngữ nghĩa suy luận cho các câu hỏi MCQ / TFNG / Matching / WhoMentioned (nội dung vẫn phụ thuộc chất lượng LLM và cần người ra đề rà lại).
  - Tùy biến định dạng đề (`ExamFormat`) hiện gắn với hai preset dựng sẵn (`IeltsListening`, `HsgNational`) khi gọi pipeline sinh nội dung.
  - Ứng dụng chưa có hệ thống đăng nhập người dùng tích hợp sẵn; triển khai công khai cần đặt phía sau Cloudflare Access hoặc reverse proxy xác thực.

### Danh mục tài liệu dự án

Mỗi tài liệu sống đều có hai bản đầy đủ **Tiếng Việt** (`docs/vi/`) và **English** (`docs/en/`):

| Tài liệu | Tiếng Việt | English |
| :--- | :--- | :--- |
| Kiến trúc hệ thống | [docs/vi/architecture.md](docs/vi/architecture.md) | [docs/en/architecture.md](docs/en/architecture.md) |
| Mô hình miền nghiệp vụ (Domain Model) | [docs/vi/domain_model.md](docs/vi/domain_model.md) | [docs/en/domain_model.md](docs/en/domain_model.md) |
| Từ điển thuật ngữ (Ubiquitous Language) | [docs/vi/ubiquitous_language.md](docs/vi/ubiquitous_language.md) | [docs/en/ubiquitous_language.md](docs/en/ubiquitous_language.md) |
| Phạm vi dự án (Project Scope) | [docs/vi/project_scope.md](docs/vi/project_scope.md) | [docs/en/project_scope.md](docs/en/project_scope.md) |
| Hướng dẫn đóng gói & chạy Portable | [docs/vi/portable.md](docs/vi/portable.md) | [docs/en/portable.md](docs/en/portable.md) |
| Cơ chế an toàn lưu dữ liệu (Save Safety) | [docs/vi/save-safety.md](docs/vi/save-safety.md) | [docs/en/save-safety.md](docs/en/save-safety.md) |
| Nghiên cứu giọng đọc & Voice Lab | [docs/vi/voices.md](docs/vi/voices.md) | [docs/en/voices.md](docs/en/voices.md) |
| Báo cáo kiểm toán Alpha (20/10/2026) | [docs/vi/mvp-audit-2026-10-20.md](docs/vi/mvp-audit-2026-10-20.md) | [docs/en/mvp-audit-2026-10-20.md](docs/en/mvp-audit-2026-10-20.md) |
| Lộ trình triển khai Alpha & Vận hành | [docs/vi/roadmap.md](docs/vi/roadmap.md) | [docs/en/roadmap.md](docs/en/roadmap.md) |
| Lịch sử phiên bản (Changelog) | [CHANGELOG.md](CHANGELOG.md) | [CHANGELOG.md](CHANGELOG.md) |
| Biên bản kiểm tra Portable `v0.11.1` | [docs/portable-verification-v0.11.1.md](docs/portable-verification-v0.11.1.md) | [docs/portable-verification-v0.11.1.md](docs/portable-verification-v0.11.1.md) |

---

## English

### Project Core

- **Two standardized exam formats:**
  - **IELTS Listening:** 4 parts (two-speaker everyday conversation, guided monologue, academic discussion, university lecture), 40 questions across 7 standard IELTS task kinds.
  - **HSG National:** 4 parts, 25 questions spanning Note/Gap Completion, Multiple Choice, True/False/Not Given (TFNG), and Who Mentioned.
- **Editable three-stage workflow:** `Topics & Script` → `Questions & Answers` → `Audio & Export`. Users can edit scripts or questions directly; the app computes per-part recording staleness (`recorded_lines`) from the script actually synthesized and only re-records what changed.
- **Flexible AI providers:**
  - **Text generation** (topic ideas, tagged scripts, questions/answers/evidence/rationales, download-name summaries): **Google Gemini** (Interactions API) or **Anthropic Claude** (Messages API), selectable server-wide via `TEXT_PROVIDER` or per run in the UI.
  - **Audio synthesis & voice design:** **Google Gemini TTS / Voices API** using curated regional/role pools (`tts/default_voices.json`) plus interactive auditioning and custom voice design on the `Voices` page.
- **Cost visibility & save safety:**
  - Real-time usage and pricing ledger backed by **SQLite** (`src/infrastructure/pricing.rs`), revision-checked draft saves (`SaveRequest` + tombstones), single-flight per-chunk TTS caching, and scheduled cache/recording cleanup.
- **Deployment flexibility:** Run as a zero-install portable Windows `.exe` (with masked interactive key onboarding and loopback browser fallback), via Docker Compose, or as a Windows service behind **Cloudflare Tunnel + Cloudflare Access**.

### Architecture Overview

```mermaid
flowchart LR
    UI["Dioxus UI (WASM + SSR)"] -->|Server Functions| APP["Application Layer (#[server] + Ingress Gate)"]
    APP --> DOMAIN["Domain Layer (Exam, Format, Passage, Validation)"]
    APP --> JOBS["Background Jobs & Worker Queue"]
    JOBS --> TEXT["TextClient (Gemini / Claude)"]
    JOBS --> TTS["Gemini TTS + Chunk Cache + Mixer"]
    APP --> DB["SQLite (Usage Ledger & Saved Exams)"]
    APP --> EXPORT["Export Layer (Markdown, DOCX, ZIP)"]
```

| Layer | Path | Responsibility |
| :--- | :--- | :--- |
| **Domain** | `src/domain/` | Exam formats, 9 task kinds, strict script parser, structural/grounding validator (`validation.rs`). Pure Rust, zero UI/server dependencies. |
| **Application** | `src/application/` | `#[server]` entry points, request-origin enforcement (`ingress::require_app_access()`), job orchestration, and safe `DebugInfoBox` diagnostics. |
| **Infrastructure** | `src/infrastructure/` | Gemini & Claude clients, single-flight speech cache (`IN_FLIGHT` mutexes), audio mixing/cues, background worker, SQLite persistence, env/key management. |
| **Export** | `src/export/` | Markdown and Word (`.docx` via `docx-rs`) generators plus combined ZIP export with audio assets. |
| **UI** | `src/ui/` | Generator (`home`), exam editor/player (`exam`), voice workshop (`voices`), cost/usage panels, and navigation (`navbar`). |

### What's New in `v0.11.1` (Closed-Alpha Hardening)

Release `v0.11.1` resolves all six critical findings from the alpha readiness audit ([audit report](docs/en/mvp-audit-2026-10-20.md)):

1. **Non-destructive regeneration:** Failed or cancelled script, question, or audio runs keep the existing part/exam state intact and avoid auto-saving empty drafts or triggering download-name prefetch.
2. **Script-derived recording staleness (`recorded_lines`):** Each recorded part retains the spoken lines synthesized into its track so `stale` status stays accurate across reloads and exports (falling back to the legacy boolean for older saved exams).
3. **Token-boundary & numeric-equivalence answer validation:** Rejects substring false positives (`"art"` inside `"department"`, `"5"` inside `"15"`), validates every variant in `Answer::Text` (error on primary key, warning on alternates), and accepts cardinal/comma equivalents (`"100"` ↔ `"one hundred"`, `"2,500"` ↔ `"2500"`).
4. **Strict script speaker parsing:** Unknown speaker labels and lines missing `:` fail loudly with line numbers rather than merging into the previous turn; ASCII case is normalized for declared speakers.
5. **Single-flight TTS cache & late-chunk accounting:** Per-path `IN_FLIGHT` locks deduplicate concurrent `Reuse::Allow` cache misses, while `flush_late_usage` ensures detached TTS chunks finishing after a job failure still record spend once without double-counting.
6. **Alpha diagnostics & CI:** Navbar shows `v0.11.1`, both pages include a collapsible non-secret `DebugInfoBox` with one-click copy, and `.github/workflows/ci.yml` runs formatting, three target `cargo check` passes, and free unit tests on every push/PR.

### Quick Start

#### Option 1: Windows Portable Executable (Fastest)

1. Download `listening-exam-generator-0.11.1-windows-x64.exe` from [GitHub Releases](https://github.com/qwerty78456/IELTSGENAI/releases).
2. Double-click or launch from a terminal:
   - Without `GEMINI_API_KEY`, an interactive terminal prompts for it masked, validates it for free with Google, and saves it to `.env` (owner-only ACL on NTFS); otherwise the app asks for it on `http://127.0.0.1:8080`.
   - To enable **Claude** for text generation, set `TEXT_PROVIDER=anthropic` and configure `ANTHROPIC_API_KEY`.
3. Useful flags: `--takeover` / `--no-takeover`, `--non-interactive`, `--service NAME`.

#### Option 2: Run from Source

Requires **Rust 1.92.0+**, `wasm32-unknown-unknown`, and **Dioxus CLI (`dx` 0.7.x)**:

```powershell
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.9

copy .env.example .env
# Add GEMINI_API_KEY=... (and optionally ANTHROPIC_API_KEY=...)

dx serve
```

Verification commands (zero paid API calls):

```powershell
cargo fmt --check
cargo check --locked
cargo check --features server --no-default-features --locked
cargo check --target wasm32-unknown-unknown --locked
cargo test --locked
cargo test --features server --no-default-features --locked
```

> [!WARNING]
> Tests marked `#[ignore]` (`live_probe`, `voice_live_probe`, `claude_paid_probe`, `text_provider_compare_probe`) and `tools/voice_lab.py` (except `catalog` and `report` without `--ear`) hit paid APIs and spend real money.

#### Option 3: Docker

```bash
cp .env.example .env
# Set GEMINI_API_KEY in .env
docker compose up -d --build
```

Persistent database, cache, and audio live under `./data`.

#### Option 4: Windows Service + Cloudflare Tunnel (Closed Alpha)

See [docs/en/roadmap.md](docs/en/roadmap.md) for the NSSM service + Cloudflare Tunnel (`PUBLIC_PORT` / `PUBLIC_HOST`) + Cloudflare Access setup.

### Configuration & Access Control

#### Core Environment Variables

| Variable | Default | Purpose |
| :--- | :--- | :--- |
| `GEMINI_API_KEY` | *(required for generation & audio)* | Google Gemini API key. |
| `ANTHROPIC_API_KEY` | *(optional)* | Anthropic Claude API key (text generation only). |
| `TEXT_PROVIDER` | `gemini` | Default text provider (`gemini` or `anthropic`). |
| `IP` / `PORT` | `127.0.0.1` / `8080` | Bind host and primary port. |
| `PUBLIC_PORT` | *(unset)* | Dedicated internal listener port for Cloudflare Tunnel / public reverse proxy. |
| `PUBLIC_HOST` | *(unset)* | Comma-separated allowed `Host` / `Origin` hostnames when `PUBLIC_PORT` is set. |
| `AUDIO_RETENTION_HOURS` | `72` | Hours before pruning unreferenced recordings (`0` disables recording deletion; background cleanup still runs for speech cache and voice samples). |
| `SPEECH_CACHE_HOURS` | `168` | TTL for cached TTS chunk audio. |

#### Request Origin Matrix (`ingress.rs`)

Every `#[server]` call runs `ingress::require_app_access()` and rejects cross-site browser requests (`Sec-Fetch-Site: cross-site` or `same-site`):

| Class | Matching Rule | Capabilities |
| :--- | :--- | :--- |
| **Local** | Loopback bind, main port, no proxy headers, local `Host`/`Origin` | Full access: generate/record, design & delete voices, save API keys in browser, `GET /instance`, `POST /instance/stop`. |
| **Published** | Arrives on `PUBLIC_PORT` with matching `PUBLIC_HOST` | Generate, record, export, and design custom voices; blocked from deleting voices, editing keys, or stopping the instance. |
| **Remote** | Non-loopback bind outside `PUBLIC_PORT` | Generate, record, export; must sit behind external auth (e.g., Cloudflare Access). On a loopback bind, Remote requests are denied outright to prevent DNS rebinding. |

### Costs & Known Alpha Limitations

- **Costs:** Text generation costs a few cents per part; full 4-part exam generation plus multi-voice TTS synthesis typically falls around `$0.15–$0.40` depending on selected models and script length. All token/character spend is logged to SQLite.
- **Known limits in Closed Alpha:**
  - `validation.rs` enforces structural integrity, token-bounded text keys, and verbatim `evidence` quote presence, but does **not** perform semantic entailment checking for MCQ / TFNG / Matching / WhoMentioned items — human review remains important.
  - Generation pipelines currently resolve `FormatId` (`IeltsListening` / `HsgNational`) to built-in presets rather than arbitrary user-defined part schemas.
  - No built-in multi-user authentication; public deployments must rely on an upstream auth gate such as Cloudflare Access.

### Documentation Index

Every living document is maintained in parallel in **Tiếng Việt** (`docs/vi/`) and **English** (`docs/en/`):

| Document | Tiếng Việt | English |
| :--- | :--- | :--- |
| System Architecture | [docs/vi/architecture.md](docs/vi/architecture.md) | [docs/en/architecture.md](docs/en/architecture.md) |
| Domain Model | [docs/vi/domain_model.md](docs/vi/domain_model.md) | [docs/en/domain_model.md](docs/en/domain_model.md) |
| Ubiquitous Language | [docs/vi/ubiquitous_language.md](docs/vi/ubiquitous_language.md) | [docs/en/ubiquitous_language.md](docs/en/ubiquitous_language.md) |
| Project Scope | [docs/vi/project_scope.md](docs/vi/project_scope.md) | [docs/en/project_scope.md](docs/en/project_scope.md) |
| Portable Packaging & Operations | [docs/vi/portable.md](docs/vi/portable.md) | [docs/en/portable.md](docs/en/portable.md) |
| Save Safety & Lifecycle | [docs/vi/save-safety.md](docs/vi/save-safety.md) | [docs/en/save-safety.md](docs/en/save-safety.md) |
| Voices Investigation & Voice Lab | [docs/vi/voices.md](docs/vi/voices.md) | [docs/en/voices.md](docs/en/voices.md) |
| Closed-Alpha Audit Report (2026-10-20) | [docs/vi/mvp-audit-2026-10-20.md](docs/vi/mvp-audit-2026-10-20.md) | [docs/en/mvp-audit-2026-10-20.md](docs/en/mvp-audit-2026-10-20.md) |
| Closed-Alpha Roadmap & Operations | [docs/vi/roadmap.md](docs/vi/roadmap.md) | [docs/en/roadmap.md](docs/en/roadmap.md) |
| Release Changelog | [CHANGELOG.md](CHANGELOG.md) | [CHANGELOG.md](CHANGELOG.md) |
| Portable Verification Record (`v0.11.1`) | [docs/portable-verification-v0.11.1.md](docs/portable-verification-v0.11.1.md) | [docs/portable-verification-v0.11.1.md](docs/portable-verification-v0.11.1.md) |
