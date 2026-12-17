# ReTube — Specification

A standalone, ad-free, account-free YouTube desktop player for Windows. Built in Rust with egui + fastframe-ui.
Single source of truth for behaviour. Visual rules live in `docs/DESIGN.md` (copied from UnityManual / Zed One Dark).

## Goals

- Native Windows desktop app, single `.exe`, no installer required.
- As low RAM as possible while Unity + IDE are open. Design rules, not a number: no webview, one decode pipeline, capped thumbnail LRU, free textures on tab close.
- No ads (structural: the player API response carries no ad breaks), no login, no accounts, no cookies.
- Local-only library: subscriptions, playlists, history live on this machine (SQLite).
- Browser-like tabs: multiple YouTube pages open at once, each with its own back/forward stack and a tiny URL field (paste a YouTube link → go; copy the current link). Not a general-purpose browser.
- Persistent search bar (hidden only on Settings).
- Watch: search (videos + channels, filters), channel page with in-channel search, read-only comments, descriptions, playlists, recommendations (non-critical), history with resume position.

## Non-goals (explicitly out)

- Shorts: not shown anywhere, excluded from search/channel/recommendation feeds, no player support.
- Livestreams: excluded from results and not playable.
- Login, cookies, sign-in, uploads, notifications, extensions, like/dislike, commenting, subscribing on YouTube, playlist editing beyond local add/remove/reorder.
- Mac/Linux. Windows only, forever.

## Architecture

```
src/
  main.rs        entry, CLI (--watch URL opens a tab with that video), window setup, acrylic backdrop
  app.rs         App state, tabs, navigation
  style.rs       palette + fastframe theme (from UnityManual)
  api/           InnerTube client: search, video, comments, channel, playlist, recommendations
  player/        pure-Rust playback: demux → decode (FFmpeg via ffmpeg-next) → audio (cpal/WASAPI) + video frames → egui texture
  store/         SQLite: subscriptions, playlists, playlist_items, history, watch_positions, cache; settings.json
  ui/            views: home, search, channel, watch, library(playlists/subscriptions/history), settings, tabs chrome
```

### Player (Option A — full Rust, owner's decision)

- Decode: `ffmpeg-next` (FFmpeg libavcodec/libavformat/libswresample DLLs shipped next to the exe).
- Audio: `cpal` (WASAPI shared mode), f32 stereo, 48 kHz target.
- Video: decoded frames → RGBA → `egui::TextureHandle` uploaded on the render thread; drop frames when behind (never queue).
- A/V sync: audio clock is master. Video frame due when `pts <= audio_clock + 5ms`; audio buffer ~120 ms; seek flushes both. Initial sync offsets from container start_time.
- DASH: video-only and audio-only streams opened as two demuxers driven by one clock; pick lower of the two durations as end.
- Formats: prefer progressive `mp4` where available, else DASH; cap 1080p default (setting: 720p/1080p/best) to save RAM/CPU.
- One active playback at a time: switching tabs pauses the player and keeps the position; only the focused tab decodes.
- Last resort: `yt-dlp.exe` (bundled, opt-in fallback) only resolves stream URLs, never plays.

### YouTube API

- Own thin InnerTube client (HTTP JSON, no SDK). Client selection at runtime: try working clients in order, on 403/error fall through, record working client.
- Bundled `yt-dlp.exe` as resolver fallback when InnerTube returns no playable formats.
- Filters: exclude Shorts (`/shorts/` URLs, `reelWatchEndpoint`) and live (`isLive`, `LIVE` badges, `liveBroadcastDetails`) from all lists.

## UI

- Window: starts maximized, translucent acrylic backdrop, One Dark palette.
- Left sidebar: Home, Search (focused by hitting the search bar), Subscriptions, Playlists, History, Settings.
- Top: tab strip (browser-like: new tab, close, drag-order later, middle-click close) and the URL field for the active tab — copy/paste only. Persistent search bar sits in the top bar on every tab except Settings.
- Pages per tab: Home (recommendations feed, optional), Search results (All/Videos/Channels, filters: upload date, duration, sort), Channel (videos + in-channel search, subscribe/unsubscribe), Watch (player, title, channel, description, save to playlist, comments read-only, recommendations list), Playlist, Subscriptions, History, Settings.
- Motion (from apple-design skill): press feedback on pointer-down, critically damped springs (damping 1.0, response 0.3–0.4) for tab indicator/panels, no bounce without momentum, reduced-motion setting, translucent bars over scrolling content, scroll-edge fade not hard divider, 1:1 tracking for seek bar drag with velocity handoff.

## Persistence

- SQLite (`rusqlite`, bundled): `subscriptions`, `playlists`, `playlist_items`, `history` (video, title, channel, watched_at, position_sec, duration_sec), `cache` (json blobs w/ expiry).
- `settings.json` in `%LOCALAPPDATA%/ReTube`: window, volume, max quality, reduced motion, client override.

## RAM budget rules

- Thumbnails: only for visible rows, decoded to ≤ 320 px wide, LRU capped (default 60 textures), freed when tab closes.
- Comments: paged fetch, plain text, no avatars unless cheap.
- No background polling; refresh only on demand/visibility.
- No image caching on disk beyond SQLite metadata.

## Links in and out

- No URL-protocol handler and no userscript. YouTube links arrive by manual copy/paste into a tab's URL field.
- A tab's URL field (copy/paste only) accepts any youtube.com / youtu.be / music.youtube.com link and extracts the video, channel or playlist id; a pasted non-YouTube link gives a subtle red flash/shake in the field.
- Ctrl+V pressed anywhere in the app with a YouTube link on the clipboard opens it in the new tab (Ctrl+Shift+V stays plain paste in fields).

## Milestones

- M0: scaffold + style + window, tabs shell, sidebar, search bar.
- M1: API client — search (videos/channels + filters), video details, comments, channel videos, in-channel search.
- M2: Player — audio + video sync, seek, volume, quality cap, fullscreen-ish watch page.
- M3: Library — subscriptions, playlists, history/resume, SQLite.
- M4: Home recommendations, `--watch URL` CLI, release build.
