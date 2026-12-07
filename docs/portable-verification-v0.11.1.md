# Portable 0.11.1 verification — 2026-12-07

Windows x64 release built from `17a8756` (version bump at `fd8c13a`) with Rust 1.99.1, Dioxus CLI 0.7.9 and locked dependencies, using `packaging/build-windows.ps1`. The Linux x86-64 AppImage was not rebuilt for this Windows closed-alpha patch release.

| Check | Result |
|---|---|
| Formatting, browser/server/wasm32 checks (`--locked`) | Passed, 0 warnings |
| Server-feature tests (`--locked`) | 375 passed, 0 failed, 7 ignored |
| Default-feature tests (`cargo test --locked`) | 152 passed, 0 failed, 1 ignored |
| Save-safety browser regressions (`packaging/save-safety.cjs`, 0.11.1 release bundle, headless Brave) | 12/12 groups passed, including Group 11 (F1 failed regeneration preservation) and Group 12 (F2 stale recording warning across cancel, edit, and Check again); 0 runtime errors |
| Windows portable smoke test (`packaging/smoke.py`) | Passed, including the text-provider setting, startup key lines, and closing the console window; no-key and no-Anthropic-key startups skipped because Windows has both keys configured |
| Paid requests | $0 (no live API calls; browser E2E mocked HTTP 503) |

Artifact:

| File | Size | SHA-256 |
|---|---|---|
| `listening-exam-generator-0.11.1-windows-x64.exe` | 10,046,464 bytes | `ddd9b6655a4422d43a501b4af5f7b9b6ed70ddb6ea69a59fb2f5788af7a0cf2e` |

Release WASM remains unoptimized by `wasm-opt`: the `wasm-opt` binary downloaded by dx 0.7.9 fails on Windows (`0xc0000409`) and dx keeps the unoptimized file.

All smoke and browser regression suites ran in isolated temporary directories and did not touch the user's database.
