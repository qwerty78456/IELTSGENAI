# Changelog

Mọi thay đổi đáng kể của dự án được ghi ở đây. Định dạng theo tinh thần
[Keep a Changelog](https://keepachangelog.com/vi/1.1.0/), phiên bản theo SemVer.

## [Unreleased]

### English

#### Changed

- **Bilingual documentation overhaul & GitHub README.** Reorganized all nine living documentation files into parallel Vietnamese (`docs/vi/`) and English (`docs/en/`) directories (`architecture.md`, `domain_model.md`, `ubiquitous_language.md`, `project_scope.md`, `portable.md`, `save-safety.md`, `voices.md`, `roadmap.md`, `mvp-audit-2026-10-20.md`) with 1-to-1 parity and language switchers, while keeping historical `docs/portable-verification-v*.md` records under `docs/`.
- **Unified `README.md`.** Rewrote `README.md` with Vietnamese first and English second, featuring a Mermaid architecture diagram, `v0.11.1` Closed-Alpha highlights, Quick Start guides, environment & `ingress` access matrix, cost estimates, known limitations, and complete doc index.
- **Accuracy & reference sync (`v0.11.1`).** Aligned docs with `v0.11.1` behavior (`F1`–`F6` fixes, `ExamPart::recorded_lines`, token-boundary & numeric-equivalence grounding, strict `Passage::parse`, single-flight TTS cache + late-chunk usage flush, `AUDIO_RETENTION_HOURS=0` cleanup loop behavior, `DebugInfoBox` + navbar version badge, and `.github/workflows/ci.yml`), and updated doc path links in `AGENTS.md`, `CLAUDE.md`, `src/main.rs`, `src/domain/mod.rs`, `src/domain/speech.rs`, `src/infrastructure/prompts/passage.rs`, and `src/infrastructure/tts/synthesize.rs`.

### Tiếng Việt

#### Thay đổi

- **Tái cấu trúc bộ tài liệu song ngữ & `README.md` cho GitHub.** Tổ chức lại toàn bộ 9 tài liệu sống thành hai thư mục song song `docs/vi/` (Tiếng Việt) và `docs/en/` (English) với đầy đủ đối xứng 1-1 và thanh chuyển ngôn ngữ (`architecture.md`, `domain_model.md`, `ubiquitous_language.md`, `project_scope.md`, `portable.md`, `save-safety.md`, `voices.md`, `roadmap.md`, `mvp-audit-2026-10-20.md`), đồng thời giữ các biên bản lịch sử `docs/portable-verification-v*.md` tại `docs/`.
- **Gộp nhất `README.md` (Tiếng Việt trước, English sau).** Viết lại `README.md` cho người đọc trên GitHub nắm trọn cốt lõi dự án: sơ đồ kiến trúc Mermaid, điểm mới `v0.11.1` (Closed Alpha), hướng dẫn Bắt đầu nhanh, bảng biến môi trường & phân quyền `ingress`, chi phí tham khảo, giới hạn Alpha đã biết và mục lục tài liệu đầy đủ.
- **Đồng bộ mô tả kỹ thuật theo thực trạng `v0.11.1`.** Cập nhật chính xác hành vi sau các bản vá `F1`–`F6` (`ExamPart::recorded_lines`, grounding theo ranh giới token & số học, `Passage::parse` chặt chẽ, cache TTS single-flight + `flush_late_usage`, hành vi dọn nền khi `AUDIO_RETENTION_HOURS=0`, hộp `DebugInfoBox` + nhãn phiên bản và GitHub Actions CI), cùng các đường dẫn tham chiếu trong `AGENTS.md`, `CLAUDE.md`, `src/main.rs`, `src/domain/mod.rs`, `src/domain/speech.rs`, `src/infrastructure/prompts/passage.rs` và `src/infrastructure/tts/synthesize.rs`.

## [0.11.1] – 2026-12-07 — 🛡️ "Không mất đề khi tạo lại lỗi, kiểm đáp án chặt hơn." · "Failed retries keep your draft, stricter answer checks."

Bản vá ổn định chuẩn bị cho **closed alpha**: sửa toàn bộ 3 lỗi P1 và 3 lỗi P2 từ đợt kiểm định `0.11.0`. **Tạo lại kịch bản, câu hỏi hay bản thu bị lỗi hoặc hủy không còn xóa mất bài đã lưu; cảnh báo bản thu cũ theo sát đúng nội dung kịch bản đã thu; bộ kiểm định đáp án văn bản khớp theo ranh giới từ/số và kiểm từng biến thể; parser kịch bản chặn nhãn người nói lạ; và bộ nhớ đệm giọng nói gộp request trùng kèm ghi sổ đầy đủ chi phí các chunk hoàn tất muộn.** Bản này cũng thêm nhãn phiên bản + hộp `Debug info` sao chép nhanh trên giao diện và CI miễn phí trên GitHub Actions.
*Stability patch preparing for **closed alpha**, resolving all 3 P1 and 3 P2 defects from the `0.11.0` readiness audit. **Failed or cancelled script, question, or audio regenerations no longer overwrite saved drafts; stale-recording warnings follow the recorded script lines instead of being cleared on job completion; text-answer grounding enforces word/number boundaries and checks every variant; `Passage::parse` rejects unknown speaker labels; and the speech cache coalesces concurrent misses while flushing late chunk spend to SQLite.** Also adds a navbar version badge, a copyable `Debug info` box, and a free GitHub Actions CI workflow.*

### English

#### Fixed

- **Non-destructive regeneration (`F1`).** `run_part_script`, `run_part_tasks`, and `run_exam_audio` (and the matching flows on the One part page) keep the existing passage, questions, and recording until replacement data succeeds, instead of wiping them and auto-saving an empty draft on failure; failed script runs also skip the download-name `prefetch`.
- **Stale recording tracking (`F2`).** `ExamPart` now stores `recorded_lines` (backwards-compatible with older saved exams), `ExamState::audio_script_stale()` derives staleness from the script turns, and `fetch_exam_audio` no longer clears `audio.stale` unconditionally when an earlier job finishes after a script edit.
- **Token-boundary text grounding (`F3`).** Text answers and verbatim `evidence` quotes require complete token boundaries (`occurs_in_normalized`), preventing substring false positives such as `"art"` in `"department"` or `"5"` in `"15"`. Every variant in `Answer::Text` is checked: an ungrounded primary key is an Error and an ungrounded alternative is a Warning, while equivalent integer forms (`"100"` ↔ `"one hundred"`, `"2,500"` ↔ `"2500"`) remain accepted.
- **Strict speaker labels in `Passage::parse` (`F4`).** Unknown speaker labels (e.g. `Speaker C:` in a two-speaker part) or labels missing a colon are refused with their line number instead of being merged into the previous turn and read aloud; known labels tolerate case differences, and valid continuation lines (`Time: ten sharp.`) stay intact.
- **Single-flight TTS cache (`F6`) & late-chunk ledger flush (`F5`).** Concurrent `Reuse::Allow` cache misses for the same key share one synthesis call (`IN_FLIGHT` per cache file path); `GeminiClient::take_usage_and_seal` / `flush_late_usage` ensures chunks finishing after a failed job still reach the SQLite `usage` ledger without double-counting.

#### Added

- **Alpha diagnostics & CI.** Added `v0.11.1` version badge to `#navbar`, a collapsible `Debug info` panel with one-click clipboard copy (`DebugInfoBox`, never exposing API keys) on both pages, and `.github/workflows/ci.yml` running format, check, and free unit test suites.
- **E2E regressions.** Extended `packaging/save-safety.cjs` with Group 11 (F1 failed regeneration preservation) and Group 12 (F2 stale recording warning across cancel, edit, and Check again).

### Tiếng Việt

#### Sửa lỗi

- **Không mất đề khi tạo lại lỗi (`F1`).** Các luồng tạo lại kịch bản, câu hỏi và ghi âm trên cả hai trang giữ nguyên nội dung cũ cho đến khi kết quả mới thành công, không gọi `auto_save` đè trạng thái rỗng khi lỗi mạng/503 hoặc bấm Cancel; khi sinh kịch bản thất bại cũng không gọi AI đặt tên file (`prefetch`).
- **Giữ đúng cảnh báo bản thu cũ (`F2`).** `ExamPart` lưu `recorded_lines` (tương thích ngược với đề cũ), `ExamState::audio_script_stale()` đối chiếu trực tiếp với kịch bản hiện tại, và `fetch_exam_audio` không còn xóa cứng cờ `stale` khi job cũ hoàn tất sau khi đã sửa kịch bản.
- **Kiểm định đáp án chặt hơn (`F3`).** Kiểm tra đáp án văn bản và `evidence` theo ranh giới từ/số (`occurs_in_normalized`), loại bỏ khớp chuỗi con sai (`"art"` trong `"department"`, `"5"` trong `"15"`). Kiểm tra từng biến thể: đáp án chính không xuất hiện báo Error, biến thể phụ không xuất hiện báo Warning, vẫn hỗ trợ quy đổi số nguyên tương đương (`"100"` ↔ `"one hundred"`, `"2,500"` ↔ `"2500"`).
- **Chặn nhãn người nói lạ (`F4`).** `Passage::parse` từ chối nhãn lạ (`Speaker C:` trong hội thoại 2 người) hoặc nhãn thiếu dấu hai chấm kèm số dòng thay vì gộp vào lượt nói trước; vẫn chuẩn hóa hoa/thường cho nhãn hợp lệ và giữ dòng tiếp nối hợp lệ (`Time: ten sharp.`).
- **Gộp cache trùng (`F6`) & chống rơi chi phí (`F5`).** Các yêu cầu `Reuse::Allow` đồng thời bị cache miss cùng khóa chỉ gọi tổng hợp TTS 1 lần; `take_usage_and_seal` / `flush_late_usage` ghi nhận đầy đủ chi phí của các chunk hoàn tất sau khi job lỗi vào bảng `usage`.

#### Bổ sung

- **Hỗ trợ báo lỗi Closed Alpha & CI.** Hiển thị phiên bản trên thanh điều hướng, hộp `Debug info` sao chép nhanh thông tin phiên bản/ID/lỗi (không chứa API key) trên cả hai trang và `.github/workflows/ci.yml` chạy bộ kiểm tra miễn phí.
- **Kiểm thử trình duyệt.** Thêm Nhóm 11 (F1) và Nhóm 12 (F2) vào `packaging/save-safety.cjs`.

### 📊 Con số biết nói · Numbers

| Kiểm tra · Check | Kết quả · Result |
|---|---|
| `cargo fmt --check` | sạch · clean |
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba · clean, **0 warnings** on all three |
| `cargo test --features server --no-default-features` | **375/375**, 7 test chạy tay · 7 manual (0.11.0: 367) |
| `cargo test` (mặc định · default feature) | **152/152**, 1 test chạy tay · 1 manual (0.11.0: 146) |
| `save-safety.cjs` (bản release, Brave headless · release bundle, headless Brave) | ✅ **12/12** nhóm (gồm Nhóm 11 F1 & Nhóm 12 F2), 0 lỗi runtime · groups, 0 runtime errors |
| Bản Windows 0.11.1 · Windows build | `.exe` **10,0 MB** (10.046.464 byte, SHA-256 `ddd9b6655a4422d43a501b4af5f7b9b6ed70ddb6ea69a59fb2f5788af7a0cf2e`) |
| `smoke.py` trên chính file `.exe` phát hành · on the release EXE | ✅ đạt, kể cả cài đặt `TEXT_PROVIDER`, các dòng key khi khởi động và đóng cửa sổ console · passed, including the text-provider setting, startup key lines and closing the console window; "không có key" không chạy được trên máy build · "no key" skipped on the build host |
| Bản Linux 0.11.1 · Linux build | `.AppImage` **13,8 MB** (13.814.264 byte, SHA-256 `008add510a28b183addb25dd9611981e45746a9fd89f735262012f098165b395`; **368/368** test chạy lại trong container Ubuntu 22.04, 7 test chạy tay · re-run inside the Ubuntu 22.04 container, 7 manual; build offline sau `cargo fetch` · built offline after `cargo fetch`) |
| `test-linux.ps1` (`Ubuntu 22.04` & `24.04`) | ✅ đạt `check-clean.sh` và `smoke.py` trên cả hai (chưa thử FUSE gốc trong container · native FUSE not tested in container) |
| Tiền tốn cho 0.11.1 · Spend for 0.11.1 | **$0** (toàn bộ kiểm thử chạy cục bộ / giả lập · all checks offline / mocked) |

## [0.11.0] – 2026-10-20 — ✏️ "Giáo viên sửa được kịch bản và câu hỏi." · "Teachers can edit scripts and questions."

Đến 0.10.0, kịch bản, câu hỏi và đáp án chỉ xem được; muốn sửa một chữ phải sinh
lại (tốn tiền) hoặc sửa trong file Word, khi đó bản thu và đề đã lưu không còn
khớp. **Từ 0.11.0, cả hai trang có "Edit script" và "Edit Q.." để sửa kịch bản
và từng khối câu hỏi kèm đáp án ngay trong app; sửa xong, lỗi được kiểm lại và
đề tự lưu.** Bản này cũng sửa cách đếm "AND/OR A NUMBER", kiểm tra cho Note
completion, vài lỗi in trên đề (rubric "A, B, C or C", khung Số phách trên đề
IELTS), và khóa chặt quyền truy cập: mọi server function đều kiểm, trang của
website khác bị từ chối, và trên bind loopback chỉ request từ chính máy này
hoặc qua tunnel mới được trả lời.
*Up to 0.10.0 scripts, questions and keys could only be read; changing one word
meant a paid regeneration or an edit in the Word file, after which the recording
and the saved exam no longer matched. **From 0.11.0 both pages have "Edit script"
and "Edit Q.." to edit a part's script and each question block with its key in
the app; an edit is checked again and the exam saves itself.** This release
also fixes how "AND/OR A NUMBER" is counted, checks note completion, fixes a few
printed-paper mistakes (the "A, B, C or C" rubric, the Vietnamese candidate
block on IELTS papers) and tightens access: every server function checks it,
pages of other sites are refused, and on a loopback bind only requests from
this computer or through the tunnel are answered.*

### English

#### What's new

- **Edit a part's script** ("Edit script") on both pages, one "Speaker A: ..."
  turn per line. The typed text is kept when you visit the other page. A
  speaker label the part does not have ("speaker b:", "Speaker C:" in a
  dialogue of two) or a label without its colon is refused with its line
  number, instead of being joined to the previous turn and read aloud. The
  edit applies only to the script it started from, and nothing that reads the
  script (questions, recording, regeneration) starts while the editor is open.
  An applied edit re-checks the script and the questions, gives the downloads
  a new name and, on the exam page, saves the exam; a recording of the old
  script is shown as out of date.
- **Edit a question block** ("Edit Q..") with the fields its question type
  prints: the notes or summary text with its gaps (even when the model sent
  none), shared options and multiple-choice options to add or remove, a letter
  or T/F/NG choice for the key, and accepted text answers one per line, kept as
  typed ("2,500", "24/7", spaces). Stray summaries or options can be removed.
  The editor never refuses to save; the validator shows what is wrong. Escape
  closes it.
- **"Discard draft"** in the session panel, after a confirmation, for a draft
  of an exam that is not open (never while it is being saved or deleted).

#### Fixed

- **Word limits.** With "AND/OR A NUMBER" one number is free beside the words:
  "15 May", "25 dollars", "3.5 million", "one hundred and twenty" pass ONE WORD
  AND/OR A NUMBER, while "first aid", "half price" or "salt and pepper" still
  count every word and "15 May 2026" has two numbers. Without it, a token in
  digits ("25 cats") is refused, but words like "A4" or "COVID-19" are words.
- **Note completion** (IELTS Parts 1 and 4) now needs its text with every gap
  (n)______, like summary completion: a missing or repeated gap is an error, a
  gap without its blank line a warning. Shared options, summary text or stems
  the paper does not print get warnings that say so. A sentence-completion stem
  needs its blank.
- **Printed papers:** the multiple-choice rubric names each letter once ("A, B
  or C"); the Họ và tên / Số báo danh / Số phách block is printed for HSG only;
  "Your answers" heads answer boxes only; the paper and the announcer say
  "Listen to an interview once", not the app's labels such as "interview (host
  + 2 guests)".
- **Access.** Every server function checks access first. A page of another
  website (`Sec-Fetch-Site: cross-site` or `same-site`) is refused on every
  bind. On a loopback bind a Remote request (a DNS-rebound page, a proxy on the
  main port, `PUBLIC_PORT` opened directly) is refused with the address to
  open. `/audio` and `/voice-sample` check only the address, so a recording
  linked from an e-mail still plays.
- The One part page keeps its results and running steps when you visit Whole
  exam. The session panel no longer pops up while you type in the open exam.
- A refused request (a theme too long, no topic to sum up, too many recordings
  running) no longer uses up its rate limit.
- Scripts above 200 turns, 3,000 words or 30,000 characters are an error on the
  page and are refused by question and recording requests; question requests
  check their speakers.
- The navbar is readable and marks the page shown; disabled buttons look
  disabled.

#### Inside

- `ingress::require_app_access` first in every server function, with a test
  that scans `src/application`; a pure core (`classify`, `app_access`,
  `stream_access`, `refusal_message`) behind thin wrappers. Names under
  `.localhost` stay this computer.
- `Passage::parse_edited`, `Passage::size_problem`; `Task::printed_summary`,
  `prints_stems` and `printed_shared_options` shared by Markdown and DOCX;
  `ExamFormat.candidate_fields`; `PassageKind::description`.
- `HomeState` lives in the `Navbar` layout; both pages run their steps as
  `spawn_forever` tasks. New components `script_editor.rs` (`ScriptEdit`) and
  `task_editor.rs` (`TaskDraft`).
- Deleting a never-saved exam id writes its tombstone, as in 0.9.1.
- Docker: `dx build --release --web --cargo-args=--locked`, `./server
  --non-interactive`, and a `.dockerignore` that keeps `.env` files, `data/` and
  every `target/` out of the build context.
- 367 unit tests (0.10.0: 318); plain `cargo test` compiles again (146 tests).
  `save-safety.cjs` gains a discard group.

#### Known, for a later release

- On a network bind (Docker, LAN) the app checks no `Host`, so it is not
  protected against DNS rebinding there; keep authentication in front.
- Opening an exam whose recording failed still shows "Recording the exam..." for
  5 s before the error; the Gemini client has no overall time budget or jitter;
  the exam list reads every exam's body; joining a whole exam's WAV takes up to
  ~200 MB of memory; closing the Windows console window skips the clean
  shutdown.

#### Upgrading

- A proxy or `cloudflared` aimed at the **main port** of a loopback bind is now
  refused: point it at `PUBLIC_PORT` with `PUBLIC_HOST`, as the docs already
  said. A tunnel ingress that rewrites `Host` (`httpHostHeader`) is refused too.
- Exams saved before may show new issues when opened (note completion without
  its text, a gap without its blank line); they block nothing.
- The first exam recording after the upgrade reads the announcements again once
  (their wording changed; a few cents).

### Tiếng Việt

#### Có gì mới

- **Sửa kịch bản của một part** ("Edit script") trên cả hai trang, mỗi lượt
  "Speaker A: ..." một dòng. Chữ đang gõ được giữ khi sang trang kia. Nhãn
  người nói mà part không có ("speaker b:", "Speaker C:" trong hội thoại hai
  người) hoặc nhãn thiếu dấu hai chấm bị báo kèm số dòng, thay vì bị nối vào
  lượt trước rồi đọc to. Sửa chỉ áp vào đúng kịch bản lúc mở editor, và trong
  lúc editor mở thì không bước nào đọc kịch bản (câu hỏi, ghi âm, sinh lại)
  được chạy. Áp dụng xong, kịch bản và câu hỏi được kiểm lại, file tải về đổi
  tên mới và trang đề thi tự lưu; bản thu đọc kịch bản cũ được báo là cũ.
- **Sửa một khối câu hỏi** ("Edit Q..") với đúng các trường dạng bài đó in ra:
  đoạn ghi chú hoặc tóm tắt có ô trống (kể cả khi model không gửi), thêm/bớt
  phương án dùng chung và phương án trắc nghiệm, chọn chữ cái hoặc T/F/NG cho
  đáp án, và đáp án văn bản mỗi dòng một biến thể, giữ nguyên như đã gõ
  ("2,500", "24/7", dấu cách). Bỏ được đoạn tóm tắt hoặc phương án thừa.
  Editor không bao giờ chặn Lưu; validator báo lỗi. Phím Escape đóng editor.
- **"Discard draft"** trong khung nháp của phiên, sau khi xác nhận, cho nháp
  của đề không đang mở (không bao giờ lúc nháp đang được lưu hoặc xóa).

#### Sửa lỗi

- **Giới hạn số từ.** Với "AND/OR A NUMBER", một con số đi kèm được miễn:
  "15 May", "25 dollars", "3.5 million", "one hundred and twenty" đạt ONE WORD
  AND/OR A NUMBER, còn "first aid", "half price" hay "salt and pepper" vẫn tính
  đủ từ và "15 May 2026" có hai con số. Khi không cho số, token viết bằng chữ
  số ("25 cats") bị từ chối, nhưng "A4" hay "COVID-19" vẫn là từ.
- **Note completion** (IELTS Part 1 và 4) giờ phải có đoạn text với đủ ô
  (n)______ như Summary completion: thiếu hoặc lặp ô là lỗi, ô thiếu đường kẻ
  là cảnh báo. Phương án dùng chung, đoạn tóm tắt hay câu hỏi mà đề không in ra
  có cảnh báo nói rõ. Câu của Sentence completion phải có chỗ trống.
- **Đề in:** rubric trắc nghiệm liệt kê mỗi chữ cái một lần ("A, B or C"); khung
  Họ và tên / Số báo danh / Số phách chỉ in cho đề HSG; "Your answers" chỉ in
  trên ô trả lời; đề và phát thanh viên nói "Listen to an interview once" thay
  vì đọc nhãn của app như "interview (host + 2 guests)".
- **Quyền truy cập.** Mọi server function kiểm quyền trước tiên. Trang của
  website khác (`Sec-Fetch-Site: cross-site` hoặc `same-site`) bị từ chối trên
  mọi kiểu bind. Trên bind loopback, request Remote (trang bị DNS rebinding,
  proxy vào cổng chính, mở thẳng `PUBLIC_PORT`) bị từ chối kèm địa chỉ cần mở.
  `/audio` và `/voice-sample` chỉ kiểm địa chỉ, nên bản thu gửi qua email vẫn
  phát được.
- Trang One part giữ kết quả và bước đang chạy khi sang Whole exam. Khung nháp
  của phiên không còn bật lên khi đang gõ vào đề đang mở.
- Request bị từ chối (chủ đề quá dài, không có chủ đề để tóm tắt, quá nhiều bản
  thu đang chạy) không còn tốn lượt rate limit.
- Kịch bản quá 200 lượt, 3.000 từ hoặc 30.000 ký tự là lỗi trên trang và bị từ
  chối khi sinh câu hỏi hoặc ghi âm; yêu cầu sinh câu hỏi kiểm cả người nói.
- Thanh điều hướng đọc được và đánh dấu trang đang xem; nút bị khóa trông bị
  khóa.

#### 🧰 Bên trong

- `ingress::require_app_access` đứng đầu mọi server function, có test quét
  `src/application`; lõi thuần (`classify`, `app_access`, `stream_access`,
  `refusal_message`) sau các wrapper mỏng. Tên dưới `.localhost` vẫn là máy này.
- `Passage::parse_edited`, `Passage::size_problem`; `Task::printed_summary`,
  `prints_stems` và `printed_shared_options` dùng chung cho Markdown và DOCX;
  `ExamFormat.candidate_fields`; `PassageKind::description`.
- `HomeState` nằm trong layout `Navbar`; cả hai trang chạy các bước bằng
  `spawn_forever`. Component mới `script_editor.rs` (`ScriptEdit`) và
  `task_editor.rs` (`TaskDraft`).
- Xóa một đề chưa từng lưu vẫn ghi tombstone như 0.9.1.
- Docker: `dx build --release --web --cargo-args=--locked`, `./server
  --non-interactive`, và `.dockerignore` loại file `.env`, `data/` và mọi
  `target/` khỏi build context.
- 367 unit test (0.10.0: 318); `cargo test` mặc định biên dịch lại được (146
  test). `save-safety.cjs` có thêm nhóm Discard.

#### Biết rồi, để bản sau

- Trên bind mạng (Docker, LAN) app không kiểm `Host`, nên không chống được DNS
  rebinding ở đó; hãy giữ lớp xác thực phía trước.
- Mở đề có bản thu bị lỗi vẫn hiện "Recording the exam..." 5 giây rồi mới báo
  lỗi; client Gemini chưa có ngân sách thời gian tổng và jitter; danh sách đề
  vẫn đọc cả nội dung từng đề; ghép WAV cả đề tốn tới khoảng 200 MB bộ nhớ;
  đóng cửa sổ console Windows bỏ qua bước tắt sạch.

#### ⚠️ Cần biết khi nâng cấp

- Proxy hoặc `cloudflared` trỏ vào **cổng chính** của bind loopback giờ bị từ
  chối: trỏ vào `PUBLIC_PORT` kèm `PUBLIC_HOST`, đúng như tài liệu vẫn ghi.
  Ingress của tunnel viết lại `Host` (`httpHostHeader`) cũng bị từ chối.
- Đề đã lưu có thể hiện issue mới khi mở (Note completion thiếu đoạn text, ô
  thiếu đường kẻ); chỉ để xem, không chặn gì.
- Lần ghi âm cả đề đầu tiên sau khi nâng cấp đọc lại lời phát thanh một lần
  (câu chữ đã đổi; vài cent).

### 📊 Con số biết nói · Numbers

| Kiểm tra · Check | Kết quả · Result |
|---|---|
| `cargo fmt --check` | sạch · clean |
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba · clean, **0 warnings** on all three |
| `cargo test --features server --no-default-features` | **367/367**, 7 test chạy tay · 7 manual (0.10.0: 318) |
| `cargo test` (mặc định · default feature) | **146/146**, 1 test chạy tay · 1 manual (0.10.0: không biên dịch được · did not compile) |
| `cargo clippy` | 8 cảnh báo có từ trước, không thêm cảnh báo mới (0.10.0: 9) · 8 pre-existing warnings, none new (0.10.0: 9) |
| Review · Review | một bản audit ngoài được 31 agent kiểm chứng và phản biện, mỗi lỗi có bằng chứng file:line; 6 commit theo chủ đề, mỗi commit qua đủ cổng kiểm · an outside audit verified and challenged by 31 agents, every defect with file:line evidence; 6 topical commits, each passing every gate |
| Ma trận quyền truy cập · Access matrix (curl, server release tách biệt · isolated server) | 28 trường hợp đúng như mong đợi: cùng nguồn đạt; cross-site, same-site, DNS rebinding, `Origin: null`, proxy trên cổng chính bị từ chối kèm lời giải thích; bind mạng sau proxy viết lại `Host` vẫn chạy · 28 cases as expected: same-origin answers; cross-site, same-site, DNS rebinding, `Origin: null`, a proxy on the main port refused with the reason; a network bind behind a `Host`-rewriting proxy still works |
| Trình duyệt · Browser | gõ từng phím "dynamic retention x", "2,500", "24/7" được giữ nguyên; nhãn sai báo đúng dòng; editor còn nguyên sau khi chuyển trang; Apply không đổi gì thì không lưu · typed key by key, "dynamic retention x", "2,500", "24/7" kept; a wrong label names its line; the editor survives a page visit; an unchanged Apply saves nothing |
| `save-safety.cjs` (bản release, Brave headless · release bundle, headless Brave) | ✅ **10/10** nhóm, kể cả nhóm Discard mới, 0 lỗi runtime · groups, including the new discard group, 0 runtime errors |
| Bản Windows 0.11.0 · Windows build | `.exe` **10,2 MB** (10.171.392 byte, 0.10.0: 9.821.696) |
| `smoke.py` trên chính file `.exe` phát hành · on the release EXE | ✅ đạt, kể cả cài đặt `TEXT_PROVIDER`, các dòng key khi khởi động và đóng cửa sổ console · passed, including the text-provider setting, the startup key lines and closing the console window; "không có key" vẫn **không chạy được** trên máy build · "no key" still **not run** on the build host |
| Bản Linux 0.11.0 · Linux build | `.AppImage` **13,8 MB** (13.773.304 byte, 0.10.0: 13.625.848); **360** test chạy lại trong container · re-run inside the container; build offline sau `cargo fetch` · built offline after `cargo fetch` |
| `smoke.py` trên AppImage, Ubuntu 22.04 và 24.04 sạch · on the AppImage, clean Ubuntu 22.04 and 24.04 | ✅ đạt cả hai · passed on both, kể cả · including **khởi động khi không có key ở đâu · starting with no key anywhere** |
| Tiền tốn cho 0.11.0 · Spend for 0.11.0 | **0,0039 USD** Gemini (một kịch bản và một tên file để thử editor · one script and one file name to try the editor) |

## [0.10.0] – 2026-10-14 — ✍️ "Claude viết chữ, Gemini vẫn đọc." · "Claude writes the text, Gemini still reads it aloud."

Đến 0.9.1, mọi chữ của đề (chủ đề, kịch bản, câu hỏi, tên file) đều do Gemini
viết. **Từ 0.10.0, Claude của Anthropic cũng viết được: `TEXT_PROVIDER` chọn
mặc định cho server, và mỗi trang có ô "Text written by:" để chọn cho từng lần
chạy; trang đề thi lưu lựa chọn cùng đề.** App gọi thẳng Messages API của
Anthropic bằng reqwest, key `ANTHROPIC_API_KEY` được tìm như `GEMINI_API_KEY`
(biến môi trường, môi trường Windows, `.env`, hỏi ở console hoặc trên trình
duyệt). Claude không có giọng đọc, nên ghi âm, nghe thử và thiết kế giọng vẫn
dùng Gemini. Đo ngày 14/10: chữ của một đề IELTS tốn **0,130 USD** với Claude
Sonnet 5.5, so với 0,039 USD với Gemini 3.8 Flash, chất lượng theo phần kiểm
tra tương đương.
*Up to 0.9.1 Gemini wrote all of an exam's text (topics, scripts, questions,
file names). **From 0.10.0 Anthropic's Claude can write it too:
`TEXT_PROVIDER` sets the server's default, and each page has a "Text written
by:" choice for every run; the exam page saves the choice with the exam.** The
app calls Anthropic's Messages API directly with reqwest, and finds
`ANTHROPIC_API_KEY` the way it finds `GEMINI_API_KEY` (environment, Windows
environment, `.env`, the console prompt or the browser). Claude has no voices,
so recordings, voice samples and Voice Design stay on Gemini. Measured on
14 October: one IELTS exam's text costs **$0.130** with Claude Sonnet 5.5
against $0.039 with Gemini 3.8 Flash, with the same validator results.*

