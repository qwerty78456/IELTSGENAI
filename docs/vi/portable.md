# Đóng gói và Phát hành Portable

> 🌐 **Tiếng Việt** · [English](../en/portable.md)

Ứng dụng giữ nguyên kiến trúc Dioxus 0.7 fullstack gồm trình duyệt + server. Lớp đóng gói chỉ bổ sung một trình khởi chạy (launcher) gọn nhẹ chứ không tách thêm backend riêng biệt.

## Cấu hình và vòng đời chạy Portable

Chế độ `--portable` tự tạo và sử dụng `.env`, `voices.json` và thư mục `data/` nằm ngay cạnh file `.exe` / AppImage phân phối (có thể chỉ định thư mục cấu hình khác bằng `--config-dir PATH`).

- Nếu các file mẫu chưa tồn tại, ứng dụng tự tạo (quyền `0600` trên Unix) và không bao giờ ghi đè file đã có.
- Cấu hình sai cú pháp hoặc không hợp lệ (`TEXT_PROVIDER` khác `gemini`/`anthropic`, `IP`/`PORT` sai, `voices.json` sai định dạng, đường dẫn log/DB không ghi được...) sẽ dừng khởi động ngay. Cài đặt Anthropic chỉ làm dừng khởi động khi `TEXT_PROVIDER=anthropic`; nếu đang dùng mặc định `gemini`, lỗi cấu hình Anthropic chỉ hiện cảnh báo `"Note:"` và vô hiệu hóa tùy chọn Claude cho tới khi sửa và khởi động lại.
- Biến môi trường hệ thống (bao gồm User/Machine Registry trên Windows) luôn ưu tiên đè giá trị trong `.env`.
- **Nhập API key an toàn:** Nếu thiếu `GEMINI_API_KEY` (hoặc thiếu `ANTHROPIC_API_KEY` khi `TEXT_PROVIDER=anthropic`) và đang chạy trong terminal tương tác (không truyền `--non-interactive`, `--service` và không nằm trong Windows Session 0), server sau khi khóa thành công `PORT` và `data/` sẽ hỏi nhập key ẩn bằng dấu `*`, kiểm tra miễn phí với Google/Anthropic (tối đa 3 lần), rồi lưu xuống `.env` với ACL chỉ chủ sở hữu/SYSTEM/Administrators đọc được trên phân vùng NTFS (nếu ổ FAT/exFAT không hỗ trợ phân quyền, log sẽ in cảnh báo rõ). Trên bind loopback (`127.0.0.1`), người dùng cũng có thể nhấn Enter để nhập key qua giao diện web nội bộ.

### Giọng đọc, khóa dữ liệu và tiếp quản tiến trình (Instance Takeover)

- Từ `0.8.0`, `voices.json` dùng chuẩn v2 chỉ chứa các pool ghi đè lên danh sách tích hợp sẵn trong binary. File cấu hình cũ từ `0.7` nếu giữ nguyên mặc định sẽ tự đổi tên thành `voices.0.7.json` và sinh template v2; nếu đã tùy biến tay thì giữ nguyên kèm thông báo.
- Server giữ khóa độc quyền trên thư mục dữ liệu (`DATA_DIR/instance.lock`) trước khi mở SQLite, đồng thời dọn các job ghi âm `pending`/`processing` bị ngắt từ lần tắt trước sang `failed` với thông báo rõ ràng cho giáo viên.
- Mỗi cổng và thư mục dữ liệu chỉ cho phép 1 tiến trình chạy. Nếu một bản khác của chính ứng dụng đang giữ cổng loopback, terminal tương tác hỏi `[y/N]` để người dùng chọn mở trình duyệt tới bản cũ hoặc tắt bản cũ đi để thay thế (với bản chạy bằng Windows Service, một helper PowerShell sẽ tự bật lại service sau khi phiên chạy tay này thoát trong khi người dùng còn đăng nhập).
- Hỗ trợ cờ `--service NAME` cho trình quản lý dịch vụ như NSSM, và `--non-interactive` / `--no-open` cho tác vụ chạy tự động không màn hình.

## Hướng dẫn build lại gói Portable

Yêu cầu **Rust 1.92.0+**, target `wasm32-unknown-unknown`, **Dioxus CLI 0.7.9** và Python 3.

**Windows (đã cài MSVC Build Tools):**

```powershell
pwsh -NoProfile -File packaging/build-windows.ps1
python packaging/smoke.py dist/listening-exam-generator-0.11.1-windows-x64.exe
```

Launcher Windows liên kết tĩnh CRT, giải nén `server.exe` + `public/` vào thư mục tạm riêng dưới `%TEMP%`, truyền console I/O và tự dọn sạch khi người dùng đóng cửa sổ console hoặc nhấn `Ctrl+C` (chú ý bị ép tắt qua Task Manager có thể để lại thư mục tạm).

**Linux AppImage từ Windows (qua Podman machine):**

```powershell
pwsh -NoProfile -File packaging/build-linux.ps1 -Connection ielts-portable-builder
```

## Kiểm tra phát hành & Biên bản thực tế

Mỗi bản phát hành chạy đủ `cargo fmt --check`, kiểm tra 3 target (`default`, `server`, `wasm32`) với `--locked`, toàn bộ unit test `server`, cùng `packaging/smoke.py` trong thư mục tạm có chứa dấu cách/Unicode (không gọi API trả phí).

Xem chi tiết kết quả đo đạc mới nhất tại:
- [Biên bản kiểm thử Windows & Linux `v0.11.1`](../portable-verification-v0.11.1.md) (Windows EXE `10,046,464` bytes, SHA-256 `ddd9b6655a4422d43a501b4af5f7b9b6ed70ddb6ea69a59fb2f5788af7a0cf2e`; Linux AppImage `13,814,264` bytes, SHA-256 `008add510a28b183addb25dd9611981e45746a9fd89f735262012f098165b395`)
- [Biên bản `v0.11.0`](../portable-verification-v0.11.0.md), [`v0.10.0`](../portable-verification-v0.10.0.md), [`v0.9.1`](../portable-verification-v0.9.1.md), [`v0.9.0`](../portable-verification-v0.9.0.md).
