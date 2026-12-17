# ReTube — Design notes

Inherited from `Jisakai/UnityManual` (`src/style.rs`, `chrome.rs`, `main.rs`) and Zed's One Dark overrides.
Same family: translucent acrylic window, One Dark surfaces, `#e61924` accent, Inter UI font, hairline borders.

Dark glass remains the default. Light mode uses pale neutral surfaces, charcoal text and the same crimson accent. Video overlays use light text on black in both themes. The channel picture, name and actions share a 36 px centered row.

## Dark palette (sRGB RRGGBBAA, from Zed settings + UnityManual style.rs)

| Token | Value | Use |
| --- | --- | --- |
| WHITE | `#f2f4f8ff` | headings, active text |
| BODY | `#d5dae3ff` | body text |
| MUTED | `#abb2bfff` | secondary text, icons |
| ACCENT | `#e61924ff` | focus ring, primary, selected markers |
| MINT | `#98c379ff` | success |
| BASE | `#1c20267e` | window base (over acrylic) |
| PANEL | `#1c202675` | sidebar / secondary panels |
| TOOLBAR | `#282c34a1` | top bars |
| TAB_ACTIVE | `#282c34c4` | active tab |
| TAB_BAR | `#1c20266e` | tab strip |
| TILE | `#2c313c80` | cards, inputs |
| HOVER | `#353b48a0` | hover fill |
| ACTIVE | `#3e4451b8` | selected fill |
| RAISED | `#282c34f8` | popovers, dialogs |
| LINE | `#ffffff1d` | 1px borders |
| HAIRLINE | `#ffffff12` | dividers |

Window: `ViewportBuilder::with_transparent(true)` + `DwmExtendFrameIntoClientArea(-1)` + `window_vibrancy::apply_acrylic(Some((28,32,38,22)))`, fallback mica, fallback solid `#1c2026`. `clear_color` = transparent when acrylic active.

## Typography

- UI: Inter (fastframe-fonts `FontSetup`), Regular 15 body, Medium 14 buttons, SemiBold 24 headings, 11 caps with +1.4 letter-spacing.
- Tabular numerals for durations/times where possible.

## Layout

- Left sidebar 232 px (collapsible Ctrl+B): Home, Search, Subscriptions, Playlists, History, Settings. Selected row = `ACTIVE` fill + 3 px ACCENT bar left.
- Top bar (~62 px): tab strip, active-tab URL field (monospace, copy/paste only, read-only selection; drop a youtube URL = new tab/navigate), search bar (persistent except on Settings). Use fastframe `Input`.
- Content: scrollable pane with 1 px `HAIRLINE` edge, no hard header dividers — fade under floating bars.
- Cards: radius 12, `TILE` fill, `LINE` stroke, 16 inner margin. Thumbnails): radius 8, cover-cropped.

## Motion (apple-design, emilkowalski)

- Press: scale/color feedback on pointer-down (instant), commit on release.
- Springs, not eases: damping 1.0, response 0.30–0.40 default for tab switches, sidebar reveal, toast; bounce 0.8 only on momentum gestures (tab drag).
- Animate from current on-screen value; interruptible; never lock input during transitions.
- Seek bar tracks the pointer and commits the exact preview time on release. Fullscreen controls span the bottom edge and fade after 2.4 seconds of inactivity.
- Materials: translucent bars with content scrolling under; blur+scale together on enter ("materialize"); keep text near-white/semibold over translucent surfaces.
- Reduced motion setting: short cross-fades only, no slides/overshoot.
- Hover reveals on rows (e.g. save button) with 120 ms opacity only.

## What NOT to copy from UnityManual

- Dense reader typography (13–15px), inspector-like density. ReTube is a media app: larger thumbnails (16:9), bigger hit targets (min 32 px), title 14–15 px two-line clamp.