### English

#### What's new

- **Claude as a text provider.** `TEXT_PROVIDER=gemini|anthropic` (default
  `gemini`) chooses who writes topics, scripts, questions and download-name
  summaries. Both pages offer "Text written by: Gemini (Google) / Claude
  (Anthropic)", the server's default marked "(server default)"; the exam page
  keeps the choice in the saved exam. Exams saved before 0.10 follow the
  server's default. A failed request is never retried on the other provider.
- **Models and effort:** `ANTHROPIC_TEXT_MODEL` (default `claude-sonnet-5-5`),
  `ANTHROPIC_SUMMARY_MODEL` (default `claude-haiku-5-5`, the five words of a
  file name) and `ANTHROPIC_EFFORT` (`low`, `medium` or `high`, default `low`).
- **The Anthropic key, like the Gemini key.** `ANTHROPIC_API_KEY` from the
  process environment, the Windows environment or `.env`. With
  `TEXT_PROVIDER=anthropic` and no key, an interactive console asks for it
  after the Gemini key (masked with `*`, checked for free with Anthropic,
  saved in `.env` readable by its owner only); a browser on this computer gets
  a key box, at the top or under the choice when a page picks Claude. The
  startup lines add `Text provider (TEXT_PROVIDER): …` and
  `Anthropic API key (ANTHROPIC_API_KEY): …`; the Gemini line is unchanged.
- **Readable Claude errors:** a rejected key, an account that may not run
  requests (no balance, a usage or spend limit), a declined request, an
  unknown model. Only a 401 marks the key as rejected.
- **"AI spend"** replaces "Gemini spend": the exam's and the server's totals
  add both providers, priced per model.

#### Inside

- New `llm/claude.rs`: `ClaudeClient` on `POST /v1/messages` with a
  hard-coded root (`ANTHROPIC_BASE_URL` is never read), the key in a
  sensitive `x-api-key` header, one fixed `system` line against preambles,
  `output_config.effort` as the only thinking control, and
  `fallbacks: "default"` on text-model requests. A call has 100 s, retries
  included, to stay under Cloudflare Tunnel's 125 s; it is never repeated
  after a timeout, a 504 or an error that came late. Usage is metered before
  `stop_reason` is checked, thinking and cache tokens are counted once, and a
  fallback's attempts are priced at their own models' rates.
- New `llm/text.rs` (`TextClient`, a plain enum over the two clients) and
  `domain/provider.rs` (`TextProvider`). `secrets` keeps one browser key and
  one rejected key per provider. `CLAUDE.md` now says one client per provider.
- Prices for `claude-sonnet-5-5`, `claude-sonnet-5` (the fallback),
  `claude-haiku-5-5` and `claude-opus-5-5`.
- 318 unit tests (0.9.1: 288); two paid probes, `claude_paid_probe` and
  `text_provider_compare_probe`, named so `live_probe` does not run them.
- `smoke.py` and `save-safety.cjs` clear the Anthropic settings; `smoke.py`
  checks the new startup line and an invalid `TEXT_PROVIDER`.

#### Known, for a later release

- Questions are asked for as JSON in the prompt only; structured outputs,
  prompt caching and streaming are not used yet.
- The key check (`GET /v1/models`, free) proves a key works, not that the
  account has a balance: that shows on the first text request.
- Anthropic's Messages API has no per-request "do not store" switch; what it
  keeps follows the organisation's data-retention policy.

#### Upgrading

- Nothing changes until you choose Claude: `TEXT_PROVIDER` defaults to
  `gemini`. To use Claude, set `ANTHROPIC_API_KEY` and either
  `TEXT_PROVIDER=anthropic` or the page's choice.
- `GEMINI_API_KEY` is still needed for recordings.
- A malformed Anthropic setting stops startup only with
  `TEXT_PROVIDER=anthropic`; otherwise a note is printed and Claude is
  unavailable until it is fixed.
- Setting a spend limit for the key's workspace in the Claude Console is
  recommended: internet users on `PUBLIC_PORT` can choose Claude too.

### Tiếng Việt

#### Có gì mới

- **Claude viết chữ cho đề.** `TEXT_PROVIDER=gemini|anthropic` (mặc định
  `gemini`) chọn ai viết chủ đề, kịch bản, câu hỏi và tên file. Cả hai trang
  có ô "Text written by: Gemini (Google) / Claude (Anthropic)", lựa chọn mặc
  định của server ghi "(server default)"; trang đề thi lưu lựa chọn trong đề.
  Đề lưu trước 0.10 theo mặc định của server. Request lỗi không bao giờ tự
  chạy lại sang nhà cung cấp kia.
- **Model và mức suy nghĩ:** `ANTHROPIC_TEXT_MODEL` (mặc định
  `claude-sonnet-5-5`), `ANTHROPIC_SUMMARY_MODEL` (mặc định `claude-haiku-5-5`,
  năm chữ của tên file) và `ANTHROPIC_EFFORT` (`low`, `medium` hoặc `high`,
  mặc định `low`).
- **Key Anthropic giống hệt key Gemini.** `ANTHROPIC_API_KEY` lấy từ biến môi
  trường, môi trường Windows hoặc `.env`. Có `TEXT_PROVIDER=anthropic` mà
  thiếu key thì console hỏi sau key Gemini (che bằng `*`, kiểm tra miễn phí
  với Anthropic, lưu vào `.env` chỉ chủ file đọc được); trình duyệt trên máy
  này có ô nhập key, ở đầu trang hoặc ngay dưới ô chọn khi trang chọn Claude.
  Dòng khởi động thêm `Text provider (TEXT_PROVIDER): …` và
  `Anthropic API key (ANTHROPIC_API_KEY): …`; dòng Gemini giữ nguyên.
- **Lỗi Claude đọc được:** key bị từ chối, tài khoản không được chạy request
  (hết số dư, chạm giới hạn chi tiêu), request bị từ chối, model không tồn
  tại. Chỉ lỗi 401 mới đánh dấu key bị từ chối.
- **"AI spend"** thay cho "Gemini spend": tổng của đề và của server cộng cả
  hai nhà cung cấp, tính giá theo từng model.

#### 🧰 Bên trong

- `llm/claude.rs` mới: `ClaudeClient` gọi `POST /v1/messages` với địa chỉ cố
  định (không bao giờ đọc `ANTHROPIC_BASE_URL`), key trong header `x-api-key`
  được đánh dấu nhạy cảm, một câu `system` cố định chống lời mở đầu,
  `output_config.effort` là cần điều khiển suy nghĩ duy nhất, và
  `fallbacks: "default"` cho request của model viết chữ. Mỗi lời gọi có 100
  giây kể cả thử lại, để nằm dưới giới hạn 125 giây của Cloudflare Tunnel;
  không bao giờ thử lại sau timeout, lỗi 504 hay lỗi về muộn. Usage được ghi
  trước khi xét `stop_reason`, token suy nghĩ và token cache chỉ tính một lần,
  mỗi lượt fallback tính theo giá model của nó.
- `llm/text.rs` mới (`TextClient`, một enum thường bọc hai client) và
  `domain/provider.rs` (`TextProvider`). `secrets` giữ key trình duyệt và key
  bị từ chối riêng cho từng nhà cung cấp. `CLAUDE.md` giờ ghi "mỗi nhà cung
  cấp một client".
- Bảng giá thêm `claude-sonnet-5-5`, `claude-sonnet-5` (đích fallback),
  `claude-haiku-5-5` và `claude-opus-5-5`.
- 318 unit test (0.9.1: 288); hai probe trả phí `claude_paid_probe` và
  `text_provider_compare_probe`, đặt tên để `live_probe` không chạy chúng.
- `smoke.py` và `save-safety.cjs` xoá các biến Anthropic khỏi môi trường test;
  `smoke.py` kiểm tra dòng khởi động mới và `TEXT_PROVIDER` sai.

#### Biết rồi, để bản sau

- Câu hỏi được yêu cầu dạng JSON chỉ qua prompt; chưa dùng structured outputs,
  prompt caching hay streaming.
- Kiểm tra key (`GET /v1/models`, miễn phí) chỉ chứng minh key đúng, không
  chứng minh tài khoản còn số dư: điều đó lộ ra ở lần sinh chữ đầu tiên.
- Messages API của Anthropic không có tuỳ chọn "không lưu" theo từng request;
  việc giữ dữ liệu theo chính sách của tổ chức.

#### ⚠️ Cần biết khi nâng cấp

- Không chọn Claude thì không có gì thay đổi: `TEXT_PROVIDER` mặc định là
  `gemini`. Muốn dùng Claude, đặt `ANTHROPIC_API_KEY` rồi đặt
  `TEXT_PROVIDER=anthropic` hoặc chọn trên trang.
- Vẫn cần `GEMINI_API_KEY` để ghi âm.
- Cấu hình Anthropic sai chỉ chặn khởi động khi `TEXT_PROVIDER=anthropic`;
  ngược lại app in một dòng nhắc và Claude không dùng được cho tới khi sửa.
- Nên đặt giới hạn chi tiêu cho workspace của key trong Claude Console: người
  dùng Internet qua `PUBLIC_PORT` cũng chọn được Claude.

### 📊 Con số biết nói · Numbers

