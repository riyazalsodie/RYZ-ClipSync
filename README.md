# RYZ ClipSync — Rust / GPUI

> This repository now ships a pure-Rust implementation powered by
> [GPUI](https://gpui.rs) (`gpui 0.3.0` + `gpui_platform 0.3.0`). Both the
> earlier Electron and Tauri 2 / WebView versions were removed from the working
> tree and remain available in Git history.

No Node.js, no WebView2, no Chromium, no IPC bridge — every pixel, icon, card,
modal, tray popup, and text input is rendered directly by GPUI on the GPU
(DirectX 11 on Windows, Metal on macOS, wgpu/Vulkan on Linux).

## Build & Run

Requirements: Rust (latest stable), plus platform build tools:
- **Windows**: Visual Studio Build Tools (C++)
- **Linux (Debian/Ubuntu)**: `build-essential pkg-config libssl-dev libx11-dev libxcb1-dev libxcb-xkb-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libfontconfig1-dev libfreetype-dev libvulkan-dev libdbus-1-dev`

```bash
cargo run            # debug build
cargo build --release  # optimized single binary in target/release/
cargo test           # unit tests
```

## Features

- **Custom title bar** — logo, draggable bar, settings gear, always-on-top pin (Windows HWND), minimize, close-to-tray with desktop notification.
- **Search** — real-time search across text, image keywords, and dimensions; `Ctrl+F` focuses it.
- **Tabs** — All and Pinned with live counts.
- **Toolbar** — live monitoring status dot, filtered item count, Clear button with confirmation modal.
- **Clip cards** — text and image cards, resolution badges, GPU-rendered thumbnails (`RGBA → BGRA` cached `RenderImage`), relative timestamps, duplicate counters (`×N`), redacted-secret badges, pinned markers, double-click or `Tap` to copy.
- **Pagination** — 50 items per page with first / prev / editable page input / next / last controls.
- **Context menu** — Copy, Paste into previous app, Pin / Unpin, Open link (`http`/`https`), Delete.
- **Settings drawer** — Privacy (`Skip passwords & keys`), Capture (`Watch the clipboard`, `Capture images`, `Keep rich text`, `Merge duplicates`), Behaviour (`Paste into previous app`), Startup (`Auto startup` via `auto-launch`), Retention chips (`Never` / `1` / `7` / `30 days`), Backup & Restore (`Export` / `Restore`), and warning banner when secret filtering is turned off.
- **Onboarding** — 5-step interactive flow with live copy demo that records into history, image showcase, shortcut overview, and login/privacy toggles. Completion is stored in `ui_state.json` so `settings.json` remains byte-compatible with earlier builds.
- **System tray popup** — powered by `tray-icon` (StatusNotifierItem/`ksni` on Linux, native `Shell_NotifyIconW` on Windows) with a custom frameless GPUI popup window (`Open RYZ ClipSync`, `Copy Latest Item`, 5 recent clips, `Pause/Resume Monitoring`, `Clear All History`, `Auto Startup`, `Quit RYZ ClipSync`). Single click opens the popup after the 250 ms double-click window; double click opens the main window.
- **Global & local shortcuts** — `Ctrl+Shift+V` (via `global-hotkey`), `Ctrl+F`, `Ctrl+,`, `Esc`.
- **Backups** — `.clipsyncbak` containers with optional AES-256-GCM + scrypt encryption (`N=16384, r=8, p=1`), bundled base64 images, merge or full-replace restore, legacy `.ecopastebak` / plain JSON imports.
- **Privacy** — high-confidence secret detection (private keys, AWS, JWTs, GitHub/Slack/Google/Stripe/OpenAI/npm tokens, bearer tokens, database URLs) with redacted placeholders.
- **Lifecycle** — single-instance lock (`single-instance`), close-to-tray, `--hidden` startup flag, debounced atomic persistence (1 s history / 300 ms settings), 10,000-item cap, retention purge on startup.

## Data compatibility

Uses the exact same user-data directory as the Electron and Tauri builds:

```
%APPDATA%\ryz-clipsync\      # Windows (or $XDG_CONFIG_HOME/ryz-clipsync on Linux)
  clipboard_history.json
  settings.json
  ui_state.json              # onboarding state (GPUI build)
  images\
```

Set `CLIPSYNC_DATA_DIR` to run against an isolated directory.

## Architecture

```
Cargo.toml
assets/
  logo.png, icon-32.png, icon-128.png, icon.ico
  fonts/Inter.woff2
  icons/*.svg                # 29 embedded SVG icons rendered by GPUI
src/
  main.rs                    # single-instance lock, tray, hotkey, GPUI app loop
  lib.rs                     # pure-Rust library exports (for tests & backup_probe)
  assets.rs                  # embedded AssetSource + RGBA→BGRA RenderImage decoder
  theme.rs                   # OLED black + neon green (#00ff88) palette tokens
  backend.rs                 # direct Rust backend operations + AppEvent channel
  model.rs                   # ClipItem / Settings / result types
  state.rs                   # Paths, Core, UiState, AppState, flush
  store.rs                   # history/settings/ui_state persistence, rules, thumbnails
  sensitive.rs               # credential detection + redaction
  backup.rs                  # scrypt + AES-256-GCM .clipsyncbak export/import
  watcher.rs                 # 1 s arboard clipboard poll thread
  platform.rs                # Win32 foreground/Ctrl+V/CF_HTML, auto-launch, notifications
  tray.rs                    # tray-icon integration with 250 ms click debounce
  ui/
    main_window.rs           # main GPUI view (titlebar, search, tabs, list, pagination, menu)
    tray_popup.rs            # frameless GPUI tray popup window
    settings.rs              # settings drawer
    modals.rs                # Confirm, Export Backup, and Restore Backup modals
    onboarding.rs            # 5-step interactive onboarding overlay
    text_input.rs            # custom single-line text/password/numeric GPUI input
    components.rs            # toggles, checkboxes, SVG helper, kbd/pill chips, formatting
examples/
  backup_probe.rs            # Rust↔Node backup interop probe
scripts/
  verify-backup.mjs          # Node decryption/encryption interop harness
```

## Verifying backup compatibility

```bash
cargo test
```

Cross-runtime round-trip check against Node:

```bash
# Rust encrypts -> Node decrypts
cargo run --example backup_probe -- /tmp/rust.clipsyncbak
node scripts/verify-backup.mjs decrypt /tmp/rust.clipsyncbak interop-pass

# Node encrypts -> Rust decrypts
node scripts/verify-backup.mjs encrypt /tmp/node.clipsyncbak interop-pass
cargo run --example backup_probe -- decrypt /tmp/node.clipsyncbak interop-pass
```
