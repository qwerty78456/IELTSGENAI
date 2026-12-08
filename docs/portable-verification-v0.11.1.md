# Portable 0.11.1 verification — 2026-12-07 / 2026-12-08

Windows x64 release built on 2026-12-07 from `17a8756` (version bump at `fd8c13a`) with Rust 1.99.1, Dioxus CLI 0.7.9 and locked dependencies, using `packaging/build-windows.ps1`.
Linux x86-64 AppImage built on 2026-12-08 from `b441ae3` via `packaging/build-linux.ps1` inside an Ubuntu 22.04 Podman container (`localhost/ielts-portable-build:0.5.0`, WSL2 `ielts-portable-builder`) with Rust 1.92.0, Dioxus CLI 0.7.9 and locked offline dependencies (`CARGO_NET_OFFLINE=true`).

| Check | Result |
|---|---|
| Formatting, browser/server/wasm32 checks (`--locked`) | Passed, 0 warnings |
| Server-feature tests (`--locked`) | 375 passed, 0 failed, 7 ignored |
| Default-feature tests (`cargo test --locked`) | 152 passed, 0 failed, 1 ignored |
| Save-safety browser regressions (`packaging/save-safety.cjs`, 0.11.1 release bundle, headless Brave) | 12/12 groups passed, including Group 11 (F1 failed regeneration preservation) and Group 12 (F2 stale recording warning across cancel, edit, and Check again); 0 runtime errors |
| Windows portable smoke test (`packaging/smoke.py`) | Passed, including the text-provider setting, startup key lines, and closing the console window; no-key and no-Anthropic-key startups skipped because Windows has both keys configured |
| Linux container build & server-feature tests (Ubuntu 22.04, Rust 1.92.0, `--locked`) | 368 passed, 0 failed, 7 ignored; `cargo fmt --check` and `cargo check --locked` (`default`, `server`, `wasm32`) passed |
| Linux clean-container verification (`packaging/test-linux.ps1`, Ubuntu 22.04 & 24.04, uid 65534) | `check-clean.sh` and `smoke.py` passed on both baseline images (extracted `AppDir` and `APPIMAGE_EXTRACT_AND_RUN=1`); `NOT TESTED: native FUSE mounting; /dev/fuse is unavailable in this container.` |
| Paid requests | $0 (no live API calls; browser E2E mocked HTTP 503) |

Artifacts:

| File | Size | SHA-256 | Notes |
|---|---|---|---|
| `listening-exam-generator-0.11.1-windows-x64.exe` | 10,046,464 bytes | `ddd9b6655a4422d43a501b4af5f7b9b6ed70ddb6ea69a59fb2f5788af7a0cf2e` | Static CRT |
| `listening-exam-generator-0.11.1-linux-x86_64.AppImage` | 13,814,264 bytes | `008add510a28b183addb25dd9611981e45746a9fd89f735262012f098165b395` | Bundles `libssl.so.3`, `libcrypto.so.3`, `libgcc_s.so.1`; links host glibc (`libm.so.6`, `libc.so.6`, `ld-linux-x86-64.so.2`) |

Release WASM remains unoptimized by `wasm-opt`: the `wasm-opt` binary downloaded by dx 0.7.9 fails on Windows (`0xc0000409`) and dx keeps the unoptimized file.

All smoke and browser regression suites ran in isolated temporary directories and did not touch the user's database.