| Kiểm tra · Check | Kết quả · Result |
|---|---|
| `cargo fmt --check` | sạch · clean |
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba · clean, **0 warnings** on all three |
| `cargo test --features server --no-default-features` | **318/318**, 7 test chạy tay · 7 manual (0.9.1: 288) |
| Review · Review | 3 bản thiết kế độc lập, 3 agent phản biện; mỗi mốc code có agent soát và sửa riêng; một lượt soát nhất quán cuối · 3 independent designs, 3 critics; every milestone reviewed and fixed by a separate agent; a final consistency review |
| `dx serve` | ô chọn trên cả hai trang, chọn Claude được lưu và mở lại đúng cùng đề, nhãn "AI spend" có nguồn của cả hai key, 0 lỗi console · the choice on both pages, Claude saved and reopened with the exam, "AI spend" naming both key sources, 0 console errors |
| `claude_paid_probe` | key thật đạt, key bịa bị từ chối; kịch bản IELTS Part 4 dài nhất **619 từ, 0 lỗi, 11,3 s**; 10 câu hỏi, 0 lỗi, 7,1 s; tên file "Green Roofs Urban Stormwater Heat" 1,1 s; header fallback được chấp nhận · real key passes, a made-up one is refused; the longest IELTS Part 4 script **619 words, 0 issues, 11.3 s**; 10 questions, 0 issues, 7.1 s; file name in 1.1 s; fallback header accepted; **0,033 USD** |
| `text_provider_compare_probe` (một đề IELTS, 4 kịch bản cùng lúc + 6 khối câu hỏi · one IELTS exam, 4 scripts at once + 6 question blocks) | Gemini 3.8 Flash: 5 lỗi · errors, 2 cảnh báo · warnings, kịch bản · scripts 10,3/11,6 s, **0,039 USD**. Claude Sonnet 5.5: 6 lỗi · errors, 1 cảnh báo · warning, 11,0/12,4 s, **0,130 USD**. Cả hai · Both: 0 lỗi parse · parse failures, 0 lần thử lại · retries |
| Bản Windows 0.10.0 · Windows build | `.exe` **9,8 MB** (9.821.696 byte, 0.9.1: 9.780.736) |
| `smoke.py` trên chính file `.exe` phát hành · on the release EXE | ✅ đạt, kể cả `TEXT_PROVIDER` sai và các dòng key khi khởi động · passed, including an invalid `TEXT_PROVIDER` and the startup key lines; "không có key" vẫn **không chạy được** trên máy build · "no key" still **not run** on the build host |
| Bản Linux 0.10.0 · Linux build | `.AppImage` **13,6 MB** (13.625.848 byte, 0.9.0: 13.412.856); **311** test chạy lại trong container · re-run inside the container |
| `smoke.py` trên AppImage, Ubuntu 22.04 và 24.04 sạch · on the AppImage, clean Ubuntu 22.04 and 24.04 | ✅ đạt cả hai · passed on both, kể cả · including **khởi động khi không có key ở đâu · starting with no key anywhere** |
| Tiền tốn cho 0.10.0 · Spend for 0.10.0 | **0,163 USD** Anthropic + **0,039 USD** Gemini (hai probe trên · the two probes above) |

## [0.9.1] – 2026-10-08 — Bảo toàn bản nháp khi chuyển đề và lưu từ nhiều tab · Preserve drafts across navigation and concurrent tabs

### Tiếng Việt

#### Sửa lỗi và bổ sung

- Hàng đợi lưu dùng chung giữ bản chụp mới nhất của từng đề trong bộ nhớ phiên.
  Chuyển đề hoặc chuyển giữa One part và Whole exam không bỏ lượt lưu đang chạy
  hay chỉnh sửa đến trong lúc lưu. Nháp chưa đủ điều kiện autosave vẫn mở lại được.
- Khu vực trạng thái lưu chung hiển thị đề đang lưu, lỗi và xung đột; cho mở lại
  nháp và thử lại. Có cảnh báo rời trang khi còn thay đổi chưa lưu.
- Lưu và xóa kiểm tra `revision` trên server. Tab cũ không âm thầm ghi đè tab mới;
  ghi đè phải xác nhận phiên bản vừa đọc, và vẫn báo xung đột nếu bản đó đổi tiếp.
  Mở bản mới nhất cũng cần xác nhận bỏ chỉnh sửa cục bộ.
- Retry giữ nguyên payload và `mutation_id`: phản hồi bị mất sau khi server đã
  lưu không gây ghi lặp hoặc tăng revision lần nữa. Dấu xóa lâu dài chặn yêu cầu
  đến muộn làm đề đã xóa xuất hiện lại; nháp còn giữ có thể lưu thành đề mới.
- Chỉ ý định mở đề mới nhất được cập nhật giao diện hoặc báo lỗi. Tạo đề mới,
  đổi format, chỉnh sửa và xóa vô hiệu hóa phản hồi mở cũ; danh sách thư viện
  không nhận lại summary cũ hơn hoặc đề đã được xác định là đã xóa.
- Xóa chờ lượt lưu đang gửi có kết quả xác định. Chỉnh sửa phát sinh sau khi
  xác nhận xóa vẫn được giữ trong phiên để lưu dưới ID mới.
- Lưu, xóa và cleanup phối hợp bằng transaction SQLite `BEGIN IMMEDIATE`.
  Bản thu mất tham chiếu không làm mất văn bản: server lưu đề, bỏ liên kết và
  trả cảnh báo. Xóa một đề không làm mất bản thu đang chạy hoặc còn được đề khác dùng.
- Retention tính từ lúc job hoàn tất, không từ lúc tạo. Cleanup chỉ xóa nguyên tử
  tối đa 100 job đã kết thúc, quá hạn và không được tham chiếu mỗi lượt.
  WAV chỉ xóa sau commit; tệp thiếu không còn được báo là bản thu hợp lệ dài 0 giây.

#### Nâng cấp và kiểm chứng

- Dừng ứng dụng và sao lưu toàn bộ thư mục dữ liệu trước khi nâng cấp. Server
  và browser assets phải cùng phiên bản; tải lại tab cũ trước khi ghi.
  Đề cũ bắt đầu ở revision 1; job cũ đã kết thúc nhận thời điểm migration làm
  mốc retention. Rollback cần khôi phục cả chương trình và dữ liệu tương ứng.
- Nháp chưa lưu chỉ được giữ trong phiên, không có khôi phục sau đóng tab,
  lịch sử phiên bản hoặc thùng rác. Xem [hướng dẫn bảo toàn dữ liệu](docs/save-safety.md).
- Thêm 17 kiểm thử hồi quy: **288 đạt, 5 bỏ qua**. fmt, browser/server/wasm32
  check, build portable Windows và smoke test đạt. Kiểm thử trình duyệt hai tab
  bao gồm xung đột, mất phản hồi, mất mạng, mở đề đến muộn và xóa khi đang sửa.
  Không gọi Gemini trả phí. Clippy còn 8 cảnh báo có sẵn, không thêm cảnh báo mới.
- Smoke test chưa kiểm ca khởi động hoàn toàn không có key vì Windows đang có
  key trong cấu hình môi trường; không thay đổi cấu hình đó để chạy test.

### English

#### Fixed and added

- A layout-owned, per-exam save queue retains the latest in-session snapshots
  across exam and route changes, including edits made while a save is in flight.
  Unarmed drafts remain recoverable from the shared session panel.
- Global save status exposes pending work, errors, manual retries and conflicts.
  Leaving the page warns while work is unsaved. Conflict replacement requires
  explicit confirmation against a freshly read server revision.
- Revision-checked saves and deletes prevent stale tabs from overwriting newer
  work. Mutation receipts make retries after lost acknowledgements idempotent;
  permanent ID-only tombstones prevent delayed writes from resurrecting deleted exams.
- Only the latest open intent may replace the current exam or report an error.
  Library responses cannot restore known deletions or replace newer summaries.
  Deletion waits for in-flight saves; later local edits survive as a draft that
  can be saved under a new ID.
- Immediate SQLite transactions coordinate saves, deletes and recording cleanup.
  Missing references are detached with a warning while exam text is saved.
  Active and shared recordings survive deletion; missing WAVs are not playable tracks.
- Retention starts at job completion. Cleanup atomically removes at most 100
  expired terminal, unreferenced jobs per pass, deleting files only after commit.

#### Upgrade and verification

- Stop the app and back up the entire data directory. Upgrade server and browser
  assets together and reload older tabs before writing. Legacy exams start at
  revision 1; legacy terminal jobs use migration time for retention. Rollback
  requires the matching application and complete pre-upgrade data backup.
- Draft protection is session-only; closing the tab does not preserve unsaved
  drafts. See [data-safety and verification notes](docs/save-safety.md).
- **288 tests passed, 5 ignored**, including 17 new regressions. Formatting,
  browser/server/wasm32 checks, the Windows portable build and smoke tests passed.
  Two-tab browser tests cover conflicts, lost acknowledgements, offline retries,
  late opens and edits during deletion. No paid Gemini requests were made.
  Strict Clippy retains eight existing warnings and introduces none.
- The no-key startup smoke scenario was skipped because a key is present in the
  Windows environment; that configuration was not modified for testing.

## [0.9.0] – 2026-10-07 — 🌐 "Sẵn sàng ra Internet qua Cloudflare Tunnel, và biết mình đang chạy ở đâu." · "Ready for the internet through Cloudflare Tunnel, and aware of the copy already running."

Đến 0.8.2, app coi "server bind vào 127.0.0.1" là "người dùng đang ngồi tại
máy". Đặt Cloudflare Tunnel trước nó thì `cloudflared` cũng gọi vào
127.0.0.1, nên ai trên Internet cũng được nhập API key, tạo và xoá giọng trong
project Google của chủ máy. **Từ 0.9.0, app xét từng request: máy này, qua
tunnel, hay nơi khác; có cổng riêng cho tunnel; hỏi key ngay trên console khi
thiếu; và khi mở thêm một bản thì hỏi có tắt bản đang chạy (kể cả Windows
service) hay dùng luôn bản đó.** Bản ghi âm bị cắt ngang vì tắt server không
còn treo 45 phút rồi chặn luôn việc ghi âm mới.
*Up to 0.8.2 the app took "the server listens on 127.0.0.1" to mean "the user
sits at this computer". With Cloudflare Tunnel in front, `cloudflared` also
connects to 127.0.0.1, so anyone on the internet could enter an API key and
design or delete voices in the owner's Google project. **From 0.9.0 the app
judges every request (this computer, the tunnel, or elsewhere), has a port of
its own for the tunnel, asks for a missing key at the console, and when a
second copy starts it asks whether to stop the running one (a Windows service
included) or use it.** A recording cut off by a stop no longer hangs for 45
minutes and then blocks new recordings.*

### English

#### What's new

- **Who may do what, decided per request.** A request is *Local* (this
  computer, on the main port), *Published* (through Cloudflare Tunnel, on
  `PUBLIC_PORT` with a `Host` named in `PUBLIC_HOST`) or *Remote* (anything
  else). Entering an API key in the browser and deleting designed voices need
  a Local request; designing a voice works for Local and Published. A request
  is never Local when it carries forwarding headers (`cf-connecting-ip`,
  `x-forwarded-for`, `forwarded`, `via`, …), a `Host` or `Origin` that is not
  this computer, or `Sec-Fetch-Site: cross-site`, so web pages, DNS rebinding
  and a misrouted proxy cannot borrow the owner's rights. On a `0.0.0.0` or LAN
  bind every request is Remote, as before.
- **A port for Cloudflare Tunnel.** `PUBLIC_PORT=8081` opens a second listener
  on the same address; `PUBLIC_HOST=app.example.com` (required with it) names
  the tunnel hostname, so only requests for that name count as Published. The
  route in Cloudflare points to `http://127.0.0.1:8081`; any other reverse
  proxy must use `PUBLIC_PORT` too, never the main port.
- **The console asks for a missing key.** When no `GEMINI_API_KEY` is in the
  environment, the Windows environment or `.env`, an interactive run asks
  "Paste your Gemini API key (shown as *)", checks it with Google for free and
  saves it in `.env`, readable by its owner only (0600 on Linux, an
  owner/SYSTEM/Administrators ACL on NTFS). Three tries; Enter alone leaves it
  to the browser form on this computer. Never asked with `--service`,
  `--non-interactive`, in Windows session 0 or under `dx serve`.
