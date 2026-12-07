# Giọng đọc (Voices): Cơ chế lựa chọn và kết quả đo kiểm

> 🌐 **Tiếng Việt** · [English](../en/voices.md)

Tài liệu này ghi lại kết quả điều tra giọng đọc từ phiên bản `0.8`: lý do khiến bản ghi `0.7.1` bị nhận thành một giọng nữ người Mỹ, các thí nghiệm đo trực tiếp trên API Gemini 3.8 TTS, các quy tắc thiết kế rút ra và cách bộ giọng dựng sẵn được tuyển chọn.

Công cụ kiểm tra: `tools/voice_lab.py` (`catalog`, `probe`, `audition`, `score`, `report`) và unit test `#[ignore]` `voice_live_probe` trong `src/infrastructure/tts/voices.rs`. Dữ liệu thô và file WAV kiểm thử nằm trong `TESTING_DUMP/voice-lab/<date>/` (không theo dõi trong Git).

## Vấn đề ở bản `0.7.1` (2026-10-05)

Khi kiểm tra bản thu HSG Part 1 (3 nhân vật đều cấu hình Nữ, Anh-Anh):
- **Giọng vùng miền không tới được model:** Cả 30 giọng classic (`Zephyr`, `Puck`, `despina`,...) trong danh mục Google đều mang nhãn `en-US` ("General American").
- **Trùng giọng cho nhiều nhân vật:** Cả 3 nhân vật bị gửi cùng tên giọng `Zephyr`, khiến Gemini tự ứng biến đổi sang giọng nam trầm (`~95 Hz` so với `170–195 Hz`) ở một số đoạn.

## Các cổng quyết định kỹ thuật (Gates G1–G9)

Đo trực tiếp trên Gemini 3.8 TTS (~`$1.30` chi phí probe):

| Cổng | Kết quả đo | Quyết định trong mã nguồn |
|---|---|---|
| **G1** Ghép 2 giọng Library trong cùng một request | Chấp nhận tốt; độ cao giọng tách biệt đúng giới tính | Giữ nguyên chunk tối đa 2 người nói (`PER_TURN_ALL = false`). |
| **G2** Nguyên nhân nhảy giới tính | Khi trùng giọng (`Zephyr + Zephyr`), người thứ hai bị đảo giới tính 3/5 lần (hoặc 5/12); hai giọng `en-gb` khác nhau bị 0/8 | Cấm tuyệt đối hai nhân vật trong cùng Part dùng chung giọng (`assign_voices`, `voice_conflicts`, từ chối lúc khởi tạo job). |
| **G3** Thẻ diễn xuất nội tuyến | Diễn đạt tự nhiên, không đọc thành chữ: `<sigh>` (7/7), `<cough>` (5/5), `<chuckle>` (3/5), `<laugh>` (7/10); riêng `<long pause>`, `<whispers>` hay bị đọc thành tiếng | Chỉ cho phép `<sigh>`, `<cough>`, `<laugh>`, `<chuckle>` ở giữa câu (`EXAM_SPEECH_TAGS`). |
| **G4** Giọng tự thiết kế (`Designed`) trong request 2 người | API chấp nhận nhưng tài liệu khuyến cáo đọc riêng | Vẫn cho giọng thiết kế đọc từng lượt riêng (`reads_alone`). |
| **G5** Đổi delivery style theo từng dòng | Thay đổi `style` làm trôi cao độ giọng (`F0` lệch từ `-18%` đến `+20%`) | Dùng một `delivery_style` cố định theo vai trò nhân vật; cảm xúc từng dòng thể hiện qua câu chữ và speech tag (`PER_TURN_STYLE`). |
| **G6** Tham số `speech_config[].language` | Không thấy tác dụng ổn định | Không gửi. |
| **G7** Tham số `generation_config.seed` | Bị model bỏ qua (hai take dùng cùng seed `42` vẫn khác nhau) | Nút "New take" bỏ qua cache thay vì dùng seed. |
| **G8** Độ trôi qua nhiều request | Một giọng qua 3 request giữ F0 ổn định (`11–14%`), nhận diện vẫn là cùng một người | Không cần can thiệp thêm. |
| **G9** Model `gemini-3.8-flash-lite-tts` | Cao độ giọng nữ cao hơn `20–24%` so với bản Flash chuẩn | Chỉ định rõ sự khác biệt khi thử model lite. |

## Bộ giọng dựng sẵn (`default_voices.json`)

| Giọng vùng miền | Nữ | Nam | Đã kiểm chứng qua AI Ear |
|---|---|---|---|
| Anh-Anh (`en-GB`, Winchester) | 5 | 4 | Có |
| Anh-Mỹ (`en-US`) | 4 | 4 | Có (bao gồm giọng classic `despina`, `rasalgethi`) |
| Anh-Úc (`en-AU`, Sydney) | 4 | 3 | Nữ đạt; Nam 2/3 |
| Anh-Canada (`en-CA`) | 3 | 3 | Chưa phân biệt được với `en-US`, tạm giữ theo nhãn danh mục |
| Anh-New Zealand (`en-NZ`, Auckland) | 3 | 3 | Nam đạt; Nữ 1/3 |
| Anh-Ireland (`en-IE`, Dublin) | 2 | 2 | 1/2 mỗi giới |
| Anh-Scotland (`en-GB`, Glasgow) | 3 | 3 | Có |
| Anh-Nam Phi (`en-ZA`, Cape Town) | 2 | 2 | Chưa tách được với Anh-Anh, tạm giữ theo danh mục |
| Anh-Ấn (`en-IN`) | 2 | 2 | Có |

Phát thanh viên dùng `en-gb-tutor-9` (nam, Winchester). Danh sách gốc nằm ở `src/infrastructure/tts/default_voices.json` và có thể ghi đè từng pool qua `voices.json` phiên bản `2`.

## Chạy lại kiểm thử Voice Lab

```bash
python tools/voice_lab.py catalog
python tools/voice_lab.py probe --max-usd 0.30
python tools/voice_lab.py audition --max-usd 0.45
python tools/voice_lab.py report --wav recording.wav --expect female
cargo test --features server --no-default-features voice_live_probe -- --ignored --nocapture
```

> Lưu ý: Chỉ lệnh `catalog` và `report` (không có `--ear`) là miễn phí; các lệnh probe/audition và `voice_live_probe` đều gọi API trả phí thật.
