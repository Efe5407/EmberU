<img src="docs/icon.png" alt="" width="52" align="left">

# ReTube

A lightweight Windows x64 desktop player for YouTube. Search and watch videos in tabs, keep a local library and resume where you left off. No account or browser engine is required.

**Preview software** · Built with Rust, egui, Fastframe, FFmpeg and WASAPI. ReTube is an independent project and has no affiliation with YouTube. Playback uses unofficial interfaces that can change without warning.

## Running the portable build

Extract the entire portable ZIP to a fresh folder, then open **retube.exe** inside it. If a SHA-256 file accompanies your download, compare it with the output of Get-FileHash in PowerShell. Keep the FFmpeg DLLs beside the executable. No installer is required. To start with a specific video, run the following command from the extracted folder.

```powershell
.\retube.exe --watch 'https://www.youtube.com/watch?v=aqz-KE-bpKQ'
```

## Using ReTube

- Search for a video or channel, or use the clipboard button to open a YouTube link in the current tab.
- Click the channel picture or name beneath a video to browse its uploads. Right-click the address for clipboard options, a tab to duplicate or close it, or a video or channel to open it in a new tab or copy its link. Right-click the player for playback controls. Click a video or channel with the middle mouse button to open a new tab.
- Switching tabs stops decoding and preserves the position. Press Play to resume after returning. Use the circular arrows to skip ten seconds.
- Hover or drag on the timeline for a timestamp and, when YouTube provides a storyboard, a scene preview. Seeking keeps the last frame visible with a loading spinner.
- Click the resolution beside fullscreen to select a quality for this video. Auto uses your Settings limit. Switching resolution retains the current position and pause state while the new stream loads.
- A thin full-width strip at the bottom of fullscreen fades during playback and returns when the pointer moves.

| Shortcut | Action |
| --- | --- |
| Ctrl+K or Ctrl+F | Focus search |
| Ctrl+V | Open a YouTube link in a new tab |
| Ctrl+Shift+V | Paste text in the focused field |
| Ctrl+T / Ctrl+W | Open / close a tab |
| Ctrl+B | Show or hide the sidebar |
| Alt+Left / Alt+Right | Back / forward |
| Space | Play or pause |
| M | Mute or restore volume |
| Left / Right | Seek by five seconds |
| F / Esc | Toggle / leave fullscreen |

## Settings

Choose **Dark** or **Light**, reduce motion or switch to a solid background. Dark glass is the default. Windows may substitute Mica or a solid background when acrylic is unavailable.

The automatic quality limit ranges from 360p to Best. Start with 720p if playback struggles. Settings apply to newly opened videos. A manual selection in the player changes only that video.

Use **Save watch history and resume positions** to control future recording and automatic resume. Turning it off keeps existing entries. **Clear watch history** asks for confirmation and removes stored positions while preserving subscriptions and playlists. Reopen Home to refresh suggestions. Watching again with history enabled creates new entries.

## Local library and recommendations

Subscriptions, playlist membership, ordering and watch positions live in `%LOCALAPPDATA%\ReTube\library.sqlite3`. Preferences live in `settings.json` alongside it. Subscribing affects this PC only. Comments are read-only.

Home shows unfinished videos and uses up to three recently watched videos from distinct channels to request related suggestions. Home alternates these with daily rotating searches for game development, sandbox and survival gameplay, and broader gaming interests such as indie games, modding and challenge runs, with up to two results per channel. Local ranking accounts for recurring channels, recency, overlap between suggestions, and previously watched IDs from the last 500 history entries. To disable this, uncheck **Use my watch history for Home recommendations** in Settings and refresh Home. YouTube receives individual video IDs, search terms and network requests. ReTube does not upload the database.

Before you build up a watch history, Home uses the wider gaming mix. With personalization off, Home tries the anonymous YouTube feed, then a weekly search sorted by views. InnerTube is unofficial. Results, formats and availability can change. Age-restricted or sign-in-only videos may fail. Shorts and livestreams are intentionally excluded. If a stream expires, refresh the tab.

The optional yt-dlp resolver is off by default. If playback fails, use **Use yt-dlp for this video** to resolve that video once. Enable **Recover failed streams automatically** in Settings to allow recovery when a stream is unavailable or a media request fails. When a buffered request fails, recovery can begin while remaining frames play. A delay is still possible, especially after a seek. It runs locally to find media URLs. Some videos may require a JavaScript runtime such as Node on PATH. The 1080p default limits resolution, and the format may be lower depending on availability.

## Building from source

Use PowerShell 7. The tested setup uses Rust stable for `x86_64-pc-windows-gnu`, MSYS2 MinGW64 GCC and binutils (windres), UCRT64 libclang, PowerShell, curl and tar. The paths in `build.ps1` and `.cargo/config.toml` assume MSYS2 under `C:\msys64`. The build script downloads pinned FFmpeg and yt-dlp artifacts, verifies SHA-256 hashes, and packages the Windows release under `target`.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --component rustfmt
rustup override set stable-x86_64-pc-windows-gnu
.\build.ps1 -Test
```

Install mingw-w64-x86_64-gcc, mingw-w64-x86_64-binutils and mingw-w64-ucrt-x86_64-clang using MSYS2 pacman. Run the commands above from the repository root. The portable ZIP and SHA-256 checksum appear under target. If the previous executable is running, pass a different output folder name with -Package ReTube-Next.

For a distributable build, use `./build.ps1 -Public -Test` in a fresh PowerShell 7 session. This recompiles with Rust source path remapping and checks the executable for the current Windows profile path. See [the checklist](docs/RELEASING.md) before publishing.

Use `-Live` instead of `-Test` to include network integration tests and muted playback on the default audio device. For a longer headless playback check, set the RETUBE_SOAK_SECONDS environment variable to 120 before running the live suite. It reports frame gaps and exercises recovery, texture updates and history using a temporary library. The live checks depend on YouTube availability and public test videos.

## Project

See [Contributing](CONTRIBUTING.md), [security reporting](SECURITY.md) and the [release checklist](docs/RELEASING.md). The ReTube code is licensed under [Apache-2.0](LICENSE). Third-party components retain their own terms.

## Credits

Window setup and theme helpers are adapted from [UnityManual](https://github.com/Jisakai/UnityManual) with changes for ReTube. See LICENSE-UnityManual.txt. The One Dark palette has a crimson accent and neutral glass highlights. Interaction design references [Apple Design](https://github.com/emilkowalski/skills/tree/main/skills/apple-design).

The portable build uses [FFmpeg shared libraries](https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/tag/autobuild-2026-12-16-13-58) from [FFmpeg source](https://github.com/FFmpeg/FFmpeg/tree/c00b149001) and the separate [yt-dlp executable](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.12.12). See the corresponding upstream projects for build details, source and licenses.

The portable package includes the Rust dependency inventory and available license files in THIRD-PARTY.txt. LICENSE-yt-dlp-source.txt covers the upstream source. The packaged executable includes additional dependencies. See [yt-dlp licensing](https://github.com/yt-dlp/yt-dlp#licensing) and the [FFmpeg build scripts](https://github.com/FFmpeg-Builds/FFmpeg-Builds).