- **A second copy asks before it fights for the port.** If this app already
  holds the port or the data folder, an interactive run says so and asks
  "Stop it and start this copy instead? [y/N]". *N* (the default) opens the
  browser to the running copy and exits. *y* asks a console copy to stop
  (`POST /instance/stop` with the token from its `instance.json`) and ends it
  after 10 s if it does not; a Windows service is stopped through the service
  manager and started again by a hidden watcher as soon as this copy exits,
  while the user stays signed in. Nothing is stopped unless the process is the
  one listening on that port and runs the same program. Non-interactive runs
  still fail, now naming the running copy ("Cannot listen … already running
  there").
- **`--service NAME`** for running under NSSM: no prompts, no browser, and the
  copy reports itself as that Windows service.
- **`GET /instance`** answers Local requests with the app, version, PID and
  folders of the running copy (no secret); every other request gets 404.
- **Recordings cut off by a stop fail at the next start** with "The server
  stopped before this recording was finished. Make the recording again.",
  so the page stops waiting at once.

#### Fixed

- Behind a tunnel or another reverse proxy on 127.0.0.1, internet users were
  treated as this computer (browser key entry, voice design and deletion).
- A recording interrupted by a stop stayed "running" for up to 45 minutes,
  counted towards the limit of 10 recordings at a time until it was purged
  (forever with `AUDIO_RETENTION_HOURS=0` or for a saved exam), and the
  library showed it as running.
- A web page open in the teacher's browser could send a plain POST to
  `127.0.0.1:8080` and act as this computer.
- A refused key entry, design or deletion no longer uses up the rate limit
  first; deleting has its own limit (`Bucket::VoiceDelete`), so designs made
  through the tunnel cannot block it.
- `docker compose stop` (SIGTERM) now stops the server cleanly instead of
  waiting 10 s for a kill; open downloads get at most 5 s.
- A key saved with "Remember" was readable by other users of the computer
  when the folder allowed it.

#### Inside

- New `infrastructure::ingress` (the classification), `listeners` (bind,
  serve two listeners, one shutdown signal), `instance` (lock, `instance.json`,
  routes, probe, takeover, Windows and `/proc` helpers) and `console` (masked
  input, [y/N], Ctrl+C restores the console). `bootstrap` became `prepare` and
  `finish`, so the lock and the ports are taken before the key is asked for.
- `DATA_DIR/instance.lock` is held for the whole process (`File::try_lock`,
  Rust **1.89+**); the interrupted-job sweep runs only while holding it.
- `/audio` and `/voice-sample` answer with `Cache-Control: private, no-cache`.
- New dependencies: `rpassword` (masked input), `windows-sys` features for the
  service manager, the TCP listener table and process control, `libc` on Unix.
  server.exe still imports no user32, shell32 or gdi32.
- 271 unit tests (0.8.2: 198); `smoke.py` adds `/instance`, the published
  port, second copies, the stop request, caching and interrupted recordings.

#### Known, for a later release

- The installer for the Windows service (`install-service.ps1`), giving
  teachers the right to stop and start it, and the tunnel go-live are the next
  steps (see `ROADMAP.md`). Stopping a real service from a manual copy has
  only been tested with unit tests and the watcher script.
- The restart watcher lives in the user's session: after signing out, a
  stopped service starts again only at the next boot.
- On FAT/exFAT drives `.env` cannot be restricted; a note is printed.
- The masked prompt was tested at a Linux terminal; on Windows only through
  tests, because the build machine has a key in its Windows environment.
- Text steps behind the tunnel may hit Cloudflare's 125-second limit (524)
  when Google is slow; to be measured after going live.

#### Upgrading

- `.env.example` now uses `IP=127.0.0.1`; Docker still sets `0.0.0.0` itself.
- `PUBLIC_PORT` without `PUBLIC_HOST` stops startup with a clear message.
- Stop copies of 0.8.2 or earlier that use the same data folder before
  starting 0.9.0: they take no lock, so their unfinished recordings would be
  marked failed.
- Scheduled tasks and other unattended starts should pass
  `--non-interactive --no-open` (session 0 is detected on its own).
- Building from source needs Rust 1.89 or newer.

### Tiếng Việt

#### Có gì mới

- **Ai được làm gì, xét theo từng request.** Request là *Local* (chính máy
  này, cổng chính), *Published* (qua Cloudflare Tunnel, vào `PUBLIC_PORT` với
  `Host` có trong `PUBLIC_HOST`) hoặc *Remote* (mọi trường hợp khác). Nhập API
  key trên trình duyệt và xoá giọng thiết kế chỉ được với request Local; tạo
  giọng được cả Local và Published. Request không bao giờ là Local khi mang
  header chuyển tiếp (`cf-connecting-ip`, `x-forwarded-for`, `forwarded`,
  `via`…), có `Host` hoặc `Origin` không phải máy này, hay
  `Sec-Fetch-Site: cross-site`; nhờ vậy trang web lạ, DNS rebinding hay proxy
  trỏ nhầm không mượn được quyền của chủ máy. Bind `0.0.0.0` hoặc IP mạng LAN
  thì mọi request là Remote, như trước.
- **Cổng riêng cho Cloudflare Tunnel.** `PUBLIC_PORT=8081` mở thêm một cổng
  trên cùng địa chỉ; `PUBLIC_HOST=app.example.com` (bắt buộc đi kèm) là tên
  miền của tunnel, chỉ request mang đúng tên đó mới là Published. Route trên
  Cloudflare trỏ vào `http://127.0.0.1:8081`; reverse proxy khác cũng phải
  dùng `PUBLIC_PORT`, không bao giờ cổng chính.
- **Thiếu key thì console hỏi.** Không có `GEMINI_API_KEY` trong biến môi
  trường, môi trường Windows hay `.env` thì lần chạy có console hỏi "Paste your
  Gemini API key (shown as *)", kiểm tra miễn phí với Google rồi lưu vào `.env`
  chỉ chủ file đọc được (0600 trên Linux, ACL chủ file/SYSTEM/Administrators
  trên NTFS). Ba lần thử; bấm Enter để nhập sau trên trình duyệt của máy này.
  Không bao giờ hỏi khi có `--service`, `--non-interactive`, ở session 0 của
  Windows hay dưới `dx serve`.
- **Mở thêm một bản thì hỏi trước.** App đã chạy và giữ cổng hoặc thư mục dữ
  liệu thì lần chạy có console báo và hỏi "Stop it and start this copy
  instead? [y/N]". *N* (mặc định) mở trình duyệt vào bản đang chạy rồi thoát.
  *y* thì nhờ bản chạy bằng console tự dừng (`POST /instance/stop` với token
  trong `instance.json` của nó), quá 10 giây thì kết thúc nó; với Windows
  service thì dừng qua Service Manager, và một tiến trình ẩn bật lại service
  ngay khi bản chạy tay thoát (nếu người dùng chưa đăng xuất). Không dừng gì
  nếu tiến trình kia không đúng là chương trình này và không đúng là tiến
  trình đang giữ cổng. Lần chạy không có console vẫn thất bại, nhưng giờ nói
  rõ bản nào đang chạy ("Cannot listen … already running there").
- **`--service NAME`** để chạy dưới NSSM: không hỏi, không mở trình duyệt, tự
  khai là Windows service tên đó.
- **`GET /instance`** chỉ trả lời request Local: app, phiên bản, PID và thư mục
  của bản đang chạy (không có gì bí mật); request khác nhận 404.
- **Bản ghi bị cắt vì tắt server thành lỗi ở lần khởi động sau**: "The server
  stopped before this recording was finished. Make the recording again.", nên
  trang thôi chờ ngay.

#### Sửa lỗi

- Sau tunnel hay reverse proxy khác trên 127.0.0.1, người dùng Internet được
  coi là chính máy này (nhập key, tạo và xoá giọng).
- Bản ghi bị tắt ngang ở trạng thái "đang chạy" tới 45 phút, chiếm chỗ trong
  giới hạn 10 bản ghi cùng lúc cho tới khi bị dọn (không bao giờ nếu
  `AUDIO_RETENTION_HOURS=0` hoặc là đề đã lưu), và thư viện đề vẫn ghi "đang
  chạy".
- Một trang web mở trong trình duyệt của giáo viên có thể gửi POST tới
  `127.0.0.1:8080` và được coi như chính máy này.
- Nhập key, tạo hay xoá giọng bị từ chối không còn tiêu lượt giới hạn trước;
  xoá giọng có giới hạn riêng (`Bucket::VoiceDelete`), nên tạo giọng qua tunnel
  không chặn được việc xoá.
- `docker compose stop` (SIGTERM) giờ dừng server êm thay vì chờ 10 giây rồi
  bị kill; tải file đang dở được chờ tối đa 5 giây.
- Key lưu bằng "Remember" có thể bị người dùng khác trên máy đọc nếu thư mục
  cho phép.

#### 🧰 Bên trong

- Module mới `infrastructure::ingress` (phân loại request), `listeners` (bind,
  chạy hai cổng, một tín hiệu tắt), `instance` (khoá, `instance.json`, route,
  dò bản đang chạy, takeover, phần Windows và `/proc`) và `console` (nhập che
  ký tự, [y/N], Ctrl+C trả console về như cũ). `bootstrap` tách thành
  `prepare` và `finish`, để khoá và cổng được giữ trước khi hỏi key.
- `DATA_DIR/instance.lock` được giữ suốt đời tiến trình (`File::try_lock`, Rust
  **1.89+**); việc đánh dấu bản ghi dở dang chỉ chạy khi đang giữ khoá đó.
- `/audio` và `/voice-sample` trả `Cache-Control: private, no-cache`.
- Dependency mới: `rpassword` (nhập che ký tự), các feature `windows-sys` cho
  Service Manager, bảng cổng TCP đang nghe và điều khiển tiến trình, `libc`
  trên Unix. server.exe vẫn không gọi user32, shell32 hay gdi32.
- 271 unit test (0.8.2: 198); `smoke.py` thêm `/instance`, cổng tunnel, bản
  thứ hai, yêu cầu dừng, cache và bản ghi dở dang.

#### Biết rồi, để bản sau

- Installer cho Windows service (`install-service.ps1`), cấp cho giáo viên
  quyền dừng và bật service, và việc đưa tunnel lên sóng là bước tiếp theo
  (xem `ROADMAP.md`). Dừng một service thật từ bản chạy tay mới chỉ được kiểm
  bằng unit test và script của tiến trình bật lại.
- Tiến trình bật lại service sống trong phiên của người dùng: đăng xuất rồi
  thì service đã dừng chỉ chạy lại ở lần khởi động máy sau.
- Trên ổ FAT/exFAT không giới hạn được quyền đọc `.env`; app in một dòng nhắc.
- Ô nhập key che ký tự đã được thử ở terminal Linux; trên Windows chỉ qua
  test, vì máy build có key trong môi trường Windows.
- Qua tunnel, bước sinh chữ có thể chạm giới hạn 125 giây của Cloudflare (lỗi
  524) khi Google chậm; sẽ đo sau khi lên sóng.

#### ⚠️ Cần biết khi nâng cấp

- `.env.example` giờ dùng `IP=127.0.0.1`; Docker vẫn tự đặt `0.0.0.0`.
- Có `PUBLIC_PORT` mà thiếu `PUBLIC_HOST` thì app báo rõ và không khởi động.
- Tắt các bản 0.8.2 trở về trước đang dùng cùng thư mục dữ liệu trước khi chạy
  0.9.0: chúng không giữ khoá, nên bản ghi đang làm dở của chúng sẽ bị đánh
  dấu lỗi.
- Task Scheduler và các kiểu khởi động không người trông nên thêm
  `--non-interactive --no-open` (session 0 thì app tự nhận ra).
- Build từ mã nguồn cần Rust 1.89 trở lên.

### 📊 Con số biết nói · Numbers

| Kiểm tra · Check | Kết quả · Result |
|---|---|
| `cargo fmt --check` app và launcher · app and launcher | sạch · clean |
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba · clean, **0 warnings** on all three |
| `cargo test --features server --no-default-features` | **271/271** trên Windows, 5 test chạy tay · 5 manual (0.8.2: 198) |
| Review · Review | 4 agent phản biện thiết kế; mỗi phần code có agent soát riêng; review cuối 6 góc nhìn × 3 phiếu: **11 lỗi xác nhận, đã sửa cả 11** · 4 design critics; every unit reviewed by a separate agent; final review over 6 dimensions × 3 votes: **11 confirmed findings, all fixed** |
| `dx serve` (proxy dev · dev proxy) | không thêm header chuyển tiếp: `/instance` 200, request là Local; `POST /instance/stop` từ chính trang bị chặn **403** · adds no forwarding header: `/instance` 200, Local; `POST /instance/stop` from the page itself **403** |
| Server nhàn rỗi · Idle server (0.8.2, đo cho câu hỏi VPS · measured for the VPS question) | **17 MB** RAM; 400 trang SSR · SSR pages trong · in 0,41 s, **0,7 ms CPU/trang · per page** |
| Bản Windows 0.9.0 · Windows build | `.exe` **9,6 MB** (9.627.136 byte, 0.8.2: 9.393.152); chỉ gọi DLL hệ thống của Windows, thêm `iphlpapi` để biết tiến trình nào giữ cổng · Windows system DLLs only, plus `iphlpapi` to tell which process holds a port; vẫn không có · still no `user32`/`shell32` |
| `smoke.py` trên chính file `.exe` phát hành · on the release EXE | ✅ đạt, kể cả các kiểm tra mới · passed, new checks included (`/instance`, cổng tunnel · tunnel port, bản thứ hai · second copies, `POST /instance/stop`, cache, bản ghi dở dang · interrupted recordings); "không có key ở đâu" vẫn **không chạy được** trên máy build · "no key anywhere" still **not run** on the build host |
| Takeover thật trên `.exe` phát hành · Live takeover on the release EXE | ✅ **4/4** trường hợp · cases: `y` dừng êm bản cũ · stops the old copy cleanly, Enter (N) thoát 0 · exits 0, bản không tương tác bị từ chối · a non-interactive copy is refused, takeover theo thư mục dữ liệu · data-folder takeover |
| Bản Linux 0.9.0 · Linux build | `.AppImage` **13,4 MB** (13.412.856 byte, 0.8.2: 13.224.440), build trong container Ubuntu 22.04 · built in an Ubuntu 22.04 container; fmt, check và · and **264** test chạy lại trong đó · re-run inside (test chỉ cho Windows không biên dịch ở đó · Windows-only tests are not compiled there) |
| `smoke.py` trên AppImage, Ubuntu 22.04 và 24.04 sạch · on the AppImage, clean Ubuntu 22.04 and 24.04 | ✅ đạt cả hai · passed on both, user `nobody`, kể cả · including **khởi động khi không có key ở đâu · starting with no key anywhere** |
| Ô nhập key che `*` trên terminal Linux · Masked key prompt at a Linux terminal | ✅ **11/11** trên pseudo-terminal, Ubuntu 24.04 · on a pseudo-terminal: tắt echo, hiện `*`, key không lộ · echo off, `*` shown, key never shown; Enter để nhập sau · Enter defers to the browser; Ctrl+C thoát 130 và trả terminal về như cũ · Ctrl+C exits 130 and restores the terminal |
| Tiền Gemini tốn cho 0.9.0 · Gemini spend for 0.9.0 | **0 USD**: không có lần gọi trả phí nào · no paid request (`docs/portable-verification-v0.9.0.md`) |

## [0.8.2] – 2026-10-06 — 🧩 "Một chữ `null` không còn làm hỏng cả khối câu hỏi." · "One `null` no longer sinks a whole question block."

Khi thử 0.8.1, Part 4 của một đề HSG báo "Question generation failed" chỉ
vì Gemini viết câu hỏi rỗng của một ô trống thành `null` thay vì `""`.
**0.8.2 đọc được câu trả lời đó, và dặn Gemini đừng viết như vậy nữa.**
*While 0.8.1 was being tested, Part 4 of an HSG exam reported "Question
generation failed" only because Gemini wrote the empty stem of a gap as
`null` instead of `""`. **0.8.2 reads that reply, and tells Gemini not to
write it.***

### English

#### Fixed

- **Gap questions no longer fail on `"stem": null`.** For summary
  completion, note completion and multiple selection the items have no
  question of their own, and Gemini sometimes wrote that empty stem as
  `null`; the whole block then failed with "Question generation failed: …
  invalid type: null, expected a string". A null or missing stem or option
  text now reads as empty, the way empty option lists and evidence already
  did. Nothing slips through: the validator still reports "Empty question"
  where a question type needs a stem and "Option A is empty" for an option
  without text, as issues beside the draft.
- The question prompt gains one rule: an empty string is `""`, an empty list
  is `[]`, never `null`.

#### Inside

- `Item.stem` and `Choice.text` (`src/domain/task.rs`) use the existing
  `null_as_default`; saved exams read and write exactly as before.
- Four tests: the reply that failed (an HSG Part 4 summary completion with
  `"stem": null`), a short answer whose null stem becomes an "Empty question"
  issue, a matching task whose null option text becomes "Option A is empty",
  and stems and option texts that are missing altogether. Without the fix
  all four fail.

#### Known, for a later release

- The validator does not check that note-completion notes contain every gap,
  and options on question types that take none are printed but not checked.
  Both are older than this release.

#### Upgrading

- Nothing to migrate.

### Tiếng Việt

#### Sửa lỗi

- **Câu hỏi có ô trống không còn hỏng vì `"stem": null`.** Với dạng điền tóm
  tắt, điền ghi chú và chọn nhiều đáp án, mỗi câu không có lời hỏi riêng, và
  Gemini đôi khi viết lời hỏi rỗng đó thành `null`; cả khối câu hỏi khi đó báo
  "Question generation failed: … invalid type: null, expected a string". Giờ
  lời hỏi hay nội dung lựa chọn là `null` hoặc thiếu hẳn đều được đọc là rỗng,
  như danh sách lựa chọn rỗng và trích dẫn đã được đọc từ trước. Không gì lọt
  qua: phần kiểm tra vẫn báo "Empty question" ở dạng bài cần lời hỏi và
  "Option A is empty" cho lựa chọn không có nội dung, thành lỗi hiện bên bản
  nháp.
- Prompt câu hỏi thêm một quy tắc: chuỗi rỗng là `""`, danh sách rỗng là
  `[]`, không bao giờ `null`.

#### 🧰 Bên trong

- `Item.stem` và `Choice.text` (`src/domain/task.rs`) dùng `null_as_default`
  sẵn có; đề đã lưu đọc và ghi đúng như cũ.
- Bốn test: đúng câu trả lời đã hỏng (khối điền tóm tắt Part 4 HSG có
  `"stem": null`), một câu trả lời ngắn có lời hỏi `null` thành lỗi "Empty
  question", một bài nối có lựa chọn `null` thành lỗi "Option A is empty", và
  lời hỏi, nội dung lựa chọn thiếu hẳn. Bỏ phần sửa đi thì cả bốn đều hỏng.

#### Biết rồi, để bản sau

- Phần kiểm tra chưa xem ghi chú của dạng điền ghi chú có đủ mọi ô trống
  không, và lựa chọn ở dạng bài không cần lựa chọn được in ra mà không được
  kiểm tra. Cả hai có từ trước bản này.

#### ⚠️ Cần biết khi nâng cấp

- Không cần chuyển đổi gì.

### 📊 Con số biết nói · Numbers

| Kiểm tra · Check | Kết quả · Result |
|---|---|
| `cargo fmt --check` app và launcher · app and launcher | sạch · clean |
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba · clean, **0 warnings** on all three |
| `cargo test --features server --no-default-features` | **198/198**, 4 test chạy tay · 4 manual (0.8.1: 194; +4 cho `null` · for `null`) |
| Bỏ phần sửa, chạy lại 4 test mới · New tests without the fix | **4/4 hỏng · fail**, như mong đợi · as they should |
| Part 4 HSG thật trên server dev, cùng chủ đề đã hỏng · Real HSG Part 4 on the dev server, the topic that failed | script 562 từ · words, khối điền tóm tắt (26)–(35) đọc được · summary completion block parsed; 3 lỗi giới hạn từ của chính phần kiểm tra · 3 word-limit issues from the validator itself; **0,009 USD** |
| Bản Windows 0.8.2 · Windows build | `.exe` **9,4 MB** (9.393.152 byte, 0.8.1: 9.394.688); chỉ gọi DLL hệ thống của Windows · Windows system DLLs only |
| `smoke.py` trên chính file `.exe` phát hành · on the release EXE | ✅ đạt · passed; "không có key ở đâu" vẫn **không chạy được** trên máy build · "no key anywhere" still **not run** on the build host. Khối điền tóm tắt Part 4 HSG trên chính `.exe` đó · An HSG Part 4 summary-completion block on that EXE: đủ 10 ô (26)–(35), 0 lỗi · all 10 gaps (26)–(35), 0 issues, **0,0082 USD** |
| Bản Linux 0.8.2 · Linux build | `.AppImage` **13,2 MB** (13.224.440 byte), build trong container Ubuntu 22.04 · built in an Ubuntu 22.04 container; fmt, check và · and 198 test chạy lại trong đó · re-run inside |
| `smoke.py` trên AppImage, Ubuntu 22.04 và 24.04 sạch · on the AppImage, clean Ubuntu 22.04 and 24.04 | ✅ đạt cả hai · passed on both, user `nobody`, kể cả · including **khởi động khi không có key ở đâu · starting with no key anywhere** |
| Tiền Gemini tốn cho 0.8.2 · Gemini spend for 0.8.2 | **0,017 USD**: hai lần sinh khối câu hỏi Part 4 HSG · two HSG Part 4 question runs (server dev · dev server 0,0088, `.exe` phát hành · release EXE 0,0082) (`docs/portable-verification-v0.8.2.md`) |

## [0.8.1] – 2026-10-06 — 📁 "Tên file nói lên nội dung, và tự tải về." · "File names that say what's inside, and save themselves."

Ở 0.8.0, mỗi lần tải về giáo viên nhận `IELTS_Part1_paper.docx`,
`HSG_exam_1a2b3c4d.wav`: mười file trong thư mục Downloads là mười cái tên
không ai nhớ là đề nào. **Từ 0.8.1, tên file cho biết loại đề, nội dung và
lúc tải, và có thể tự tải DOCX lẫn WAV ngay khi xong.**
*In 0.8.0 every download was called `IELTS_Part1_paper.docx` or
`HSG_exam_1a2b3c4d.wav`, so ten files in Downloads were ten names nobody could
place. **From 0.8.1 a file's name tells the test, what it is about and when it
was saved, and the DOCX and the WAV can save themselves as soon as they are
ready.***

### English

#### What's new

- **Download names that say what is inside.** Every DOCX, WAV and Markdown
  download is named `<test type>_<five-word summary>_<DD-MM-YYYY_HH-MM-SS>`,
  for example
  `IELTS-Listening-Part2_Riverside-Community-Garden-Volunteer-Orientation_06-10-2026_16-18-29.docx`
  (the Whole exam page leaves the part out:
  `HSG-Quoc-gia-Listening_Urban-Environment-And-City-Life_06-10-2026_16-25-18.docx`).
  The five words are written by `gemini-3.5-flash-lite` right after a script
  is written, from the exam's theme and the topics of the parts that have a
  script; they cost about $0.00005 a draft and show as "file names" in the
  exam's spend line. The time is the browser's clock, day first. The DOCX and
  the WAV of one draft share a name; new questions, a new recording or a new
  take of something already made get a new time, a first recording keeps the
  questions' name. Vietnamese letters lose their accents (`Hà Nội` becomes
  `Ha-Noi`) and names are valid on Windows, macOS and Linux. If Gemini has not
  answered within ten seconds, the file is named after the topics themselves.
- **Download the DOCX and WAV automatically.** A tick box on both pages, off
  by default and remembered by the browser (every tab follows it within two
  seconds). With it on, the DOCX downloads as soon as the last question block
  is written (of the part, or of the exam's last part, so exactly once per
  exam) and the WAV as soon as the recording is ready, including after
  "Check again". It can be ticked mid-run. Opening a saved exam never
  downloads anything, not even a recording that finishes after it was opened.
  Chrome and Edge ask once whether the site may download several files:
  choose Allow.
- New setting `GEMINI_SUMMARY_MODEL` (default `gemini-3.5-flash-lite`). The
  summary request sends no `thinking_level`, so each model thinks at its own
  default (minimal on Flash-Lite, a level 3.8 Flash refuses).

#### Inside

- `export/naming.rs` (pure: time stamp, accent folding, test type, summary
  and fallback words, stem, file name), `ui/naming.rs` (one `DraftNaming` per
  page: summaries kept with the topics they sum up, the stem fixed at a
  draft's first download, a draft token so a late download never names a
  newer draft, one download per file while it waits), `ui/prefs.rs`
  (`localStorage`), `components/auto_download.rs`.
- Server: `application::naming::summarize_topics`, `GeminiClient::generate_brief`
  (the model named per call, no thinking level, 20 s, 1,024 output tokens,
  same retries and meter), `prompts/summary.rs` (topics quoted as data and
  capped), `UsageStep::Naming`, `Bucket::Naming` (30 a minute), a price for
  3.5 Flash-Lite ($0.30 / $0.03 / $2.50 per million tokens, the same after
  2027), ignored test `brief_live_probe`.
- Downloads: the temporary link is attached to the page while it is clicked
  and blob URLs are revoked after a minute, not at once; the WAV still goes
  straight from `/audio/{job_id}` to disk. The player's WAV link became a
  button that names the file first.

#### Found while testing

- The first real run on the part page stopped with a borrow panic: an
  `if let` kept a read of the page state alive while the summary request
  wrote to it. Fixed before release, and noted in `CLAUDE.md`.
- A review of the change found that a first recording started a new name
  (so the step-by-step DOCX and WAV differed), that a late summary for an
  older exam could push out the current one, that the first download after
  opening an exam waited for its summary, and that the exam's spend line was
  not refreshed after a summary. All four fixed and checked in the browser.
