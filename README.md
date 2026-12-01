# RYZ ClipSync — Rust / Tauri 2

> This repository now ships the Rust/Tauri implementation. The Electron version
> was removed from the working tree and remains available in Git history.

A full Rust rewrite of the Electron clipboard manager. The window, menus, settings,
onboarding, tray popup and backup flow are the same as v1.1.0 — the difference is
what runs underneath:

| | Electron build | This build |
|---|---|---|
| Shell | Chromium + Node | Tauri 2 (WebView2) |
| Backend | JavaScript | Rust |
| Installer | 74 MB (x64) / 214 MB (multi-arch) | 2.0 MB |
| Backend process | 49–93 MB private | 20 MB private |
| Total private RAM (1,849 clips) | 290–370 MB | 291–322 MB |
| Total working set (1,849 clips) | 418–482 MB | 489–510 MB |
| Idle CPU | 0–0.5% | ~0% |
| Clipboard engine | Electron `clipboard` | `arboard` + native Win32 CF_HTML |
| Storage | JSON on disk | JSON on disk (same format) |

Measured on the same 1,849-clip / 253-image history on one Windows machine. Private
memory is the fairer per-app figure; working set includes shared web-engine pages.
WebView2 is a shared Windows component, so it is not counted in the 2 MB installer.
Total RAM is dominated by the web engine: the rewrite's wins are installer/disk,
backend memory and idle CPU, not a dramatic total-RAM drop.

## Build

```bash
npm install
npm run tauri dev      # dev
npm run tauri build    # NSIS + MSI installers in src-tauri/target/release/bundle
```

Requirements: Rust 1.80+, Node 18+, Visual Studio Build Tools (C++), WebView2
(preinstalled on Windows 10/11).

## Feature parity

Everything the Electron app exposed is still here, with the same labels and
behaviour:

- **Title bar** — settings gear (spin animation), always-on-top pin, minimize,
  close-to-tray; the whole bar drags the window.
- **Search** — real-time search across text, image keywords and dimensions;
  <kbd>Ctrl</kbd>+<kbd>F</kbd> focuses it.
- **Tabs** — All and Pinned with live counts.
- **Toolbar** — monitoring dot, filtered item count, Clear button.
- **List** — text and image cards, resolution badges, thumbnails, timestamps,
  duplicate counters, redacted-secret badges, pinned markers, Tap-to-copy.
- **Pagination** — 50 per page, first/prev/page input/next/last, infinite-scroll
  lazy append.
- **Context menu** — Copy, Paste into previous app, Pin/Unpin, Open link (only for
  http/https), Delete.
- **Settings** — Skip passwords & keys, Watch the clipboard, Capture images, Keep
  rich text, Merge duplicates, Paste into previous app, Auto startup, retention
  chips (Never / 1 / 7 / 30 days), Export and Restore.
- **Onboarding** — all five steps, live copy demo that really writes to history,
  startup and privacy toggles, skip, back/next.
- **Tray popup** — Open, Copy Latest Item, five Recent Clips, Pause/Resume
  Monitoring, Clear All History, Auto Startup, Quit. Same acrylic-style panel and
  the same single/double-click handling (single click opens the popup after the
  250 ms double-click window; double click opens the main window).
- **Shortcuts** — <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>V</kbd> toggles the window,
  <kbd>Ctrl</kbd>+<kbd>,</kbd> toggles settings, <kbd>Esc</kbd> dismisses overlays.
- **Backups** — `.clipsyncbak` containers, optional AES-256-GCM + scrypt
  encryption, bundled base64 images, merge or full-replace restore, legacy
  `.ecopastebak` / plain JSON imports.
- **Privacy** — the same high-confidence secret patterns (private keys, AWS,
  JWTs, GitHub/Slack/Google/Stripe/OpenAI/npm tokens, bearer tokens, database
  URLs) and the same redacted placeholder.
- **Lifecycle** — single instance lock, close-to-tray, `--hidden` auto-start,
  debounced persistence (1 s history / 300 ms settings), 10,000 item cap,
  orphaned-image cleanup, retention purge on startup.

## Data compatibility

The app deliberately uses the Electron user-data folder:

```
%APPDATA%\ryz-clipsync\
  clipboard_history.json
  settings.json
  images\
```

