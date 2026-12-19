# AGENTS.md

Guidance for coding agents working in this repository (`EmberU`, forked from `Jisakai/Ember`).

## Project Overview

**Ember** is a native Windows x64 desktop YouTube client written in Rust (edition 2024, MSRV 1.98). It runs without a browser engine or YouTube account:

- **UI**: `eframe` / `egui` (Glow renderer) + `fastframe-ui` / `fastframe-fonts` (Inter) + `window-vibrancy` (Windows Acrylic / Mica backdrop).
- **Media**: `ffmpeg-next` (FFmpeg 9.1 shared DLLs) for demuxing/decoding/scaling/resampling + `cpal` (WASAPI) for stereo audio output.
- **YouTube access**: Direct InnerTube JSON API calls via `ureq` (`IOS`, `ANDROID`, `WEB` clients), plus optional local `yt-dlp.exe` fallback for stream recovery.
- **Persistence**: Local SQLite (`rusqlite` bundled) and JSON preferences under `%LOCALAPPDATA%\Ember` (or `%LOCALAPPDATA%\ReTube` when upgrading an existing library).

## Repository & Source Map

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | Entrypoint, `--watch <url>` CLI arg, legacy `ReTube` data dir detection, `eframe` viewport setup. `include!("backdrop.rs")`. |
| `src/backdrop.rs` | Win32 `DwmExtendFrameIntoClientArea` + `window_vibrancy` Acrylic → Mica → Solid fallback. Included by `main.rs`. |
| `src/icon.rs` | Procedural 64-unit supersampled crimson play-badge RGBA generator shared by `build.rs` (ICO) and `main.rs` (window icon). |
| `src/model.rs` | `Page`, `Filters`, `Item`, YouTube URL parsing (`Page::parse`) and formatting (`Page::url`, `time`). |
| `src/store.rs` | `Settings` (`settings.json`), `Store` (`library.sqlite3`: subscriptions, playlists, playlist_items, history, cache), `Profile` (recommendation seeds/affinity), keyword rotation. |
| `src/api.rs` | InnerTube `feed`/`watch`/`related`/`comments`/`home` (personalized + keyword-rotated mix), `Storyboard` spec parsing, `thumbnail` download/decode with safety limits, `yt-dlp.exe` `fallback`. |
| `src/player.rs` | `Player` (FFmpeg + WASAPI): separate `Audio` and `Video` decode threads, bounded `prefetch` packet queues, audio-clock-paced video presentation via `Condvar`, premature-EOF & corrupt-packet detection. |
| `src/app.rs` | `App` and `Tab` state, tab lifecycle/history, `Spring` physics, `mpsc` background job dispatch (`Job`) & `drain()`, LRU texture cache (32 entries, max 3 storyboard sheets), speculative stream recovery. |
| `src/ui.rs` | Main `eframe::App` implementation, keyboard shortcuts, sidebar, tab strip, toolbar/search, responsive card grid, watch page, settings, toasts. `include!("controls.rs")` and `include!("actions.rs")`. |
| `src/controls.rs` | Video transport bar (play/pause, ±10s skip, seek bar with storyboard/chapter preview, quality selector, volume/mute, fullscreen & compact frameless PiP overlays). Included by `ui.rs`. |
| `src/actions.rs` | Item context actions, download trigger, frameless always-on-top PiP viewport, in-app update trigger & event drain. Included by `ui.rs`. |
| `src/polish.rs` | Chapter timestamp parser, GitHub Releases updater (semver check, SHA-256 verification, silent installer & portable self-update). |
| `src/downloads.rs` | Local MP4 download queue powered by `yt-dlp.exe` and offline playback. |
| `src/resume.rs` | Windows DPAPI-protected short-lived resume URL cache. |
| `src/media.rs` | Windows System Media Transport Controls (SMTC) integration. |
| `src/style.rs` | `Palette` (Dark "One Dark" glass & Light "Porcelain"), `apply_theme` (Fastframe + egui visuals), vector icons (`icon`), typography helpers, glass `rim`/`card`/`cover`/`elide`. |
| `build.rs` | Generates `ember.ico` from `src/icon.rs` and compiles `windows.rc` via `windres`. |
| `build.ps1` | Downloads hash-verified FFmpeg 9.1 LGPL shared SDK & `yt-dlp.exe`, runs tests/release build, packages portable ZIP + SHA-256 + `THIRD-PARTY.txt`. |
| `installer.ps1` / `installer.iss` / `test-installer.ps1` | Inno Setup per-user Windows installer build and isolated install/uninstall verification. |
| `.cargo/config.toml` | Sets `FFMPEG_DIR = "target/ffmpeg"`, `LIBCLANG_PATH = "C:/msys64/ucrt64/bin"`, and `BINDGEN_EXTRA_CLANG_ARGS`. |
| `docs/DESIGN.md` | Visual palette tokens, typography, layout metrics, and motion rules. |

## Architecture & Key Invariants