- Not fixed here: a summary-completion question block can come back with
  `"stem": null` on an item, and that block then fails to parse ("Question
  generation failed: … invalid type: null, expected a string"). Seen once on
  HSG Part 4; "Regenerate questions" worked.

#### Upgrading

- Nothing to migrate. Saved exams open unchanged; "file names" appears in an
  exam's spend line only once a summary has been made for it.
- File names no longer carry the exam id; two downloads of the same draft in
  the same second get the same name and the browser numbers the second.

### Tiếng Việt

#### Có gì mới

- **Tên file tải về nói lên nội dung.** Mọi file DOCX, WAV và Markdown mang
  tên `<loại đề>_<năm chữ tóm tắt>_<ngày-tháng-năm_giờ-phút-giây>`, ví dụ
  `IELTS-Listening-Part2_Riverside-Community-Garden-Volunteer-Orientation_06-10-2026_16-18-29.docx`
  (trang Whole exam bỏ phần Part:
  `HSG-Quoc-gia-Listening_Urban-Environment-And-City-Life_06-10-2026_16-25-18.docx`).
  Năm chữ do `gemini-3.5-flash-lite` viết ngay sau khi có script, từ chủ đề
  chung của đề và chủ đề các part đã có script; mỗi bản nháp tốn khoảng
  0,00005 USD, hiện ở mục "file names" trong dòng chi phí của đề. Thời gian
  lấy theo đồng hồ của trình duyệt, ngày đứng trước. DOCX và WAV của cùng một
  bản nháp có chung tên; viết lại câu hỏi, ghi âm lại hay New take thì có thời
  gian mới, còn bản ghi đầu tiên giữ tên của bộ câu hỏi. Chữ tiếng Việt được
  bỏ dấu (`Hà Nội` thành `Ha-Noi`), tên hợp lệ trên Windows, macOS và Linux.
  Nếu sau 10 giây Gemini chưa trả lời, file được đặt tên theo chính các chủ đề.
- **Tự động tải DOCX và WAV.** Ô **Download the DOCX and WAV automatically**
  trên cả hai trang, mặc định tắt, trình duyệt nhớ lựa chọn (mọi tab theo
  trong vòng 2 giây). Bật lên thì DOCX được tải ngay khi viết xong khối câu
  hỏi cuối cùng (của part, hoặc của part cuối cùng trong đề, nên mỗi đề đúng
  một lần), WAV được tải ngay khi bản ghi xong, kể cả sau "Check again". Có thể
  bật giữa chừng. Mở một đề đã lưu không bao giờ tự tải gì, kể cả bản ghi xong
  sau khi mở. Chrome và Edge hỏi một lần có cho trang tải nhiều file không:
  chọn Cho phép.
- Biến cấu hình mới `GEMINI_SUMMARY_MODEL` (mặc định `gemini-3.5-flash-lite`).
  Yêu cầu tóm tắt không gửi `thinking_level`, nên model nghĩ ở mức mặc định
  của nó (minimal với Flash-Lite, mức mà 3.8 Flash không nhận).

#### 🧰 Bên trong

- `export/naming.rs` (thuần: thời gian, bỏ dấu, loại đề, chữ tóm tắt và chữ dự
  phòng, phần tên chung, tên file), `ui/naming.rs` (mỗi trang một
  `DraftNaming`: bản tóm tắt đi kèm chủ đề nó tóm tắt, phần tên chung cố định
  từ lần tải đầu của bản nháp, mã bản nháp để lượt tải muộn không đặt tên cho
  bản nháp mới hơn, mỗi file chỉ tải một lần khi đang chờ tên),
  `ui/prefs.rs` (`localStorage`), `components/auto_download.rs`.
- Phía server: `application::naming::summarize_topics`,
  `GeminiClient::generate_brief` (model chỉ định theo từng lần gọi, không
  thinking level, 20 giây, 1.024 token ra, cùng cơ chế thử lại và đồng hồ chi
  phí), `prompts/summary.rs` (chủ đề được trích như dữ liệu, có giới hạn),
  `UsageStep::Naming`, `Bucket::Naming` (30 lần mỗi phút), giá cho 3.5
  Flash-Lite (0,30 / 0,03 / 2,50 USD mỗi triệu token, không đổi sau 2027),
  test chạy tay `brief_live_probe`.
- Tải về: đường link tạm được gắn vào trang lúc bấm, blob URL được thu hồi sau
  một phút thay vì ngay lập tức; WAV vẫn đi thẳng từ `/audio/{job_id}` xuống
  đĩa. Link WAV của trình phát thành nút bấm để đặt tên trước khi tải.

#### 🕵️ Hậu trường

- Lần chạy thật đầu tiên trên trang part dừng vì lỗi mượn (borrow panic): một
  `if let` giữ lượt đọc trạng thái trang trong khi yêu cầu tóm tắt ghi vào đó.
  Đã sửa trước khi phát hành và ghi vào `CLAUDE.md`.
- Một vòng review tìm ra: bản ghi đầu tiên tạo tên mới (nên DOCX và WAV làm
  từng bước bị lệch tên), bản tóm tắt đến muộn của đề cũ có thể đẩy bản đang
  dùng ra, lần tải đầu sau khi mở đề phải chờ tóm tắt, và dòng chi phí của đề
  không cập nhật sau khi tóm tắt. Cả bốn đã sửa và thử lại trên trình duyệt.
- Chưa sửa ở bản này: khối câu hỏi dạng điền tóm tắt (summary completion) đôi
  khi trả về `"stem": null` cho một câu, khối đó không đọc được ("Question
  generation failed: … invalid type: null, expected a string"). Gặp một lần ở
  Part 4 HSG; bấm "Regenerate questions" là được.

#### ⚠️ Cần biết khi nâng cấp

- Không cần chuyển đổi gì. Đề đã lưu mở như cũ; mục "file names" chỉ hiện
  trong dòng chi phí của đề khi đề đó đã có bản tóm tắt.
- Tên file không còn chứa mã đề; hai lần tải cùng một file của cùng bản nháp
  trong cùng một giây có cùng tên, trình duyệt tự đánh số file thứ hai.

### 📊 Con số biết nói · Numbers

| Kiểm tra · Check | Kết quả · Result |
|---|---|
| `cargo fmt --check` app và launcher · app and launcher | sạch · clean |
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba · clean, **0 warnings** on all three |
| `cargo test --features server --no-default-features` | **194/194**, 4 test chạy tay · 4 manual (0.8.0: 181; +13: tên file, bỏ dấu, tem thời gian, giá Flash-Lite, prompt tóm tắt, yêu cầu không thinking level · names, accents, time stamp, Flash-Lite price, summary prompt, request without thinking level) |
| `brief_live_probe` (key thật · real key) | `gemini-3.5-flash-lite`: 1,2 s, 120 token vào · in, 5 ra · out, 0 thinking, ≈ 0,00005 USD → "Cities Hotel And Science Museum" |
| Trang part, IELTS Part 2, bật tự tải · Part page, IELTS Part 2, auto on | DOCX tự tải khi xong câu hỏi, WAV 9,4 MB tự tải khi xong bản ghi, **cùng tên** · DOCX on questions, 9.4 MB WAV on recording, **same name**; 5 nút tải tay dùng lại tên đó · 5 manual buttons reuse it; **1** yêu cầu Flash-Lite · Flash-Lite request (113 vào · in, 6 ra · out, 0,8 s) |
| Tắt tự tải, viết lại câu hỏi · Auto off, new questions | 0 file tự tải · auto downloads; DOCX tải tay có thời gian mới, giữ năm chữ, không gọi Gemini thêm · manual DOCX gets a new time, same words, no new call |
| Từng bước: Script only → câu hỏi → ghi âm · Step by step: script → questions → recording | DOCX và WAV **cùng tên** · **same name** (sau khi sửa · after the fix) |
| Trang Whole exam, HSG, 4 part, bật tự tải · Exam page, HSG, 4 parts, auto on | Part 4 lỗi câu hỏi → **0** file; "Regenerate questions" xong → **đúng 1** DOCX · Part 4 questions failed → **0** files; once regenerated → **exactly 1** DOCX |
| Mở đề đã lưu, bật tự tải · Opening a saved exam, auto on | **0** file tự tải · auto downloads; tóm tắt hỏi sẵn nên DOCX tải tay ra trong < 150 ms · summary fetched on open, manual DOCX in < 150 ms |
| Bản Windows 0.8.1 · Windows build | `.exe` **9,4 MB** (9.394.688 byte, 0.8.0: 9.335.808); chỉ gọi DLL hệ thống của Windows, như 0.8.0 · Windows system DLLs only, as in 0.8.0 |
| `smoke.py` trên chính file `.exe` phát hành · on the release EXE | ✅ đạt · passed; "không có key ở đâu" vẫn **không chạy được** trên máy build (key nằm trong môi trường Windows) · "no key anywhere" still **not run** on the build host (the key is in the Windows environment). Tên file trên chính `.exe` đó · Names on that EXE: `HSG-Quoc-gia-Listening-Part1_Hanoi-Weekend-Trip-Student-Discussion_06-10-2026_16-34-16_script.txt`, 0,0039 USD |
| Bản Linux 0.8.1 · Linux build | `.AppImage` **13,2 MB** (13.224.440 byte, 0.8.0: 13.183.480), build trong container Ubuntu 22.04 · built in an Ubuntu 22.04 container; fmt, check và · and 194 test chạy lại trong đó · re-run inside |
| `smoke.py` trên AppImage, Ubuntu 22.04 và 24.04 sạch · on the AppImage, clean Ubuntu 22.04 and 24.04 | ✅ đạt cả hai · passed on both, user `nobody`, kể cả · including **khởi động khi không có key ở đâu · starting with no key anywhere** |
| WASM release (chưa qua wasm-opt, vẫn crash trên Windows · not wasm-opt'd, it still crashes on Windows) | **4,21 MB** (0.8.0: 4,17 MB) |
| Tiền Gemini tốn cho 0.8.1 · Gemini spend for 0.8.1 | **khoảng 0,19 USD · about $0.19**: thử đầu-cuối trên server dev 0,186 USD (ba bản ghi ngắn là phần lớn · three short recordings are most of it), `.exe` phát hành 0,0039 USD, probe 0,00005 USD; bảy lần tóm tắt Flash-Lite tổng cộng 0,0004 USD · seven Flash-Lite summaries $0.0004 in all (`docs/portable-verification-v0.8.1.md`) |

## [0.8.0] – 2026-10-05 — 🎙️ "Mỗi người một giọng, đúng giọng vùng miền."

Ở 0.7.1, giáo viên đặt ba người nói của Part 1 HSG là *Female, British
English* và nhận về một bản ghi mà cả ba vai do **một giọng nữ Mỹ** đọc; vài
lượt giữa hội thoại còn bật thành giọng đàn ông trầm. Ba nguyên nhân, đã đo
lại trên chính file đó: giọng vùng miền chưa bao giờ tới model (30 giọng cổ
điển mà app dùng đều là General American), mỗi cặp giới + giọng vùng chỉ có
đúng một giọng (`Zephyr` cho cả A, B, C), và hai người nói chung một giọng
trong một request khiến Gemini tự "ứng biến" người thứ hai. **Từ 0.8.0, mỗi
người nói có một giọng riêng, đúng giới, đúng vùng, lấy từ thư viện giọng
vùng miền của Google; hai người trong một part không bao giờ chung giọng; và
giáo viên nghe thử, đổi, hay tự thiết kế giọng ngay trên cả hai trang.** Đọc
lại đúng đoạn HSG đó: 3 giọng thay vì 1, "tai AI" nghe ra giọng Anh thay vì
Mỹ, 0 lượt bị đổi thành giọng nam (0.7.1: 2/10). Script giờ có thể thở dài,
bật cười, ho đúng chỗ mà không một ký hiệu nào lọt vào đề hay transcript.

### Thay đổi

- **Mỗi người nói một giọng vùng miền của riêng mình.** Giọng vùng giờ nằm
  trong chính giọng đọc: app dùng giọng của Extended Voice Library
  (`en-gb-advisor-1`, `en-au-tutor-3`, `en-ie-concierge-5`…), mỗi ô giới ×
  giọng vùng có vài giọng (tiếng Anh–Anh 4–5 giọng mỗi giới, vì Part 1 HSG có
  ba người cùng giới). App tự gán: người nói trong một part không bao giờ
  chung giọng, các part của một đề ưu tiên giọng khác nhau, giọng giáo viên đã
  chọn thì giữ nguyên. Thẻ người nói hiện *Voice: Digital Assistant 1 ·
  automatic* cùng ba nút: **Listen** (nghe thử; lần đầu mỗi giọng ghi một mẫu
  ngắn, khoảng 0,005 USD, các lần sau miễn phí), **Another voice** (giọng khác
  cùng giới, cùng vùng mà chưa ai trong part dùng) và **Automatic** (để app
  chọn lại). Còn người nói chưa có giọng, hai người chung giọng hay giọng sai
  giới thì app không cho bắt đầu ghi âm.
- **Chín giọng vùng thay vì năm: thêm Irish, Scottish, South African và Indian
  English.** Bộ giọng được tuyển bằng cách cho từng giọng đọc một câu nặng
  giọng vùng, rồi đo cao độ (F0) và cho Gemini nghe lại ("tai AI"). Tai AI xác
  nhận giọng Anh, Mỹ, Scotland, Ấn Độ, Úc (nữ) và New Zealand (nam). Một số
  giọng **chỉ dựa trên danh mục của Google**, vì tai AI nghe hầu hết giọng
  không uốn "r" thành "England": toàn bộ giọng Canada và Nam Phi, một giọng
  nam Úc, hai giọng nữ New Zealand và một giọng Ireland mỗi giới. Các giọng
  này ở lại cho tới khi PO nghe mù và quyết định.
- **Sửa giọng ngay trên trang Whole exam.** Mỗi part có mục *Voices: A: …, B:
  …* với đúng thẻ người nói và hộp thoại của trang từng phần. Sửa một part thì
  app gán lại để các part vẫn khác giọng: đề IELTS thử nghiệm dùng 7 giọng
  khác nhau cho 4 part và người đọc lời dẫn.
- **Biết khi nào script hay bản ghi đã cũ.** Đổi giới, giọng vùng hay vai của
  một người nói sau khi đã có script thì trang báo tên, đại từ và cách nói có
  thể không còn khớp, và hỏi *Rewrite script and questions* hay *Keep this
  script*. Đổi giọng sau khi đã ghi âm thì trang báo *A voice changed after
  this recording was made; render it again.* App không lưu cờ nào: nó so
  người nói hiện tại với người nói lúc viết script và lúc ghi âm, nên mở một
  đề 0.7 hay để app tự gán giọng không đánh dấu gì là cũ.
- **New take: đọc lại một part, bỏ qua cache.** Gemini bỏ qua `seed`, nên
  trước đây một lượt đọc hỏng sẽ quay lại suốt 72 giờ cache. *New take of this
  part* (trang đề) và *New take (skip cache)* (trang từng phần) đọc lại đúng
  part đó và chỉ trả tiền part đó; các part khác và lời dẫn vẫn dùng lại.
- **Script biểu cảm: thở dài, bật cười, ho.** Ô *Expressive delivery (sighs,
  laughs)*, bật sẵn và lưu cùng đề, cho phép script dùng thưa thớt `<sigh>`,
  `<cough>`, `<laugh>`, `<chuckle>` giữa câu; giọng đọc diễn chúng chứ không
  đọc thành chữ. Đề, transcript, DOCX, Markdown, câu hỏi và nút *Download
  script* không bao giờ chứa các thẻ này; chỉ ô script trên màn hình giữ
  chúng cho giáo viên xem. Dù bật hay tắt, script nào cũng được yêu cầu tên,
  đại từ, chính tả và từ vựng khớp với giới và vùng của từng người nói.
- **Voice Design: tạo giọng từ một câu mô tả.** Trong hộp thoại người nói, mục
  *Designed voices* liệt kê các giọng thiết kế trong project Google của API
  key (nghe thử miễn phí, nút *Use*) và tạo giọng mới từ tên cùng một mô tả
  20–500 ký tự, ví dụ *"A warm woman in her forties with a clear Irish
  accent"*: mất khoảng 20 giây và khoảng 0,01 USD, xong thì phát mẫu và gán
  luôn cho người nói. App chỉ xoá được giọng do chính nó tạo, và chỉ tạo hay
  xoá khi chạy trên 127.0.0.1 hoặc ::1. Mỗi lượt của giọng thiết kế được đọc
  trong một request riêng.
- **Chi phí giọng nằm trong dòng chi phí của đề.** Mẫu nghe thử và giọng thiết
  kế được ghi sổ thành mục *voices* (ví dụ *voices $0.011*) và dòng chi phí
  cập nhật ngay khi mẫu hay giọng mới về.
- **Ô chọn hiện đúng giá trị đã lưu.** Trước đây hộp thoại người nói luôn hiện
  *British English* và *Student* dù đã lưu gì, không chọn lại được mục đầu
  tiên, và ô Format quay về IELTS sau khi tải lại trang.

### 🧰 Bên trong

- `domain/voice.rs`: `Voice`, `VoiceSource` (Library | Designed),
  `VoiceChoice` (Auto | Assigned | Chosen), `assign_voices` /
  `assign_exam_voices` (giữ giọng giáo viên chọn, giữ giọng đã gán nếu còn
  hợp, người còn lại lấy giọng trống đầu tiên của pool, ưu tiên giọng part
  khác chưa dùng; tất định, không bao giờ trùng), `next_voice`,
  `voice_conflicts`, `speaker_change`, `VoiceDesignRequest`. Cùng một luật
  chạy trên trình duyệt và trên server (`prepare_speakers`, gán lại lúc bắt
  đầu job rồi trả danh sách người nói đã dùng về cho trang). `describe()`
  không bao giờ nêu tên giọng, vì tên đó sẽ lọt vào script.
  `Passage.written_for` và `ExamPart.recorded_for` là cơ sở để suy ra "cũ".
- Danh mục giọng: `tts/default_voices.json` biên dịch vào app (pool theo giọng
  vùng × giới, sắp theo độ khác nhau, announcer `en-gb-tutor-9`);
  `voices.json` version 2 chỉ ghi đè (một danh sách không rỗng thay một pool);
  pool dưới ngưỡng (Anh 4, các giọng lõi 3, giọng mới 2) là một dòng thông báo
  khi khởi động.
- `plan_passage`: một bảng giọng cho cả passage; đoạn tối đa 200 từ và 2 giọng,
  chỉ gộp lượt cùng người nói và cùng style; giọng thiết kế đọc riêng từng
  lượt; nối 250 ms khi đổi người, 350 ms khi cùng người. Style của mỗi lượt là
  một câu ngắn cố định theo vai (`SpeakerRole::delivery_style`, ví dụ *polite
  and helpful*) cộng `EXAM_PACE`; không bao giờ có giọng vùng, giới, tuổi hay
  tên trong style.
- Cache giọng đọc v2 (`speech-cache-v2`): khoá gồm model, (nhãn, id giọng) và
  (người nói, style, lời) của từng lượt. `Reuse::Refresh` cho *New take*: đọc
  lại và ghi đè đoạn cũ.
- `domain/speech.rs` là ngữ pháp duy nhất của thẻ giọng: `SPEECH_TAGS` (theo
  tài liệu Google), `EXAM_SPEECH_TAGS` (4 thẻ đã đo), `READ_ALOUD_TAGS`,
  `display_text` cho transcript, đếm từ và kiểm grounding, `speech_text` cho
  TTS (bỏ thẻ lạ, `[ghi chú]`, dấu `|` lạc vì sẽ bị đọc ra),
  `markup_problems` thành cảnh báo nêu đúng lượt.
- `GeminiClient`: mọi request đi qua một đường `send` (retry, header, theo dõi
  key bị từ chối). Thêm Voices API: `list_voices`, `get_voice`,
  `delete_voice`, `create_voice` (`POST /v1beta/voices`, `"store": true`,
  request lưu trữ duy nhất của app, không bao giờ thử lại sau timeout, tính
  phí ước tính theo giá TTS vì Google chưa công bố giá). Tối đa **3** request
  TTS cùng lúc trong cả process; 429 đọc `retryDelay` của Google (tối đa 60
  s). Lỗi về giọng (`UnknownVoice`, `VoiceLimit`) không bao giờ bị coi là key
  hỏng.
- `tts/samples.rs` và route thường `GET /voice-sample/{voice_id}`: mẫu giọng
  nằm ở `DATA_DIR/audio/voices`, dọn sau 30 ngày không dùng.
  `Bucket::VoiceSample` 30 lần/phút, `Bucket::VoiceDesign` 5 lần/phút.
- Bảng `designed_voices` trong `jobs.db`: những giọng app đã tạo, giữ đúng
  giọng vùng (Google chỉ giữ mã ngôn ngữ, Scotland và Anh đều là `en-GB`).
  Danh sách giọng của project được nhớ 60 giây.
- `UsageStep::Voices` và `ExamUsage.voices`; request không tốn tiền thì không
  ghi hàng nào.
- `tools/voice_lab.py` (stdlib + numpy, không đóng gói): `catalog`, `probe`,
  `audition`, `score`, `report`, có trần chi tiêu, đọc key giống app và chỉ
  gửi trong header. F0 đo bằng YIN; "tai AI" là `gemini-3.8-flash` nghe audio
  và trả JSON giới, giọng vùng, số người nói, chữ bị đọc ra. `docs/voices.md`
  ghi nguyên nhân, 9 cổng quyết định (G1–G9) và cách chọn pool. Test chạy tay
  mới: `voice_live_probe`.
- Một đề 0.7.1 thật (`fixtures/saved_exam_0_7_1.json`) nằm trong unit test:
  vẫn mở được, không part nào bị đánh dấu cũ.

### 🕵️ Hậu trường: những điều chỉ đo mới biết

- **Giọng nam "ứng biến" là do trùng giọng.** Với đúng request của 0.7.1,
  `Zephyr` + `Zephyr` biến người thứ hai thành giọng nam trong 3/5 lần đọc;
  hai giọng `en-gb` khác nhau: 0/5. Vì thế "không bao giờ trùng giọng" là luật
  của domain, không phải tuỳ chọn.
- **`<long pause>` và `<whispers>` bị đọc thành chữ** ("Long pause.",
  "Whispers, don't tell anyone.") dù Google liệt kê chúng. Chỉ 4 thẻ không
  bao giờ bị đọc ra và được diễn trong đa số lần thử mới được dùng.
- **Style đổi theo từng dòng làm giọng trôi**: một dòng "calm" hạ cao độ 18 %,
  một lượt "worried" nâng 20 %. Cảm xúc từng dòng vì thế chỉ đi qua lời, dấu
  câu và 4 thẻ trên; style cố định theo người nói.
- **Google nhận giọng thiết kế trong request hai giọng**, trái với tài liệu.
  App vẫn cho giọng thiết kế đọc riêng như tài liệu nói; một hằng số đổi được
  khi Google xác nhận.
- **Mỗi giọng trong request tính thêm audio tham chiếu của nó** thành token
  đầu vào: giọng cổ điển 200–260, giọng thư viện 740–1.970, giọng thiết kế
  490–1.220.
- **Tai AI không phân biệt được các giọng không uốn "r"**: nó nghe giọng Nam
  Phi 6/6, Ireland 4/6, New Zealand 3/8 và Úc 2/8 thành "England", và từng
  gọi một giọng nữ Anh 188 Hz với một giọng nữ Úc 149 Hz là cùng một người.
  Nó chỉ được dùng để lọc, còn quyết định là của người nghe.
- **Kiểm thử đầu-cuối tóm một lỗi nhỏ**: sau khi bấm *Listen* (tốn tiền) hay
  tạo giọng, dòng chi phí của đề đứng yên tới bước kế tiếp. Đã sửa trước khi
  phát hành.

### ⚠️ Cần biết khi nâng cấp

- **Lần render lại đầu tiên của đề cũ phải trả tiền một lần.** Khoá cache đổi
  sang v2 (giọng và style mới), nên không đoạn nào của 0.7 được dùng lại:
  khoảng 0,32 USD cho bản ghi của một đề IELTS. Từ lần sau, render lại không
  đổi gì vẫn là 0 đồng.
- **`voices.json` của 0.7 không còn được dùng.** Nếu file vẫn đúng mặc định
  của 0.7, app đổi tên nó thành `voices.0.7.json` và ghi template version 2.
  Nếu đã sửa tay, app giữ nguyên từng byte nhưng bỏ qua, và console báo
  *0.7 format*: muốn ghi đè giọng thì viết lại theo version 2, hoặc xoá file
  để lấy template. File 0.7 hỏng vẫn chặn khởi động như trước.
- **Đề 0.7 nhận giọng tự động mới khi mở.** Không gì bị đánh dấu cũ và bản ghi
  cũ vẫn phát được, nhưng render lại sẽ dùng giọng vùng miền mới.
- **Giọng thiết kế gắn với project Google của API key.** Đổi sang key của
  project khác thì giọng đó không dùng được (app báo rõ khi bắt đầu ghi âm).
  Chỉ tạo và xoá được khi app nghe trên 127.0.0.1 hoặc ::1, nên không làm được
  trong Docker hay trên server mở cho máy khác. Tối đa 200 giọng mỗi project;
  Google giữ một giọng một năm kể từ lần dùng cuối.
- **Đề lưu ở 0.8 đừng mở lại bằng 0.7.** Đề có người nói Irish, Scottish,
  South African hay Indian không mở được ở 0.7. Đề khác mở được, nhưng 0.7 bỏ
  mất giọng đã chọn và dấu "viết cho / ghi cho", in thẻ `<sigh>` ra
  transcript, và lần tự lưu kế tiếp ghi đè những thứ đó.
- **Expressive bật sẵn.** Muốn script như 0.7, không thẻ nào, thì bỏ chọn
  *Expressive delivery* trước khi sinh script.

### 📊 Con số biết nói

| Kiểm tra | Kết quả |
|---|---|
| `cargo fmt --check` app và launcher | sạch |
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba |
| `cargo test --features server --no-default-features` | **181/181**, 3 test chạy tay (0.7.1: 86; thêm 95 test: gán giọng, danh mục và `voices.json` v2, chia đoạn theo giọng, cache v2, thẻ giọng, transcript không thẻ, Voices API và Voice Design, đề 0.7.1 vẫn mở, suy ra "cũ") |
| Bản Windows 0.8.0 | `.exe` **9,3 MB** (9.335.808 byte, 0.7.1: 8.733.696); chỉ gọi DLL hệ thống của Windows, như 0.7.1 |
| `smoke.py` trên chính file `.exe` phát hành | ✅ đạt, kể cả `voices.json` version 2 lần đầu chạy, file 0.7 mặc định bị đổi tên, file 0.7 đã sửa được giữ nguyên, và đóng cửa sổ console; "không có key ở đâu" vẫn **không chạy được** trên máy build (key nằm trong môi trường Windows) |
| Giọng trên chính file `.exe` phát hành, thư mục cấu hình mới | 3 thẻ người nói có giọng tự động (*Digital Assistant 1*, *Sola*, *Authoritative Advisor 8*); *Listen* ghi một mẫu 17 giây, 1 request, **0,0054 USD**, phát ngay trong trang; nghe lần hai không gọi Google |
| Bản Linux 0.8.0 | `.AppImage` **13,2 MB** (13.183.480 byte, 0.7.1: 12.634.616), build trong container Ubuntu 22.04; fmt, check và 181 test chạy lại trong đó |
| `smoke.py` trên AppImage thật, Ubuntu 22.04 và 24.04 sạch | ✅ đạt cả hai, user `nobody`, kể cả `voices.json` 0.7 và **khởi động khi không có key ở đâu** |
| WASM release (chưa qua wasm-opt, vẫn crash trên Windows) | **4,17 MB** (0.7.1: 3,88 MB) |
| HSG Part 1, cùng đoạn 701 từ, ba người *Female, British*: số giọng gửi đi | 0.7.1: 1 (`Zephyr` cho A, B, C) → 0.8.0: **3** giọng `en-gb` khác nhau |
| Cùng đoạn đó, tai AI nghe | nữ, **Mỹ** → nữ, **Anh** |
| Cùng đoạn đó, lượt bị đổi thành giọng nam (F0 dưới 120 Hz) | **2/10 → 0** |
| Cùng đoạn đó, request / tiền ghi âm | 6 / 0,093 USD → 6 / 0,106 USD |
| Part 1 HSG mới sinh trong app (666 từ, Expressive bật, ba người *Female, British*) | 3 giọng khác nhau, 6 request TTS không cái nào chung giọng, F0 0 cờ, tai AI: 3 nữ, Anh (0,95); 9 request, **0,097 USD** (giá 2027: 0,194), 62 giây từ lúc bấm tới WAV 4:39 |
| Đề IELTS đầy đủ, Part 3 giọng nữ Ireland + nam Scotland | **0,364 USD** (giá 2027: **0,728**, vượt ngân sách 0,70), 33 request, bản ghi 30:18, cả quy trình 3 phút 6 giây; 7 giọng khác nhau cho 4 part và lời dẫn |
| Trong đó bản ghi âm | 0,322 USD, 19 request (13 đoạn của các part, 6 lời dẫn; 1 lần thử lại vì Google báo bận) |
| Part 3 qua tai AI | nữ Ireland và nam Scotland (0,95); `<sigh>`, `<chuckle>` được diễn, không bị đọc ra |
| DOCX của đề | không có `&lt;`, `\|` hay `[` nào |
| Render lại đề không đổi gì | 0 request, 19/19 đoạn dùng lại, **0 USD**, 8 giây |
| *New take of this part* cho Part 1 | 3 request, 16 đoạn dùng lại, 0,052 USD (giá 2027: 0,104) |
| *Listen* lần đầu / lần sau | khoảng 0,005 USD, 8 giây / **0 USD**, 0,7 giây |
| Voice Design: tạo một giọng | khoảng 0,009 USD (ước tính theo giá TTS), 18 giây; 80 giây khi Google báo bận |
| Tiền Gemini tốn cho 0.8.0 | khoảng 1,3 USD thăm dò và tuyển giọng (`docs/voices.md`), 0,025 USD thử trong app, 0,546 USD kiểm thử đầu-cuối, 0,005 USD nghe thử trên file `.exe` phát hành: **khoảng 1,9 USD** (chi tiết trong `docs/portable-verification-v0.8.0.md`) |

### Thêm

- `src/domain/voice.rs`, `src/domain/speech.rs`, `src/application/voices.rs`,
  `src/infrastructure/tts/default_voices.json`,
  `src/infrastructure/tts/samples.rs`, `src/infrastructure/tts/designed.rs`,
  `src/ui/components/voices.rs`, `tools/voice_lab.py`, `docs/voices.md`.
- Route `GET /voice-sample/{voice_id}`; bảng `designed_voices` trong `jobs.db`.
- Phiên bản app và launcher portable: 0.8.0. Không thêm dependency nào.

### Biết rồi, để bản sau

- **Theo giá 2027, một đề IELTS vượt ngân sách**: 0,728 USD so với 0,70 (mức
  chất lượng trong `docs/project_scope.md`). Một phần vì mỗi giọng thư viện
  tính thêm audio tham chiếu trong mọi request, một phần vì bản ghi dài hơn.
  Hôm nay vẫn là 0,364 USD.
- Các giọng chỉ dựa trên danh mục (Canada, Nam Phi, một giọng nam Úc, hai giọng
  nữ New Zealand, một giọng Ireland mỗi giới) chờ PO nghe mù bảng tuyển giọng.
- Giọng nữ Ireland `en-ie-concierge-5` khá trầm (138–147 Hz): báo cáo F0 gắn
  cờ "giáp ranh", không phải cờ giọng nam; tai AI vẫn nghe là nữ.
- Một part có giọng thiết kế tốn nhiều request hơn (mỗi lượt một request) và
  Google chưa công bố giá Voice Design, nên chi phí tạo giọng là ước tính.
- Part 1 của đề IELTS kiểm thử còn 3 issue của validator, đều về câu hỏi chứ
  không về giọng: mã bưu chính *BR6 9TY* và số điện thoại *07700 900352* bị
  tính là 2 từ so với *ONE WORD AND/OR A NUMBER* (có lẽ nên coi là một số),
  và đáp án *30.50* không có nguyên văn trong script (script nói *thirty
  pounds and fifty pence*).
- `gemini-3.8-flash-lite-tts` nhận giọng thư viện, nhưng cùng một giọng nữ cao
  hơn 20–24 % so với Flash TTS; chưa ai nghe trọn một đề trên lite.
- Voice Replication (giọng làm từ bản ghi người thật) không làm trong bản này.

## [0.7.1] – 2026-10-05 — 🔑 "Key hỏng thì nói thẳng, và cho thay ngay trên trang."

Ở 0.7.0, một key đã thu hồi hay gõ sai trong biến môi trường Windows là đủ để
mọi bước báo một câu khó hiểu, trong khi ô nhập key trên trang lại khoá vì
"đã có key". **Từ 0.7.1, app nói key hỏng nằm ở đâu, và trên máy của chính
giáo viên thì cho dán key khác ngay trên trang, không cần khởi động lại.**
Không có gì thay đổi khi key vẫn chạy.

### Thay đổi

- **Key bị Google từ chối thì nói rõ, và cho thay ngay trên trang.** Trước
  đây, key sai trong biến môi trường hay `.env` hiện ra thành câu
  *The AI service rejected the request (400): API key not valid…* (lộ mã HTTP,
  không nói key nằm đâu), ô nhập key bị khoá vì "đã có key", và chỉ còn cách
  sửa rồi khởi động lại. Giờ lỗi là *Google rejected the Gemini API key from
  the Windows environment…*, đến từ mọi bước (topic, script, câu hỏi, ghi âm).
  Trong vòng 5 giây, đầu trang hiện hộp *Google rejected the Gemini API key*;
  trên app chạy ở 127.0.0.1 hoặc ::1, hộp này cho dán key khác (vẫn kiểm tra
  miễn phí với Google trước). Key mới thay key hỏng trong bộ nhớ đến lần khởi
  động lại. *Remember* chỉ hiện khi ghi vào `.env` thật sự có tác dụng: không
  hiện nếu key hỏng nằm trong biến môi trường, vì biến môi trường luôn thắng
  `.env`. Server mở cho máy khác thì vẫn không nhận key từ trình duyệt.
- Lỗi của Google bọc trong mảng JSON (`[{"error": …}]`, kiểu Interactions API
  trả cho lỗi key) giờ được đọc đúng câu thông báo thay vì in nguyên body.

### 🧰 Bên trong

- `error_of` nhận ra lỗi key: 401 luôn là lỗi key; 400 và 403 chỉ khi Google
  nói về key (`API_KEY_INVALID`, *API key not valid*, *Please use API Key*),
  vì hai mã này còn dùng cho request sai hay model bị chặn. Body thật lấy từ
  hai lần gọi thử miễn phí (key bịa, không key) nằm trong unit test.
- `GeminiClient` đổi lỗi key thành `LlmError::ActiveKeyRejected(nguồn)` và
  báo cho `secrets`, nơi giữ (chỉ trong RAM) key bị từ chối gần nhất; Google
  nhận lại key đó thì dấu tự xoá. Không thử lại, không tự chuyển sang nguồn
  key khác.
- `KeyStatus` thêm `rejected` và `can_remember`; `entry_refusal` nhận thêm
  `rejected`. `KeySetup` hỏi `api_key_status` mỗi 5 giây (server trả lời từ
  bộ nhớ, không gọi Google), nên lỗi key ở bất kỳ bước nào cũng làm hộp hiện
  ra mà không phải sửa từng chỗ báo lỗi trong các view.

### 📊 Con số biết nói

| Kiểm tra | Kết quả |
|---|---|
| `cargo fmt --check` app và launcher | sạch |
| `cargo check` web / server / wasm32 (`--locked`) | sạch, **0 warning** cả ba |
| `cargo test --features server --no-default-features` | **86/86**, 2 test chạy tay (0.7.0: 84; thêm 2 test: body lỗi key thật của Google, khi nào *Remember* có tác dụng) |
| Bản Windows 0.7.1 | `.exe` **8,7 MB** (8.733.696 byte, 0.7.0: 8.732.672); chỉ gọi DLL hệ thống của Windows, như 0.7.0 |
| `smoke.py` trên chính file `.exe` phát hành | ✅ đạt, kể cả đóng cửa sổ console; "không có key ở đâu" vẫn **không chạy được** trên máy build (key nằm trong môi trường Windows) |
| Luồng key hỏng trên chính file `.exe` phát hành, key bịa trong biến môi trường | lỗi nói *from the server's environment*; hộp hiện, ô nhập che ký tự, không có *Remember* |
| Bản Linux 0.7.1 | `.AppImage` **12,6 MB** (12.634.616 byte, 0.7.0: 12.618.232), build trong container Ubuntu 22.04; fmt, check và 86 test chạy lại trong đó |
| `smoke.py` trên AppImage thật, Ubuntu **22.04** và **24.04** sạch, user `nobody` | ✅ đạt cả hai, **kể cả khởi động khi không có key ở đâu** |
| WASM release (chưa qua wasm-opt, vẫn crash trên Windows) | **3,88 MB**, như 0.7.0 |
| Tiền Gemini tốn cho toàn bộ kiểm tra | **0 USD**: mọi request dùng key bịa hoặc không key, Google từ chối miễn phí |

### Biết rồi, để bản sau

- Các lỗi khác ngoài lỗi key vẫn hiện mã HTTP, ví dụ *rejected the request
  (400)*.
- Chưa thử thay key hỏng bằng một key thật trên trình duyệt; đã thử với key
  bịa trong biến môi trường (hộp hiện, không có *Remember*, key bịa thứ hai bị
  từ chối) và với key thật trong môi trường Windows (hộp không hiện).

## [0.7.0] – 2026-09-28 — 💸 "Một đề IELTS dưới 0,70 USD, kể cả khi Google tăng giá."

Trước bản này, không ai biết một đề tốn bao nhiêu tiền Gemini: app không đọc
con số nào Google trả về, và giọng đọc chạy trên `gemini-2.5-pro-preview-tts`,
một bản preview đã vào danh sách ngừng hỗ trợ, giá 20 USD cho mỗi triệu token
audio. **Từ 0.7.0, chữ chạy trên Gemini 3.8 Flash, giọng trên Gemini 3.8 Flash
TTS, mọi request đi qua Interactions API, và từng token, từng xu của mỗi đề
được ghi sổ.** Đo thật: một đề IELTS đầy đủ (4 topic, 4 script, 6 khối câu
hỏi, bản ghi 29 phút) tốn **0,308 USD** hôm nay và **0,616 USD** theo giá Google
công bố từ 01/01/2027, dưới mức 0,70 USD. Key API giờ lấy từ biến môi trường
Windows trước, rồi `.env`; không có thì hỏi ngay trên trang.

### ✨ Điểm nhấn

- **Biết đề này tốn bao nhiêu, ngay trên trang.** Dòng *Gemini spend for this
  exam: $0.308 of $0.700 (topics $0.001, scripts $0.012, questions $0.026,
  recording $0.269)* nằm dưới trạng thái lưu, cập nhật sau mỗi bước; di chuột
  vào để xem số request, số token vào, ra, thinking. Vượt `EXAM_BUDGET_USD`
  (mặc định 0,70) thì hiện cảnh báo, **không chặn gì**. Khung Saved exams hiện
  tổng 24 giờ và 30 ngày của cả server, gồm cả trang từng phần.
- **Tiền đã trả là được ghi, kể cả khi hỏng.** Mỗi bước chạy (topic, script,
  khối câu hỏi, job ghi âm) ghi một hàng vào sổ `usage` trong `jobs.db`, dù
  thành công, lỗi hay bị lần chạy mới thay thế. Mỗi request tính theo đúng
  biểu giá lúc gọi: giá khuyến mãi của 3.8 tới 31/12/2026, giá niêm yết (gấp
  đôi) từ 01/01/2027. Xoá đề không xoá sổ.
- **Render lại đề không đổi gì: 0 đồng, vài giây.** Mỗi đoạn giọng đọc được
  giữ lại theo dấu vân tay của (model, giọng, lời, cách đọc). Trước đây mỗi
  lần bấm *Render exam audio* là trả lại trọn khoảng 0,27 USD và chờ vài phút;
  giờ đề không đổi thì 20/20 đoạn dùng lại, sửa một phần thì chỉ trả tiền phần
  đó, lời dẫn của đề chỉ trả một lần. `SPEECH_CACHE_HOURS` (mặc định 72, `0` là
  tắt) quyết định giữ bao lâu kể từ lần dùng cuối.
- **Thinking `low` mặc định, phần chữ rẻ đi khoảng 80 %.** Ở `low`, 14 request
  chữ của một đề không tốn token thinking nào: 0,039 USD thay vì 0,19 USD ở
  `medium`. Validator vẫn soi như cũ (đề đo ở `low` có 3 lỗi giới hạn từ ở
  phần 4, đề `medium` cũng có lỗi cùng loại). Muốn nghĩ kỹ hơn thì đặt
  `GEMINI_THINKING_LEVEL=medium` hoặc `high` trong `.env`.
- **Key API: môi trường Windows → `.env` → trình duyệt.** Key đặt bằng `setx`
  hay hộp thoại *Environment Variables* được đọc thẳng từ registry (của user
  rồi của máy), nên terminal hay IDE mở từ trước vẫn thấy. Không có key ở đâu,
  app vẫn khởi động và mọi trang hiện ô dán key dưới một **cảnh báo bảo mật
  nghiêm túc**: key đi qua HTTP thường, app không có đăng nhập, *Remember* ghi
  key không mã hoá vào `.env`. Ô nhập chỉ nhận key khi app nghe trên
  127.0.0.1 hoặc ::1, không bao giờ ghi đè key của môi trường hay `.env`, và
  hỏi Google (miễn phí) xem key có dùng được không trước khi giữ. Key không
  bao giờ quay về trình duyệt hay vào log; console chỉ nói key lấy từ đâu.
- **Google không giữ bản sao nào.** Mọi request gửi kèm `"store": false`; mặc
  định Interactions API lưu mỗi lần gọi 55 ngày.

### 🧰 Bên trong

- `GeminiClient` viết lại cho `POST /v1beta/interactions`: body snake_case,
  model ghim cứng `gemini-3.8-flash` và `gemini-3.8-flash-tts`, đọc bước
  `model_output` cuối (bỏ bước `thought`). `status: incomplete` (hết
  `max_output_tokens`, giờ chặn ở 8.192), `failed` và mã chặn nội dung
  (`safety`, `recitation`…) thành câu lỗi dễ đọc. Thử lại thêm cả 504. Bỏ
  đường vòng `responseMimeType` của API cũ.
- TTS 3.8 đọc **nguyên văn**: cách đọc nằm trong `speech_metadata.style`,
  người nói trong `speech_metadata.speaker` (`SpeakerA`, tức nhãn bỏ dấu cách);
  văn bản chỉ còn đúng lời thoại. Script được cắt thành đoạn tối đa 200 từ và
  2 người nói (bài giảng dài cắt ở cuối câu), nối bằng 350 ms im lặng. Phần 1
  HSG ba giọng giờ là vài đoạn hai giọng thay vì đọc từng lượt một. App xin
  PCM thô 24 kHz; WAV trả về vẫn đọc được.
- Bộ đếm usage dùng chung giữa các bản sao của client, nên các phần chạy song
  song trong một job ghi âm cộng vào một tổng; job ghi âm ghi sổ cả khi thất
  bại. Mọi server function gọi Gemini nhận thêm `exam: Option<Uuid>`; trang
  từng phần truyền `None`.
- Test sống `live_probe` (`#[ignore]`, khoảng 0,01 USD): 1 text, 1 JSON, 2 TTS,
  in token, độ trễ và số token audio mỗi giây.

### 🕵️ Hậu trường: những bug bị tóm trước khi tới tay giáo viên

- **Câu dẫn cho giọng đọc sẽ bị đọc thành tiếng.** Tài liệu của 3.8 TTS nói
  rõ văn bản được đọc nguyên văn, nên câu cũ *"Read the following
  listening-exam script aloud…"* sẽ vang lên ở đầu mỗi phần. Đã chuyển sang
  `speech_metadata` rồi kiểm bằng cách cho Gemini chép lại audio: đúng từng
  chữ, không có câu dẫn hay nhãn người nói, hai giọng luân phiên đúng.
- **`"shared_options": null` làm hỏng 2/6 khối câu hỏi.** Lần đo đầu, 3.8 Flash
  trả `null` thay vì bỏ trống danh sách lựa chọn ở câu trắc nghiệm phần 2 và
  3; hai khối đó đã tính tiền mà không dùng được. Giờ `null` trong
  `shared_options`, `options` và `evidence` được đọc như rỗng, có test giữ
  đúng dạng payload đã gặp.
- **Âm thanh tính 32 token mỗi giây, không phải 25 như trang giá.** Dự toán
  ban đầu thấp hơn thực tế 28 %. Probe đo được 32,0 và 32,1; ngân sách, bảng
  chi phí và phần dự phòng khi thiếu số liệu đều tính lại theo số đo.
- **Mỗi đoạn 250 từ mất khoảng 40 giây**, sát ngưỡng một phút mà request thường
  bị đóng. Đoạn giờ tối đa 200 từ, khoảng 30 giây.
- **Ở `medium`, một đề sẽ vượt ngân sách từ 2027** (0,961 USD). Đó là lý do
  `low` là mặc định.

### 📊 Con số biết nói

| Kiểm tra | Kết quả |
|---|---|
| `cargo fmt --check` app và launcher | sạch |
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba |
| `cargo test --features server --no-default-features` | **84/84**, 2 test chạy tay (0.6.0: 53; thêm 31 test: thứ tự key, ghi `.env`, chặn key từ trình duyệt, body Interactions, đọc usage và giá, chia đoạn, cache, sổ usage, `null` options) |
| Bản Windows 0.7.0 | `.exe` **8,7 MB** (0.6.0: 8,5 MB); chỉ gọi DLL hệ thống của Windows |
| `smoke.py` trên chính file `.exe` phát hành | ✅ đạt, kể cả đóng cửa sổ console; trường hợp "không có key ở đâu" **không chạy được** trên máy build (xem dưới) |
| Bản Linux 0.7.0 | `.AppImage` **12,6 MB** (0.6.0: 12,5 MB), build trong container Ubuntu 22.04; fmt, check và 84 test chạy lại trong đó |
| `smoke.py` trên AppImage thật, Ubuntu **22.04** và **24.04** sạch, user `nobody` | ✅ đạt, **kể cả khởi động khi không có key ở đâu**: server chạy, `/exam` trả 200 |
| WASM release (chưa qua wasm-opt, vẫn crash trên Windows như 0.5.0) | 3,79 MB → **3,88 MB** |
| Probe sống | cả 4 dạng request được chấp nhận; audio **32 token/giây**; TTS nhanh khoảng 2,5 lần thời gian thực |
| Đề IELTS đầy đủ, thinking `medium` | 0,480 USD (giá 2027: 0,961, vượt ngân sách) |
| Đề IELTS đầy đủ, thinking `low` | **0,308 USD** (giá 2027: **0,616**), 34 request, bản ghi 29:10 |
| Trong đó bản ghi âm | 0,269 USD cho 29.728 token audio, gần 90 % chi phí |
| Render lại đề không đổi gì | 0 request, 20/20 đoạn dùng lại, **0 USD** |
| Server không có key trong process nhưng có trong registry | console báo *from the Windows environment* |
| Tiền Gemini tốn cho toàn bộ kiểm tra | khoảng **0,80 USD** |

### Thêm

- `src/domain/usage.rs`, `src/application/settings.rs`,
  `src/application/usage.rs`, `src/infrastructure/secrets.rs`,
  `src/infrastructure/usage.rs`, `src/infrastructure/llm/pricing.rs`,
  `src/infrastructure/tts/cache.rs`, `src/ui/components/key_setup.rs`,
  `docs/portable-verification-v0.7.0.md`.
- Biến `GEMINI_THINKING_LEVEL`, `EXAM_BUDGET_USD`, `SPEECH_CACHE_HOURS`
  (`.env.example`, template portable, README).
- Dependency `sha2` 0.10 (server) và `winreg` 0.55 (chỉ Windows).

### Thay đổi

- Mặc định `GEMINI_TEXT_MODEL=gemini-3.8-flash` (thay alias
  `gemini-flash-latest`), `GEMINI_TTS_MODEL=gemini-3.8-flash-tts`.
- Rate limit riêng cho việc nhập key (5 lần/phút).
- `packaging/smoke.py` và `packaging/linux/check-clean.sh` kiểm tra cách khởi
  động mới khi thiếu key.
- Phiên bản app và launcher portable: 0.7.0.

### ⚠️ Thay đổi không tương thích

- **Model TTS cũ không còn chạy.** Request giờ theo định dạng của TTS thế hệ
  3.8; ai đã đặt `GEMINI_TTS_MODEL=gemini-2.5-…` hay `gemini-3.1-…` trong `.env`
  phải xoá dòng đó hoặc đổi sang `gemini-3.8-flash-tts` /
  `gemini-3.8-flash-lite-tts`.
- **Thiếu key không còn làm app thoát.** App khởi động và hỏi trên trang; script
  nào trông vào "thoát mã 1 khi thiếu key" phải sửa (smoke test đã sửa).
- **Biến môi trường Windows thắng `.env`.** Máy có sẵn một `GEMINI_API_KEY` cũ
  trong môi trường Windows sẽ dùng key đó thay cho key trong `.env`; console
  nói rõ key lấy từ đâu.
- Model nằm ngoài bảng giá (ví dụ một alias) vẫn chạy, nhưng request của nó ghi
  là *chưa có giá* và số tiền hiện dạng `$0.012+?`.

### Biết rồi, để bản sau

- **Ô nhập key chưa được ai nhìn thấy trong trình duyệt.** Trên Windows, máy
  build có `GEMINI_API_KEY` trong môi trường nên `smoke.py` in *NOT TESTED*;
  trên Linux smoke test xác nhận server khởi động không cần key, nhưng không
  mở trình duyệt. Các luật chặn có unit test.
- Chưa test mount FUSE thật của AppImage (container không có `/dev/fuse`).
- Giá 2027 chỉ còn dư khoảng 0,08 USD mỗi đề và bản ghi âm chiếm gần 90 % chi
  phí. `gemini-3.8-flash-lite-tts` rẻ hơn một phần ba nhưng chưa ai nghe thử.
- Giá nằm cứng trong `src/infrastructure/llm/pricing.rs`: Google đổi giá thì
  phải sửa code.
- Cache giọng đọc chỉ dọn theo thời gian, không giới hạn dung lượng: một đề
  IELTS khoảng 45 MB.
- Chưa ai nghe chỗ nối giữa các đoạn trong một bản ghi đầy đủ.
- Trang từng phần chưa có dòng chi phí riêng; chi phí của nó chỉ hiện trong
  tổng của cả server.

## [0.6.0] – 2026-09-23 — 💾 "Đóng tab, mai mở lại vẫn còn."

Ba việc giáo viên hay vấp nhất sau khi có bản portable: đóng trình duyệt là mất
đề, bản ghi âm biến mất sau một ngày, và chỉ xuất được Markdown. **Từ 0.6.0,
đề ở trang "Whole exam" được lưu ngay trên máy chạy app, bản ghi âm của đề đã
lưu không bao giờ bị dọn, và cả hai trang xuất được file Word đúng dáng giấy
thi.** Không cần cài thêm gì; chép cả thư mục portable sang máy khác thì đề và
audio đi theo.

### ✨ Điểm nhấn

- **Đề tự lưu, không cần nhớ bấm.** Có script đầu tiên là app bắt đầu tự lưu:
  sau mỗi bước sinh xong (script, câu hỏi, ghi âm), một giây sau khi sửa tiêu
  đề, chủ đề hay topic, và khi bấm nút **Save**. Dòng trạng thái nói rõ
  *Saving... / Saved at 18:37 / Unsaved changes / Save failed*. Lưu chạy đơn
  luồng: đang lưu mà có thay đổi mới thì xếp hàng, xong là lưu tiếp, không bao
  giờ ghi chồng bản cũ lên bản mới.
- **Danh sách "Saved exams" ngay trên trang.** Tiêu đề, định dạng, tiến độ
  (script x/4, câu hỏi y/4), trạng thái ghi âm, giờ cập nhật. **Open** khôi
  phục đúng những gì đã thấy: topic từng phần, issue của validator (tính lại
  bằng đúng bộ kiểm tra thuần, không lưu), và bản ghi âm. Nếu job ghi âm còn
  đang chạy lúc đóng tab, mở lại là app poll tiếp và hiện player khi xong.
  **Delete** hỏi lại lần hai; xoá đề đang mở thì trang về đề mới, không có
  hàng nào "sống lại" vì auto-save.
- **Audio của đề đã lưu giữ mãi.** Job ghi âm mà một đề đã lưu trỏ tới bị bỏ
  qua khi dọn dẹp, chỉ xoá khi xoá đề (và chỉ khi không đề nào khác dùng
  chung). Audio lẻ (trang từng phần, đề chưa lưu) dọn theo biến mới
  `AUDIO_RETENTION_HOURS`: mặc định 24, đặt `0` là không bao giờ dọn (task dọn
  không được tạo). Giá trị sai bị chặn ngay lúc khởi động, nêu đúng tên biến.
- **Chuyển thư mục portable không mất audio.** Trước đây hàng job lưu đường
  dẫn tuyệt đối của WAV, nên đổi ổ đĩa hay chép sang máy khác là `/audio/…`
  trả 404. Giờ hàng job chỉ lưu tên file; mọi nơi đọc đều ghép với `DATA_DIR`
  hiện tại. Hàng cũ ghi đường dẫn tuyệt đối (Windows lẫn Linux) vẫn đọc được.
- **Xuất Word (DOCX) ở cả hai trang.** Bố cục theo đề HSG: tiêu đề, dòng
  định dạng, khối *Họ và tên / Số báo danh / Số phách / Điểm* để trống, mỗi
  task có rubric in đậm, lựa chọn, câu hỏi, rồi **bảng ô đáp án đánh số, năm ô
  một hàng**; short answer có dòng kẻ dưới mỗi câu; summary/note in nguyên
  chỗ trống `(n)______`. Đáp án và transcript nằm ở trang riêng. Times New
  Roman 13. File được dựng ngay trong trình duyệt (docx-rs thuần Rust, không
  kéo theo thư viện ảnh), không tốn một request nào lên server.
- **Markdown và DOCX chỉ dựng khi bấm.** Trước đây chuỗi Markdown được dựng
  lại ở mỗi lần re-render, kể cả khi đang poll tiến độ. Giờ cả hai chỉ chạy
  trong `onclick`.

### 🧰 Bên trong

- Bảng `exams` nằm chung `jobs.db`: JSON của `SavedExam` (đề + topic từng
  phần + job ghi âm + cờ stale) cộng các cột tóm tắt để liệt kê mà không phải
  parse JSON. Bốn server function: `save_exam`, `list_exams`, `load_exam`,
  `delete_exam`; body giới hạn 2 MB, tiêu đề 200 ký tự, chủ đề 2.000 ký tự.
  `load_exam` tra lại bảng job để trả `AudioTrack` mới nhất.
- Xoá đề chạy trong một transaction: xoá hàng đề, rồi xoá job và file WAV nếu
  job đã xong và không đề nào khác tham chiếu; job còn chạy được để lại cho
  retention dọn sau.
- `export/docx.rs` có `answer_layout` match **toàn bộ** `TaskKind`, nên thêm
  loại câu hỏi mới mà quên chỗ ghi đáp án là không biên dịch được (quy tắc
  "compiler lists every place" giờ đúng cả với export).
- Giờ hiển thị theo múi giờ trình duyệt (`js-sys Date`), server render dùng
  UTC dự phòng.

### 📊 Con số biết nói

| Kiểm tra | Kết quả |
|---|---|
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba |
| `cargo test --features server --no-default-features` | **53/53** (0.5.0: 42, thêm 11 test: retention, đường dẫn WAV, store đề, ghim/xoá audio, DOCX, đồng hồ) |
| Trên trình duyệt thật (`dx serve`, key giả) | lưu tay, tự lưu sau 1 s, New exam, Open, Delete hai lần bấm: ✅ |
| Khôi phục audio từ hàng job có đường dẫn tuyệt đối của máy khác | `/audio/fixture` vẫn trả 206 + Content-Range, tải đủ 144.044 byte |
| Mở đề khi job ghi âm còn chạy, rồi job xong | popup tiến độ → player xuất hiện sau vòng poll, đề tự lưu lại |
| DOCX tải từ wasm | 68.699 byte, đúng từng byte với bản sinh trên server; Word mở được, xuất PDF 6 trang |
| `AUDIO_RETENTION_HOURS=abc` | server thoát mã 1, nêu tên biến |
| WASM release (chưa qua wasm-opt, lỗi crash trên Windows như 0.5.0) | 2,67 MB → **3,79 MB** (+1,1 MB vì docx-rs) |
| Tiền Gemini tốn cho toàn bộ kiểm tra | **0 đồng** |

### Thêm

- `src/application/exams.rs`, `src/infrastructure/exams.rs`,
  `src/export/docx.rs`, `src/ui/components/exam_library.rs`, `src/ui/clock.rs`.
- Biến `AUDIO_RETENTION_HOURS` (`.env.example`, template portable, README).
- Dependency `docx-rs` 0.4.22 (`default-features = false`).

### Thay đổi

- Hàng `jobs.output_path` mới chỉ chứa tên file WAV; đọc qua
  `JobRecord::output_file`.
- Dọn dẹp bỏ qua job được đề đã lưu tham chiếu; `ensure_cleanup_running` đọc
  cấu hình thay vì hằng số 24 giờ.
- Panel "Paper, key and transcripts" có hai nút DOCX/Markdown; trang từng
  phần cũng vậy.
- Phiên bản app và launcher portable: 0.6.0.

### Biết rồi, để bản sau

- Trang từng phần (`/`) chưa lưu; trạng thái của nó không phải là một `Exam`.
- Hai tab cùng mở một đề: bản ghi sau thắng.
- Xoá đề khi bản ghi âm còn đang render: job bị bỏ ghim và chờ retention dọn;
  với `AUDIO_RETENTION_HOURS=0` thì hàng và file ở lại tới khi xoá tay.
- Chưa có đăng nhập: ai vào được server là thấy mọi đề đã lưu (roadmap mục 2).
- Bản Windows 0.6.0 (`.exe` 8,5 MB) đã build và qua `packaging/smoke.py` trên
  chính file phát hành. AppImage Linux 0.6.0 chưa build; bản 0.5.0 là bản Linux
  mới nhất.

## [0.5.0] – 2026-09-23 — 🚀 "Một file. Bấm đúp. Chạy."

Trước bản này, muốn dùng được app phải có Rust, Dioxus CLI hoặc Docker, tức là
một lập trình viên ngồi cạnh. **Từ 0.5.0 thì không cần nữa.** Giáo viên chỉ
cần **một file duy nhất**: `.exe` 7,4 MB cho Windows 10/11 hoặc `.AppImage`
11,4 MB cho Linux. Bấm đúp: server khởi động, trình duyệt tự mở, ra đề. Không
cài đặt, không cần quyền admin, không cài thêm phần mềm nào. Cấu hình và dữ
liệu nằm ngay cạnh file chạy; chép cả thư mục sang máy khác là dùng tiếp.

### ✨ Điểm nhấn

- **Hướng dẫn cài đặt gói gọn trong một câu.** Lần đầu bấm đúp, app tự tạo
  `.env` và `voices.json` cạnh file chạy, rồi chỉ đích danh dòng cần sửa:
  *"Edit .env, replace your_api_key_here with your key, then restart."* Điền
  key, bấm lại là trình duyệt mở `http://127.0.0.1:8080`.
- **Lỗi được báo rõ, không crash.** Dotenv sai cú pháp hay sai mã hoá, thiếu key,
  model/IP/PORT/RUST_LOG vớ vẩn, `voices.json` hỏng hoặc có tên giọng rỗng,
  file nhạc không phải WAV 24 kHz, thư mục data/log không ghi được, database
  chỉ đọc, cổng 8080 đã có người chiếm: **mỗi lỗi một câu, chỉ đúng file hoặc
  biến cần sửa, thoát với mã 1.** Không stack trace, không panic, và không
  bao giờ lộ nội dung `.env` hay giá trị key ra màn hình.
- **Không bao giờ ghi đè file của người dùng.** Template được tạo bằng
  `create_new` (độc quyền, kể cả khi hai lần chạy tranh nhau). File thiếu thì
  tạo lại; file có sẵn, kể cả file hỏng, được giữ nguyên từng byte để người
  dùng tự sửa.
- **Double-click cũng không bị mất lỗi.** Khi console tự mở rồi tự đóng, lỗi
  khởi động vẫn nằm trên màn hình cho tới khi nhấn Enter. Chạy từ terminal
  có sẵn hoặc với `--non-interactive` thì thoát ngay, không chờ.
- **Tắt kiểu nào cũng sạch.** Ctrl+C, Ctrl+Break hay bấm nút X của cửa sổ đều
  dừng server và trả cổng; trên Windows thư mục tạm luôn được dọn. Mở trình
  duyệt thất bại thì URL vẫn in ra, server vẫn chạy.
- **Mang đi đâu cũng chạy.** Đường dẫn có dấu cách và Unicode (`résumé`,
  `ư`), chạy từ thư mục khác, chuyển cả thư mục app sang chỗ mới: đều đã test.
  Đường dẫn tương đối trong `.env` luôn tính từ chỗ đặt file chạy, không phụ
  thuộc thư mục hiện hành.

### 🧰 Bên trong hai gói

- **Windows:** một launcher Rust nhỏ, console subsystem, CRT liên kết tĩnh,
  **chỉ gọi DLL hệ thống của Windows**. Bên trong chứa trọn `server.exe` và
  `public/` cùng phiên bản; khi chạy thì giải nén vào thư mục tạm riêng, gọi
  server với đúng thư mục gốc, trả lại mã thoát rồi dọn sạch.
- **Linux:** AppImage Type 2, chạy trên Ubuntu 22.04 trở lên (cần glibc từ
  2.34; Ubuntu 22.04 có 2.35). Mang theo libssl, libcrypto, libgcc_s, bộ CA
  dự phòng cho máy tối giản, icon, desktop entry và đầy đủ giấy phép. Không có
  FUSE thì dùng `APPIMAGE_EXTRACT_AND_RUN=1`.
- **Build lặp lại được:** `packaging/build-windows.ps1` build trên máy,
  `packaging/build-linux.ps1` build trong container Ubuntu 22.04 qua Podman.
  Rust 1.92.0, Dioxus CLI 0.7.9, lockfile và hash của appimagetool/runtime
  đều được ghim cố định. Script chỉ gửi vào builder một danh sách file cho
  phép, không bao giờ gửi `.env`, `.git` hay `data/`.

### 🕵️ Hậu trường: những bug bị tóm trước khi tới tay giáo viên

- **Mỗi lần tắt app bằng nút X bị mất 19,8 MB ổ đĩa.** Windows kết thúc
  launcher trước khi nó kịp dọn thư mục tạm. Giờ launcher giữ hạn chót của sự
  kiện close/logoff/shutdown cho tới khi dọn xong: 10/10 lần đóng, 0 byte sót.
  Nếu cửa sổ bị đóng ngay lúc đang giải nén, launcher không khởi động server
  nữa, nên không có server nào chạy ngầm giữ cổng 8080.
- **`voices.json` hỏng từng bị lặng lẽ bỏ qua**, giọng đọc tự quay về mặc định
  mà không ai biết. Giờ file được kiểm tra một lần lúc khởi động và báo đúng
  dòng, cột bị lỗi.
- **Database chỉ đọc từng chỉ lộ ra ở job đầu tiên.** Giờ lúc khởi động có
  một lần ghi thử rồi rollback, trước khi nhận request.
- **WAV bị cắt cụt** giờ bị từ chối gọn gàng thay vì có thể gây panic; có test
  thử cắt ở từng byte một.

### 📊 Con số biết nói

| Kiểm tra | Kết quả |
|---|---|
| `cargo check` web / server / wasm32 | sạch, **0 warning** cả ba |
| `cargo test --features server --no-default-features` | **42/42** (0.4.0: 28, thêm 14 test) |
| `smoke.py` trên file EXE thật, Windows 11 | ✅ đạt |
| `smoke.py` trên AppImage thật, Ubuntu **22.04** và **24.04** sạch, user `nobody` | ✅ đạt |
| Đóng cửa sổ console bằng nút X | 10/10 lần, 0 thư mục tạm sót lại |
| Double-click khi thiếu key | lỗi ở lại màn hình tới khi nhấn Enter, thoát mã 1 |
| Tự mở trình duyệt mặc định | ✅ Firefox mở và kết nối được |
| Nội dung gói | không có `.env`, key, bản ghi âm, database hay mã nguồn |
| Tiền Gemini tốn cho toàn bộ bộ test | **0 đồng** (key giả, fixture audio và SQLite cục bộ) |

Smoke test chạy trên chính file phát hành, trong đường dẫn có dấu cách và
Unicode. Nó kiểm tra lần chạy đầu, cấu hình hỏng, việc giữ file có sẵn, lỗi
quyền ghi data/log/database, cổng bị chiếm, `/` và `/exam`, JS/WASM/CSS, một
server function, tải WAV kèm HTTP Range, tắt êm, chuyển thư mục và
`--config-dir`. Biên bản đầy đủ nằm ở `docs/portable-verification-v0.5.0.md`.

### Thêm

- `src/infrastructure/startup.rs`: `--portable`, `--config-dir`, `--no-open`,
  `--non-interactive`; tự bind listener, mở trình duyệt sau khi khởi tạo xong,
  tắt êm.
- `tools/portable-launcher/`, `packaging/` (script build/test, Containerfile,
  AppRun, desktop entry, icon, giấy phép), `docs/portable.md`.

### Thay đổi

- Cấu hình và `voices.json` được kiểm tra một lần lúc khởi động, giữ trong bộ
  nhớ; sửa file thì khởi động lại.
- SQLite và log được khởi tạo trước khi nhận request; `JobStore::global` không
  còn tự mở database giữa chừng.
- Biến môi trường vẫn ghi đè giá trị trong file (Docker không phải đổi gì),
  nhưng file sai cú pháp luôn bị từ chối.
- `dx serve` vẫn hot reload như cũ; dev và Docker không tự mở trình duyệt.

### ⚠️ Thay đổi không tương thích

- Mọi chế độ server đều bắt buộc có `GEMINI_API_KEY` lúc khởi động. Key có
  hợp lệ với Google hay không vẫn chỉ được kiểm tra khi sinh đề.
- `.env` chỉ được đọc từ thư mục cấu hình đã chọn, không còn tìm ngược lên thư
  mục cha.

### Biết rồi, để bản sau

- Chưa lưu đề khi đóng trình duyệt; audio vẫn hết hạn sau 24 giờ.
- WASM chưa được `wasm-opt` nén (~2,7 MB, phục vụ từ localhost nên gần như
  không ảnh hưởng): bản binaryen mà dx tải về bị crash trên Windows.
- Chưa test mount FUSE thật hay mở trình duyệt trên desktop Linux, chưa test
  Windows 10. Chưa ký số, chưa có ARM64, chưa tự cập nhật.

## [0.4.0] – 2026-09-22 — "Trọn một đề, một file WAV"

Roadmap mục 1 đã xong: trang **`/exam`** nhận một chủ đề cho mỗi part, một
nút bấm cho ra **cả đề thi** (câu hỏi bốn part, đáp án, transcript) và **một
bản ghi âm hoàn chỉnh** theo `AudioProgram` (nhạc, hiệu lệnh, thông báo, 20 s
đọc đề, phát lại cho part phát hai lần, thời gian kiểm tra). Bốn script sinh
song song; rồi câu hỏi của từng part sinh song song với job audio duy nhất.
File WAV (~86 MB cho 30 phút) không còn đi qua server-fn dưới dạng JSON mà
được **stream qua `/audio/{job_id}`**, tua được, tải thẳng.

### Điểm nhấn

- **Một đề, một nút.** `ui/views/exam.rs` giữ `ExamState { exam: domain::Exam,
  work, audio, run }`; `domain::Exam` là nguồn sự thật, `render_exam` và
  `ExamAudioRequest` tiêu thụ trực tiếp. State nằm trong context của layout
  `Navbar` và pipeline chạy bằng `spawn_forever`, nên chuyển trang không làm
  rơi job 25 phút.
- **Route stream audio là handler axum thường, cố ý không phải server-fn.**
  dioxus-server bọc mọi server-fn và ép redirect 302 → Referer khi request
  chấp nhận `text/html`, đúng thứ thẻ `<a download>` gửi; `FileStream` lại
  gán `.wav` thành `text/html`. `infrastructure/jobs/serve.rs` dùng
  `tower_http::services::ServeFile`: `audio/wav`, `Accept-Ranges`, 206 cho
  `Range`. `main.rs` gắn nó qua `dioxus::serve(|| async { Ok(router(App)
  .route(AUDIO_ROUTE, get(serve_audio))) })`.
- **Job audio cả đề đọc hai part cùng lúc** (`Semaphore(2)` +
  `try_join_all`) thay vì tuần tự, và báo tiến độ 0,1 → 0,8 theo số part
  xong; UI hiện "reading part k of n" rồi "assembling…".
- **`validate_exam`** trong domain: part nào chưa có script, task nào còn
  thiếu, số câu có liên tục 1..=35/40 không. Nút tải luôn bật, nhưng đổi
  nhãn thành "Download draft (incomplete)" và liệt kê lý do phía trên.

### Thêm

- `src/ui/views/exam.rs` (`ExamView`, `ExamState`, `PartWork`, `AudioWork`,
  `Step`), route `/exam`, link "Whole exam" trên navbar.
- `src/infrastructure/jobs/serve.rs` (`serve_audio`), `AUDIO_ROUTE` và
  `audio_url` trong `application/audio.rs`.
- `JobView.track: Option<AudioTrack>`: `audio_job_status` dựng `AudioTrack`
  (container, 24 kHz, thời lượng từ kích thước file, `location` = job id)
  khi job xong. `AudioTrack` lần đầu có nơi khởi tạo.
- `wav::duration_ms_for_len`, `validate_exam`, 5 test mới (28 tổng).
- `src/ui/components/issue_list.rs` (dùng chung hai trang).
- Dependency `tower-http` (feature `fs`, phía server).

### Thay đổi

- `main.rs` dùng `dioxus::serve` với router tuỳ chỉnh (server) và
  `dioxus::launch` (browser); `ensure_cleanup_running` chạy từ lúc boot thay
  vì từ request đầu tiên.
- `AudioPlayerSection` nhận URL thay vì `Vec<u8>`: `<audio src>` và
  `<a download>` trỏ thẳng vào `/audio/{job_id}`; trang part cũng dùng đường
  này (WAV 14 MB của một part trước đây thành ~50 MB JSON đi qua server-fn).
- `ui/jobs.rs` thêm nhịp/trần cho job cả đề (5 s, tối đa 45 phút).

### Bỏ

- `audio_job_result` (trả `Vec<u8>` qua server-fn).

### Đã kiểm chứng

| Kiểm tra | Kết quả |
|---|---|
| `cargo check` (web) | sạch, 0 warning |
| `cargo check --target wasm32-unknown-unknown` | sạch |
| `cargo check --features server --no-default-features` | sạch, 0 warning |
| `cargo test --features server --no-default-features` | 28/28 |

### Còn phía trước

Lưu đề vào SQLite (để lấy lại bản ghi sau khi đóng tab); DOCX; MP3; xác
thực; sinh lại từng câu; chỉnh giọng từng part trên trang `/exam`.

## [0.3.0] – 2026-09-22 — "Một nút, trọn một part"

Trước đây giáo viên bấm ba lần cho một part: script, rồi câu hỏi, rồi audio;
transcript chỉ xuất hiện khi đã có câu hỏi. Bản này thêm **một nút sinh trọn
gói**: script trước, rồi câu hỏi và bản ghi âm chạy **song song**, transcript
tải được ngay khi có script. Toàn bộ điều phối nằm ở trình duyệt, nối đúng
các server-fn đã có; phía server không đổi một dòng.

### Điểm nhấn

- **Một lần bấm, năm sản phẩm.** "Generate script, questions and audio" gọi
  `generate_passage`, rồi `start_part_audio` (job TTS chạy nền ngay) và vòng
  `generate_task` cùng lúc bằng `futures_util::future::join`. Câu hỏi và TTS
  chỉ phụ thuộc vào `Passage` bất biến nên chạy song song là an toàn; bản
  ghi âm vốn là đường găng, câu hỏi xong trong lúc chờ nó.
- **Script có lỗi thì dừng.** Nếu validator trả issue mức Error (nhãn giọng
  lạ, chỗ trống trong script) pipeline dừng sau bước script và hiện lý do;
  cảnh báo (độ dài) thì đi tiếp. Cùng lỗi đó sẽ làm hỏng TTS và grounding.
- **Huỷ là huỷ thật ở phía trình duyệt.** `HomeState.run` tăng mỗi lần đặt
  lại kết quả hoặc huỷ; mọi kết quả về muộn của lần chạy cũ bị bỏ thay vì đè
  lên kết quả mới. Job TTS đã khởi động vẫn chạy trên server; id được giữ để
  "Check again" lấy về sau.

### Thêm

- `src/ui/jobs.rs`: `wait_for_job` poll `audio_job_status` theo nhịp và trần
  thời gian của từng loại job (part: 2 s, tối đa 15 phút; trước là 5 phút,
  không đủ cho part ba giọng đọc từng lượt).
- Nút "Download transcript (Markdown)" ngay dưới script.
- Nút "Check again" khi bản ghi âm chưa về (hết giờ chờ hoặc đã huỷ).
- Dependency `futures-util` (đã có sẵn trong lock qua Dioxus).

### Thay đổi

- Ba closure `handle_generate_*` trong `home.rs` thành ba hàm async dùng lại
  (`run_script`, `run_tasks`, `run_audio`); pipeline và các nút riêng cùng
  gọi chúng.
- Bốn popup tiến độ gộp thành một, nội dung theo trạng thái ("Writing
  questions (1 of 3) and recording the audio...").
- Nút "Generate script" thành "Script only", đứng cạnh nút sinh trọn gói.
- Đổi format hoặc part cũng vô hiệu hoá lần chạy đang dở.

### Đã kiểm chứng

| Kiểm tra | Kết quả |
|---|---|
| `cargo check` (web) | sạch, 0 warning |
| `cargo check --target wasm32-unknown-unknown` | sạch |
| `cargo check --features server --no-default-features` | sạch, 0 warning |
| `cargo test --features server --no-default-features` | 23/23 |

### Còn phía trước

Trang `/exam`: cả đề, bốn part song song, một bản ghi âm theo `AudioProgram`,
tải đề + đáp án + transcript trong một file.

## [0.2.0] – 2026-09-21 — "Từ máy đọc script IELTS thành máy ra đề nghe"

Bản này không phải một tính năng. Nó là một lần **lột xác toàn bộ**: 4.364 dòng
Rust được sắp lại thành bốn tầng, miền nghiệp vụ được mô hình hoá lại từ đầu,
và phạm vi sản phẩm đổi từ "sinh script + audio cho IELTS" sang **"sinh trọn
một đề thi nghe cho bất kỳ định dạng nào mô tả được bằng dữ liệu"**. Sinh ra
từ một buổi tối bị sếp dí đề HSG Quốc gia, kết thúc bằng một kiến trúc mà
người tiếp theo mở repo ra có thể đọc `docs/architecture.md` rồi làm việc
ngay.

### Điểm nhấn

- **Định dạng đề là dữ liệu, không phải code.** `ExamFormat` mô tả trọn một
  kỳ thi: từng part là loại băng nào (hội thoại, phỏng vấn, độc thoại, trích
  đoạn), phát mấy lần, dài bao nhiêu, giọng mặc định nào, và chuỗi task với
  dải câu hỏi. Hai preset đi kèm: **IELTS Listening** (40 câu) và **HSG Quốc
  gia – Listening** (35 câu, chép đúng từ đề chính thức 2025–2026: Part 1
  phỏng vấn 3 giọng phát 1 lần, Part 3–4 phát 2 lần, 2 phút kiểm tra). Thêm
  một định dạng mới là thêm một giá trị, không thêm một nhánh `match`.
- **Chín loại câu hỏi, một validator không nương tay.** T/F/NG, "ai nói",
  chọn 2/5 và 3/7, MCQ, trả lời ngắn, điền summary, điền note/form, hoàn
  thành câu, matching. Mọi đáp án điền từ **phải xuất hiện nguyên văn trong
  script** sau chuẩn hoá, đúng giới hạn từ, đúng luật số; mọi đáp án chữ cái
  phải nằm trong lựa chọn; chọn nhiều phải đủ đúng số chữ cái khác nhau; đánh
  số phải liền mạch. Kết quả sinh ra luôn là **draft kèm issues**, không bao
  giờ giấu lỗi để giáo viên tự dò.
- **Audio cả đề, đúng nghi thức phòng thi.** `AudioProgram` suy từ định
  dạng: nhạc mở, âm báo, lời dẫn từng part, nghỉ đọc đề, phát băng, phát lại
  nếu part đó phát hai lần, thông báo hết giờ, khoảng lặng kiểm tra, nhạc
  đóng. Ghép WAV, sinh tone, đọc/ghi RIFF **không cần một crate audio nào**.
- **Xử lý giới hạn thật của Gemini thay vì giả vờ không có.** TTS đa giọng
  của Gemini chỉ nhận 2 giọng và 8.192 token input mỗi request; phỏng vấn
  host + 2 khách hoặc script dài được tự động đọc theo lượt rồi ghép với
  khoảng nghỉ. API key đi qua header `x-goog-api-key`, không bao giờ nằm
  trong URL để lọt vào log.
- **Một client Gemini thay cho ba bản copy.** Cùng một chính sách retry
  (429/503/timeout, backoff luỹ thừa), JSON mode có fallback nếu server đổi
  field, lỗi trả về là câu tiếng người chứ không phải mã HTTP.

### Kiến trúc

Bốn tầng, phụ thuộc một chiều, được compiler bảo vệ:

```
ui → application → { domain, infrastructure }
infrastructure → domain
export → domain
```

- `src/domain/` — thuần Rust, không Dioxus/tokio/reqwest/sqlx, compile y hệt
  cho wasm và server, unit test bằng `cargo test` thường.
- `src/application/` — nơi **duy nhất** có `#[server]`. Tận dụng việc Dioxus
  0.7 tự cắt body server fn khỏi bundle web, bỏ hẳn pattern
  `#[cfg(feature = "server")]` lồng trong body của bản cũ.
- `src/infrastructure/` — chỉ build ở server: config, Gemini, prompt, TTS,
  WAV/chương trình audio, job SQLite, rate limit.
- `src/export/` — render Markdown giấy thi, đáp án, transcript.
- `src/ui/` — component và view Dioxus.

### Thêm

- Miền: `ExamFormat`, `PartSpec`, `TaskSpec`, `TaskKind`, `WordLimit`,
  `PlayCount`, `PassageKind`, `Passage`/`Line` (có parser chịu được markdown
  lạc vào), `Task`/`Item`/`Choice`/`Answer` (JSON gắn thẻ `kind/value` để mô
  hình ngôn ngữ trả về đúng hình dạng), `Exam`/`ExamPart` với `answer_key()`,
  `AudioProgram`/`AudioSegment`, `ValidationIssue` có mức độ.
- Command tự kiểm tra: `PassageRequest`, `TaskRequest`, `AudioRequest`,
  `ExamAudioRequest`.
- Server fn: `suggest_topic`, `generate_passage`, `generate_task`,
  `start_part_audio`, `start_exam_audio`, `audio_job_status`,
  `audio_job_result`.
- Prompt theo từng loại task, yêu cầu trích dẫn **evidence nguyên văn** cho
  mỗi câu để validator đối chiếu.
- `voices.json` có thêm giọng announcer; file được tạo với giá trị mặc định
  nếu thiếu.
- Job kind `exam_audio` render cả đề chạy nền; dọn dẹp mỗi giờ, giữ 24 h.
- 23 unit test cho domain, export, WAV, chương trình audio, client.
- Tài liệu viết lại toàn bộ: `docs/architecture.md` (sơ đồ, module map,
  pipeline, ràng buộc TTS, roadmap), `docs/domain_model.md`,
  `docs/ubiquitous_language.md` (có bảng thuật ngữ đã khai tử),
  `docs/project_scope.md`, `README.md`.
- Bảng đối chiếu tài liệu Google ngày 21/09/2026: tình trạng model, giới hạn
  token, giá, free tier, nhãn "Legacy" của `generateContent`.

### Thay đổi

- Giao diện chọn **định dạng** rồi **part**, hiển thị loại băng, số lần phát
  và danh sách task; nút sinh câu hỏi và tải "giấy thi + đáp án + transcript"
  dạng Markdown.
- `SpeakerConfig.name` đổi thành `label` ("Speaker A") để tách nhãn lượt nói
  khỏi tên nhân vật; thêm vai Host, Expert, Guest, Reporter, Narrator.
- Tên model tập trung tại `config.rs`: text `gemini-flash-latest` (alias cố
  ý không pin), TTS `gemini-2.5-pro-preview-tts`; override bằng biến môi
  trường.
- Bảng job SQLite đổi tên `jobs`, có cột `kind`.
- Dockerfile viết lại: `rust:1.92` (edition 2024 cần ≥ 1.85), `dioxus-cli
  0.7.9`, đường dẫn output `target/dx/vmq_mvp/release/web/{server,public}`
  đã xác minh bằng build thật. Bản cũ dùng `rust:1.80` và `dioxus-cli 0.6.1`
  cho crate Dioxus 0.7 nên **chưa từng build được**.
- `docker-compose.yml` bind `127.0.0.1:8080`, đọc `.env`; README nói thẳng
  phải đặt reverse proxy có TLS và xác thực phía trước.
- Agent brief trong `.github/agents` đổi tên và viết lại theo phạm vi mới.

### Bỏ

- `ListeningSection`, `Section1..4`, `GenerationRequest`, `ListeningScript`,
  `GenerationResult`, `GenerationFailure`.
- `src/services/*` (thay bằng `application/` + `infrastructure/`),
  `src/components/*` và `src/views/*` (chuyển vào `src/ui/`).
- Ba bản copy của vòng retry Gemini; API key trong query string.
- Luật "sản phẩm này không sinh câu hỏi" trong tài liệu. Sinh câu hỏi có đáp
  án chính là mục đích.

### Đã kiểm chứng

| Kiểm tra | Kết quả |
|---|---|
| `cargo check` (web) | sạch, 0 warning |
| `cargo check --features server --no-default-features` | sạch, 0 warning |
| `cargo test --features server --no-default-features` | 23/23 |
| `dx build --release` | server + `public/` đúng layout Dockerfile |

### Còn phía trước

Theo thứ tự trong `docs/architecture.md`: UI cấp đề gọi `start_exam_audio`
và tải cả đề; lưu đề vào SQLite; xuất DOCX đúng layout giấy thi; MP3 qua
`ffmpeg`; xác thực trước khi lên VPS; sinh lại từng câu với issues của
validator đưa ngược vào prompt.

## [0.1.0] – 2026-01

Bản MVP đầu tiên: sinh script IELTS Listening Section 1–4 bằng Gemini, đọc
thành WAV bằng Gemini TTS đa giọng, hàng đợi job SQLite, giao diện Dioxus
fullstack. Cố ý không sinh câu hỏi.