The history JSON has the same shape (`type`, `text`, `html`, `imagePath`,
`thumbnail`, `hash`, `pinned`, `count`, …), so the first launch of the Rust build
shows the history you already have. Backup containers are byte-compatible in
structure: scrypt uses Node's defaults (`N=16384, r=8, p=1`, 32-byte key), AES-GCM
uses the same 12-byte IV and hex fields, so either build can restore the other's
archives.

## Architecture

```
src/                      React renderer (same CSS as the Electron UI)
  App.tsx                 main window, state, commands
  TrayApp.tsx             custom tray popup window
  api.ts                  typed invoke() bridge + backend events
  components/             TitleBar, ClipList, SettingsPanel, modals, onboarding
  styles/theme.css        the original 2.3k-line cyberpunk stylesheet
  styles/tray.css         the original tray stylesheet

src-tauri/src/
  lib.rs                  Tauri builder, plugins, tray, shortcuts, lifecycle
  model.rs                ClipItem / Settings / IPC result types
  state.rs                paths, in-memory core, baseline, flush
  store.rs                history load/save, capture rules, thumbnails, trimming
  sensitive.rs            credential detection + redaction
  watcher.rs              1 s clipboard poll (text, images, CF_HTML)
  platform.rs             Win32 foreground capture, Ctrl+V replay, CF_HTML reader
  backup.rs               scrypt + AES-256-GCM container export/import
  tray.rs                 tray icon, popup positioning, click debounce
  commands.rs             every IPC command the renderer can call
```

### Windows-specific details

- **Paste into previous app** really works here: the foreground HWND is captured
  before ClipSync is shown, then restored with `SetForegroundWindow` (attaching
  the input threads when Windows blocks it) and a real `Ctrl+V` is injected with
  `SendInput`. The Electron build could only target other Electron windows.
- **Rich text** is read from the native `HTML Format` clipboard flavour, with the
  `StartFragment`/`EndFragment` byte offsets parsed, matching Electron's
  `readHTML()`.
- **Auto-start** uses the same Run-key login item, with `--hidden` so it opens in
  the tray.
- The tray popup hides on focus loss; clicking the transparent shadow padding
  also dismisses it.

## Notes

- Closing the main window shows a system notification that ClipSync is still in
  the tray, matching the Electron balloon.
- Set `CLIPSYNC_DATA_DIR` to run against an isolated profile (tests and portable
  setups); without it the Electron-compatible `%APPDATA%\ryz-clipsync` is used.
- The bundled Inter variable font lives in `public/fonts`; no network request is
  made at runtime.
- `npm audit` reports advisories from the Vite/Tauri CLI dev toolchain, not from
  shipped code.
- If an older installed Electron build is still running it watches the same
  clipboard and writes the same history file. Use one build at a time.

## Performance notes

WebView2 does not throttle CSS animations for hidden windows. The initial port
kept the three decorative infinite animations (logo glow, status-dot pulse, RGB
credit) and drew ~3.5% CPU even while parked in the tray. Those loops are now
frozen — the static glow and gradient remain — which brings idle CPU to ~0%.

The tray popup also used to receive the full history on every capture (11 MB of
JSON with 1,849 clips). It now receives only the latest five clips, while the main
window keeps the full list for search and pagination.

The main window still receives the full history per capture, inherited from the
Electron design. With 1,800+ clips a capture can temporarily add ~20 MB before
garbage collection; if long-running memory matters, the next step is a delta
capture event or server-side paging.


## Verifying backup compatibility

Rust unit tests cover encrypted and plain round-trips:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

The cross-runtime harness proves that Node/Electron can open a Rust container and
that Rust can open a Node container:

```bash
# Rust encrypts -> Node decrypts
cargo run --manifest-path src-tauri/Cargo.toml --example backup_probe -- "$env:TEMP/rust.clipsyncbak"
node scripts/verify-backup.mjs decrypt "$env:TEMP/rust.clipsyncbak" interop-pass

# Node encrypts -> Rust decrypts
node scripts/verify-backup.mjs encrypt "$env:TEMP/node.clipsyncbak" interop-pass
cargo run --manifest-path src-tauri/Cargo.toml --example backup_probe -- decrypt "$env:TEMP/node.clipsyncbak" interop-pass
```
