# Contributing

Read [the setup guide](README.md#building-from-source) and run the offline checks before submitting a change. Keep patches focused. Include test coverage or reproducible manual steps. Sanitize logs and screenshots before sharing them.

## Source map

- The window and native backdrop live in src/main.rs and src/backdrop.rs. The window icon and Windows resources share the artwork in src/icon.rs. The build script embeds the icon and version metadata using windres.
- src/ui.rs, src/controls.rs and src/style.rs draw the app and player.
- src/app.rs owns tab state, request routing, image caching and playback recovery.
- src/api.rs handles YouTube responses, recommendations and optional URL resolution.
- src/player.rs handles FFmpeg decoding, buffering and WASAPI audio.
- src/store.rs owns local settings and SQLite. Preserve existing libraries and test migrations with temporary data.

## Checks

Run these commands with the Windows GNU toolchain.

```powershell
cargo fmt --check
rustfmt --edition 2024 --check src/controls.rs src/backdrop.rs
./build.ps1 -Test
```

Live checks are optional and contact YouTube. Use a public test video. For UI changes check both themes, keyboard focus, reduced motion and widths from 820 to 1920 pixels. For playback changes check pause, seek, quality switching, fullscreen, tab changes and a network failure. Report both startup time and any interruptions.

The notes in docs/archive describe the original proposal. The README covers current behavior.
