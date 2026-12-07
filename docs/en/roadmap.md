# Roadmap — Always-On Windows Host & Cloudflare Tunnel Deployment

> 🌐 [Tiếng Việt](../vi/roadmap.md) · **English**

> [!NOTE]
> **Status update (v0.11.1 — 2026-12-07):** App hardening milestone **G1** shipped in `v0.9.0`, and closed-alpha bug fixes **F1–F6** plus diagnostics (`DebugInfoBox`) and GitHub Actions CI shipped in `v0.11.1`. Deployment stages **G2–G4** (NSSM Windows service, hardened `cloudflared`, Cloudflare Access routing) and operational backlog items (such as `B2` async text jobs and `B4` JWT identity) remain planned next steps.

Deployment plan: run the app as a Windows service via NSSM (auto-restarting on reboot, power loss, or crash) and publish it to external teachers through Cloudflare Tunnel under `ielts-ai-master.co.uk` behind Cloudflare Access.

The **product** feature roadmap (MP3 export, user authentication, single-item regeneration, etc.) lives in [architecture.md](architecture.md#roadmap-in-order). This document tracks deployment and operations. Completing this plan half-satisfies product item 2 ("Authentication ... or Cloudflare Access"): Access blocks unauthorized visitors, though the app itself still shares exams globally without per-user accounts (`B4`).

---

## Tracking

Legend: `⬜` planned · `🔄` in progress · `✅` done · `⏸️` deferred.  
Owner: **Dev** = repo tasks (code, scripts, docs); **PO** = operator tasks on target host/accounts (Cloudflare dashboard, BIOS, admin shell).

| Stage | Scope | Progress | Status |
|---|---|---|---|
| G0 | Pre-implementation decisions (`Q1`–`Q6`) | 6 / 6 | ✅ |
| G1 | App security & stability prerequisites (`A1`–`A4`, `V1`, `F1`, `N1`–`N2`) | 7 / 8 | ✅ (`A4` measured after launch) |
| G2 | Package & install Windows service (NSSM) | 0 / 7 | ⬜ |
| G3 | Harden existing `cloudflared` service | 0 / 5 | ⬜ |
| G4 | Expose app via Tunnel + Access | 0 / 7 | ⬜ |
| G5 | Always-on host configuration | 1 / 5 | 🔄 |
| G6 | `0.9.0` app release & `0.11.1` closed-alpha hardening | Done | ✅ |

Required sequence: **G1 → G2 → G4**. Never enable public routing in G4 without `G1-A1`. G3 and G5 can run in parallel, though G3 should finish before G4.

### Detailed Checklist

| ID | Task | Owner | Depends On | Status | Notes |
|---|---|---|---|---|---|
| Q1 | Pick app hostname | PO | — | ✅ | `app.ielts-ai-master.co.uk` (CNAME auto-created by tunnel route `P3`) |
| Q2 | Allowed email list & login method | PO | — | ✅ | Cloudflare Access One-time PIN first; in-app login deferred (`B4`) |
| Q3 | Service initial data state | PO | — | ✅ | Start fresh (dropped `S5`). Interactive console key prompt (`N1`) & instance takeover (`N2`) |
| Q4 | Remote teacher Voice Design access | PO | — | ✅ | Enabled for Published tunnel users; deleting voices remains Local-only (`V1`) |
| Q5 | Versioning strategy | PO | — | ✅ | Confirmed at release time |
| Q6 | Motherboard vendor/model | PO | — | ✅ | Gigabyte board at home host (VPS skips `M1`) |
| A1 | Per-request local rule + tunnel listener port | Dev | — | ✅ | `0.9.0`: `ingress` (`Local`/`Published`/`Remote`), `PUBLIC_PORT` + `PUBLIC_HOST` |
| A2 | Sweep interrupted recording jobs on boot | Dev | — | ✅ | `0.9.0`: fails stale `pending`/`processing` rows under data-folder lock |
| A3 | `Cache-Control` for `/audio` & `/voice-sample` | Dev | — | ✅ | `0.9.0`: `private, no-cache` (keeps Cloudflare shared cache clear while allowing 304 checks) |
| A4 | Monitor Cloudflare 125 s timeout (HTTP 524) | Dev | P7 | ⬜ | Observe for 2 weeks post-launch; convert text calls to async jobs (`B2`) if needed |
| V1 | Voice Design via tunnel; delete Local-only | Dev | A1 | ✅ | `0.9.0`; separate `VoiceDelete` rate bucket |
| F1 | `--service NAME` flag (headless service run) | Dev | — | ✅ | `0.9.0`; passed in NSSM command line |
| N1 | Interactive masked console key prompt + NTFS ACL | Dev | F1 | ✅ | `0.9.0`; skipped with `--service`, `--non-interactive`, session 0, `dx serve` |
| N2 | Occupied loopback port takeover `[y/N]` | Dev | A1, F1 | ✅ | `0.9.0`; PowerShell watcher restores stopped service when console run exits (`B12` caveat if signed out) |
| S1 | `packaging/install-service.ps1` (install/upgrade/uninstall) | Dev | A1, F1 | ⬜ | Strict ACLs on config dir, hardware note, port exclusion check (`S8`) |
| S2 | `packaging/service-smoke.ps1` real service smoke test | Dev | S1 | ⬜ | |
| S3 | `docs/en/windows-service.md` (and Vietnamese mirror) | Dev | S1 | ⬜ | Operator runbook |
| S4 | Remove legacy `VMQ-MVP` NSSM service | PO | — | ⬜ | Requires Administrator shell |
| S5 | Migrate data into `C:\ProgramData\ListeningExamGenerator` | PO + Dev | Q3, S1 | ⏸️ | Skipped per `Q3` (clean service data dir) |
| S6 | Install service on host & run `S2` | PO + Dev | S1–S4 | ⬜ | |
| S7 | Record verification in `docs/service-verification-v<ver>.md` | Dev | S6 | ⬜ | |
| S8 | Reset Windows dynamic TCP port range to `49152–65535` | PO | — | ⬜ | **Blocks S6** when Hyper-V/WinNAT excludes 8080/8081 |
| C1 | Upgrade `cloudflared` ≥ `2026.7.3` | PO | — | ⬜ | Needed for `--token-file` support |
| C2 | Rotate Cloudflare Tunnel token | PO | C1 | ⬜ | |
| C3 | Reinstall `cloudflared` service using token file | PO | C2 | ⬜ | |
| C4 | Configure SCM recovery actions on `cloudflared` | PO | C3 | ⬜ | |
| C5 | (Optional) Log `cloudflared` to disk with rotation | PO | C3 | ⬜ | |
| P1 | Enable One-time PIN / Google IdP in Cloudflare Zero Trust | PO | Q2 | ⬜ | |
| P2 | Create Self-hosted Access Application | PO | Q1, Q2, P1 | ⬜ | Must precede `P3` |
| P3 | Add Tunnel Published application route → `http://127.0.0.1:8081` | PO | A1, S6, P2 | ⬜ | Enable **Protect with Access**; `.env` sets `PUBLIC_PORT=8081`, `PUBLIC_HOST=app.ielts-ai-master.co.uk` |
| P4 | Tune zone flags (disable Email Obfuscation, Rocket Loader, Bot Fight Mode) | PO | — | ⬜ | Prevent Dioxus hydration/polling breakage; enable Always Use HTTPS |
| P5 | Enable DNSSEC on Registrar | PO | — | ⬜ | |
| P6 | Enable Tunnel Health Alert email notifications | PO | — | ⬜ | Free |
| P7 | End-to-end 4G mobile verification | PO + Dev | P3, P4 | ⬜ | |
| M1 | BIOS AC Power Loss = Power On (`AC BACK = Always On`) | PO | Q6 | ⬜ | Gigabyte BIOS |
| M2 | Windows Update Active hours aligned with teaching hours | PO | — | ⬜ | |
| M3 | Test cold host reboot without interactive login | PO + Dev | S6, C3 | ⬜ | |
| M4 | Test power pull & restore | PO | M1, M3 | ⬜ | |
| M5 | Verify OS power settings | Dev | — | ✅ | Fast Startup off; sleep/hibernate never (checked 2026-10-05) |
| G6 | Release `0.9.0` (app layer) + `0.11.1` (alpha hardening) | Dev | — | ✅ | `v0.11.1` shipped 2026-12-07 with F1–F6 fixes & CI |

---

## Key Architecture & Operations Decisions

| # | Decision | Rationale | Rejected Alternatives |
|---|---|---|---|
| D1 | Use installed **NSSM 2.24-101** | Native console `CTRL_C_EVENT` shutdown works out of the box without adding Windows service crate deps | WinSW (.NET/stale), Servy (.NET), Task Scheduler (72 h cap) |
| D2 | Run extracted `server.exe` + `public/` in `C:\Program Files\ListeningExamGenerator` | Portable EXE unpacks to `%TEMP%` every start; killing under NSSM would orphan temp dirs | Running portable launcher under NSSM |
| D3 | Virtual service account `NT SERVICE\ListeningExamGenerator` | Least privilege without password rotation | `LocalSystem` |
| D4 | API keys stored in ACL-locked `.env` (`Administrators`, `SYSTEM`, service account) | HKCU is invisible to services; machine env vars are world-readable and override `.env` | `AppEnvironmentExtra`, Machine env |
| D5 | Dedicated `PUBLIC_PORT=8081` for Tunnel; `8080` local only | Hard listener isolation regardless of proxy headers, reinforced by header checks | Header-only classification |
| D6 | Reuse existing dashboard-managed Cloudflare Tunnel | Windows supports one `cloudflared` service instance cleanly | Running second local-config tunnel |
| D7 | Place **Cloudflare Access** in front before enabling public route | App has no built-in login; every request spends operator API funds | Rate limiting alone |
| D8 | Enable **"Protect with Access"** JWT validation at tunnel route | Zero-code edge JWT validation before requests touch `8081` | Custom JWT middleware first (backlog `B4`) |
| D9 | Service startup **Automatic** (not Delayed) | Server makes zero outbound network calls at service startup | Delayed Auto Start |
| D10 | Classify every request as `Local` / `Published` / `Remote` (`ingress.rs`) | Loopback bind alone is unsafe once tunneled; checks `Host`/`Origin`/`Sec-Fetch-Site` | Bind-address-only checks |
| D11 | No UAC prompt escalation during manual takeover | Avoids broken hidden consoles; installer grants service start/stop ACL | `ShellExecuteExW runas` |
| D12 | Hidden PowerShell watcher restores stopped service after manual run exits | Works even if manual console window is closed (`Ctrl+Break`/`WM_CLOSE`) | Restoring inside app process only |
| D13 | Small VPS (`1 vCPU / 2 GB`) should run Linux, not Windows | App idles ~17 MB RAM (~250–350 MB during whole-exam WAV assembly); Windows GUI OS overhead alone ~2 GB | 2 GB Windows VPS |

Revisit `D1` (via `B1` using `windows-service` crate) if deploying to third-party schools or if Defender/EDR flags NSSM.

---

## Service Layout & `cloudflared` Hardening Summary

- **Binary directory:** `C:\Program Files\ListeningExamGenerator\` (`server.exe`, `public\`, `RUST-DEPENDENCIES.txt` from `target\dx\vmq_mvp\release\web\`).
- **Config & data directory:** `C:\ProgramData\ListeningExamGenerator\` containing `.env`, `voices.json`, and `data\` (`jobs.db`, `audio\`, `logs\`), with ACL inheritance disabled (`Administrators`, `SYSTEM`, `NT SERVICE\ListeningExamGenerator`).
- **Command:** `server.exe --config-dir C:\ProgramData\ListeningExamGenerator --service ListeningExamGenerator` (no `--portable`).
- **Dynamic TCP port fix (`S8`):** If Windows excludes `8080`–`8081` due to a legacy dynamic range starting at `1024`, restore the default `49152` range as Administrator and reboot:
  ```powershell
  netsh int ipv4 set dynamic tcp start=49152 num=16384
  netsh int ipv6 set dynamic tcp start=49152 num=16384
  ```
- **Cloudflare Dashboard tuning (`P4`):** Disable **Email Address Obfuscation**, **Rocket Loader**, and **Bot Fight Mode** on `ielts-ai-master.co.uk` so Dioxus WASM hydration and job polling are not interrupted; enforce **Always Use HTTPS**; bind tunnel Published application to `http://127.0.0.1:8081` (never `localhost` to avoid IPv6 `::1` 502s).

---

## Backlog & Risk Register

### Backlog

| ID | Item | Trigger |
|---|---|---|
| B1 | Native `windows-service` subcommands (`install`/`uninstall`), dropping NSSM | Multi-host installs or AV/EDR blocks on NSSM |
| B2 | Move text generation (`script` & `tasks`) to async jobs + polling (matching audio) | Observing Cloudflare HTTP `524` timeouts (`A4`) |
| B3 | Export MP3 via `ffmpeg` (shrinking ~87 MB 30-min WAV to ~14 MB at 64 kbps mono) | Slow WAV downloads over residential links (`P7-10`) |
| B4 | Verify `Cf-Access-Jwt-Assertion` inside the app for per-teacher exam ownership & quotas | Supporting multiple independent teachers |
| B5 | Detect expired Cloudflare Access sessions on the UI and prompt reload cleanly | CORS/redirect errors on expired sessions (`P7-9`) |
| B6 | Restrict remote Voice Design to admin emails (built on `B4`) | Limiting Google project's 200 designed-voice quota |
| B7 | Automated daily backup of `jobs.db` + `data/audio/` off-host | Single-host disk failure risk once real exams exist |
| B8 | Clear separation of dev vs. prod configs/data | Requested by PO (`2026-10-07`) |
| B9 | Stream whole-exam WAV assembly directly to disk (currently ~250–350 MB RAM peak per render) | Before scaling down to 2 GB VPS |
| B10 | Optimize release WASM via Linux `wasm-opt` (blocked by upstream Windows `wasm-opt` crash) | Initial 4G page load speed (~4.1 MB raw WASM) |
| B11 | Benchmark peak RAM/time on 1 vCPU / 2 GB Linux container | Before VPS migration |
| B12 | Restart service even if operator signs out while running a manual takeover console | Observed operational need |

### Key Risks

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| Defender/EDR blocks unsigned `nssm.exe` | Low on dev host | Service won't start | Allowlist exact path or build `B1` |
| Opening Tunnel route before `A1` or `P2` | Medium | Unauthenticated spend, key entry, or voice deletion | Enforce `G1 → G2 → P2 → P3` |
| HTTP 524 when upstream LLM latency exceeds 125 s | Low–Medium | Client errors while backend still bills tokens | `A4`, then `B2` async text jobs |
| Legacy `cloudflared` tunnel token exposure | Medium | Unauthorized tunnel connector | Upgrade, rotate token, use `--token-file` (`C1`–`C3`) |
| Disk growth from cached TTS chunks / audio | Low | Recording failure | `AUDIO_RETENTION_HOURS`, `SPEECH_CACHE_HOURS`, monitor `data/audio` |
| Single-host hardware failure | Low | Loss of saved exams | `B7` off-host backups |