### Concurrency & State Scoping
- **UI thread** owns `App` and calls `drain()` at the start of every frame (`App::draw`). Never block the UI thread on network, SQLite heavy work, or FFmpeg I/O.
- **Tab-scoped replies**: Every navigation increments `App.serial` and assigns it to `Tab.id`. Background `Job` replies and thumbnail `Bitmap` replies carry that `id` and are discarded in `drain()` if the tab was closed or navigated away.
- **Player threads**: `Player::start` spawns two decode threads (`Audio`, `Video`), each spawning a `prefetch` reader thread. Dropping `Player` sets `Shared.stop` and wakes `clock_tick` so all threads exit promptly (FFmpeg interrupt callback checks `stop`).
- **A/V sync**: The WASAPI audio callback advances `State.clock` and notifies `clock_tick`. Video frames wait on `clock_tick` before presenting. `video_horizon` pauses audio if video stalls so audio does not run away.

### Stream Resolution & Recovery
- `api::watch` tries InnerTube clients (`IOS`, `ANDROID`, `WEB`, starting with the last working client in `WORKING`) and verifies range accessibility (`accessible`).
- Shorts and livestreams are intentionally excluded (`api::excluded`, `Page::parse`, and `/shorts/{id}` HEAD check for videos ≤ 180s).
- If `prefs.fallback` is enabled and a direct stream's prefetch hits a read error (`Player::read_failed`), `App::drain` triggers `prepare_recovery` in the background to populate `Tab.backup` via `yt-dlp.exe` without interrupting remaining buffered frames.

### Persistence & Compatibility
- `Settings` uses `#[serde(default)]` and writes atomically via `settings.tmp` → rename, debounced by 350ms in `App::draw` and flushed on `Drop`.
- New settings fields must have sensible defaults in `Settings::default()` so existing `settings.json` files load cleanly.
- SQLite schema changes in `Store::open` must preserve existing user libraries (`subscriptions`, `playlists`, `playlist_items`, `history`, `cache`) and be tested with temporary directories.

### UI & Design Rules
- Keep both **Dark** and **Light** themes working (`Palette::for_ui(ui)`), plus solid background mode (`prefs.solid`) and reduced motion (`prefs.reduced`).
- Video player overlays (`controls.rs`, fullscreen title, duration badges) always use light text on dark translucent backing in both themes.
- Minimum window size is `820 × 520`; UI changes should be verified across widths from `820` to `1920` px.
- Prefer `std::mem::take` / returning slices (like `results_grid`) over cloning large item lists every frame.

### Security & Safety Guardrails
- Keep FFmpeg `protocol_whitelist` restricted to `https,tls,tcp,crypto`.
- Validate `https://` scheme on stream, thumbnail, and storyboard URLs.
- Keep `image::Limits` bounded in `api::thumbnail` to prevent decompression bombs.
- Keep `build.ps1 -Public` path-remapping clean (no local user profile paths embedded in release binaries).

## Build, Format & Test Commands

The upstream build and CI (`.github/workflows/windows.yml`) target **`stable-x86_64-pc-windows-gnu`** with MSYS2 under `C:\msys64` (`mingw-w64-x86_64-gcc`, `mingw-w64-x86_64-binutils` for `windres`, `mingw-w64-ucrt-x86_64-clang` for `libclang`).

### Formatting (always run both!)
Because `src/controls.rs`, `src/actions.rs`, and `src/backdrop.rs` are loaded via `include!`, `cargo fmt` does **not** check them automatically:
```powershell
cargo fmt --check
rustfmt --edition 2024 --check src/controls.rs src/actions.rs src/backdrop.rs
```

### Offline Tests & Portable Build
```powershell
.\build.ps1 -Test
```
Runs `cargo test --locked --release`, `cargo build --locked --release`, and packages `target/Ember-Windows-x64.zip`.
- Existing offline unit/UI tests:
  - `model::tests::links` — URL parsing & round-tripping
  - `store::tests::keywords`, `store::tests::library` — keyword rotation, SQLite CRUD, settings persistence
  - `api::tests::excludes`, `api::wider_topics_get_space` — Shorts/live filtering, Home feed mixing
  - `app::tests::watch_replies_are_scoped_to_their_tab_and_load` — async reply scoping & speculative recovery
  - `ui::tests::shell_and_navigation` — headless `egui` layout/theme/controls/context-menu regression checks across 820–1920px

### Optional Live & Soak Tests (hits YouTube & default WASAPI device at 0 volume)
```powershell
.\build.ps1 -Live
```
For extended soak testing:
```powershell
$env:RETUBE_SOAK_SECONDS = 120; .\build.ps1 -Live
```

### Installer & Public Release
```powershell
.\build.ps1 -Public -Test
.\installer.ps1
.\test-installer.ps1
```

## Working Guidelines

- Keep `Cargo.lock` up to date if dependencies change (`build.ps1` passes `--locked`).
- When modifying UI: verify both Dark & Light themes, keyboard focus/shortcuts, reduced motion, and 820–1920px widths (add assertions to `ui::tests::shell_and_navigation` where appropriate).
- When modifying playback: test play/pause, seek, quality switching, fullscreen, tab switching, and stream recovery.
- Check `docs/DESIGN.md` before introducing new colors, spacing, or motion patterns.
