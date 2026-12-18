# OctoWoW Launcher (`octo-rs`) UI/UX & Replicability Guidelines

This document is the canonical UI/UX specification for **OctoWoW Launcher (`octo-rs`)**. All UI work follows **Iced's Elm Architecture** and supports two themes: **Warcraft** *(default)* and **Modern Solid** *(stock COSMIC Dark/Light)*.

---

## 1. Core Rules (Non-Negotiable)

1. **Replicability ("One Way to Do Things")**
   - Never hardcode user- or machine-specific paths (`/home/...`, `/tmp/...`).
   - All builds and checks must use `--locked` against `Cargo.lock`.
   - `src/core/` and `src/platform/` must remain **100% UI-free** (zero `iced` imports).
   - All styling, colors, radii, and widget theme callbacks live exclusively in [theme.rs](file:///home/me/vscode/octo-rs/src/ui/theme.rs). Views in `src/ui/tabs/`, `src/ui/modals/`, and `src/ui/app.rs` must never construct inline `Color`, `Border`, or `Shadow` style closures.
2. **Iced Elm Architecture**
   - Strictly follow `Model` -> `Message` -> `update` -> `view` -> `subscription`.
   - `view()` must be **pure and synchronous**: zero file I/O, network calls, or state mutation inside `view()`.
   - All async work (HTTP requests, file dialogs, client verification/patching, torrenting, game launching) must run via `iced::Task::perform` or `iced::Task::stream` and report results back via `Message`.
   - Persist preference changes immediately via `self.persist()` inside `update()`.
3. **Dual-Theme Architecture (`Warcraft` & `Modern Solid`)**
   - **Warcraft *(default)*:** Painted background (`default_bg.jpg` or selected artwork) with 10% background-derived surface tinting, warm obsidian surfaces, bronze-gold frames, Warcraft Gold (`#E29F17`) accent, `Goodmountain` display font, `JetBrains Mono` technical/numeric font, and open gold-underlined navigation/branch tabs.
   - **Modern Solid:** Follows System76 COSMIC Desktop UX Guidelines — solid neutral Dark/Light surfaces (default Dark, or System/Light), 0% surface tinting, system accent color, default system sans font everywhere, `1px` neutral borders, and rounded segmented pill bars.

---

## 2. Iced Architecture & Module Layout

- `src/ui/app.rs` — Top-level `OctoApp` state, `Message` enum, `subscription()`, and `view()` shell (frameless header, tab bar, bottom action bar, modal backdrop).
- `src/ui/update/` — Domain-split `update()` message handlers (window/tray, launcher/verify, settings/theme/artworks, addons/mods).
- `src/ui/tabs/` — Primary tab views, each exposing a pure `view(...) -> Element<'_, Message>` function. Sub-tabs use modern Rust layout (`foo.rs` + `foo/bar.rs`).
- `src/ui/modals/` — Overlay dialogs rendered over the dimmed main view.
- `src/ui/widgets.rs` — Shared reusable UI primitives (`circle_btn`, `accent_text`, `setting_row`, `action_row`, etc.).
- `src/ui/tokens.rs` — Single source of truth for shared sizing, typography, icon sizes, spacing, and padding constants (`FONT_*`, `ICON_*`, `SPACE_*`, `PAD_*`).
- `src/ui/theme.rs` — `Palette`, `Radii`, `TABLER_FONT`, `WOW_FONT`, `MONO_FONT`, `icons::*`, `tabler_icon()`, and all `*_style(p: Palette)` functions.
- `src/ui/logo.rs` — Monochrome SVG logos rasterized via `resvg` with runtime accent tinting and subtle drop shadow.
- `src/ui/tray.rs` — System tray integration (`Show` / `Hide` + `Quit`) with theme/accent-aware icon.

### Performance & Rendering Rules
- Default renderer is hardware-accelerated **`wgpu`** (`WGPU_BACKEND=gl` on Linux); **`tiny-skia`** software rendering is supported strictly as an opt-in preference (`software_rendering`).
- Keep `view()` allocations minimal on hot paths; paginate large lists/galleries, pre-resize thumbnails once on disk, and clear off-tab image handles to keep memory usage flat.
- Avoid nested scrollable traps: keep one primary vertical `scrollable` per tab/panel.

---

## 3. Visual Hierarchy & Tokens

Defined in [theme.rs](file:///home/me/vscode/octo-rs/src/ui/theme.rs) via `Palette`:

### Surface Hierarchy
| Token | Role |
|---|---|
| `canvas` | Main window background |
| `panel` | Header, tab strip, modal body, and grouped list container |
| `card` | Individual cards (news posts, addon rows, setting groups) |
| `elevated` | Hover states, dropdown menus, secondary buttons |
| `divider` | `1px` subtle borders separating cards/rows |
| `window_border` | `1px` outer border for frameless window & modal contrast (essential on light themes against light desktop backgrounds) |
| `text_primary` | Headings, active labels, primary values |
| `text_secondary` | Descriptions, subtitles, metadata |
| `text_muted` | Disabled/placeholder hints |
| `accent` | Active tab pill, primary CTA (`Play` / `Install`), active toggles |
| `accent_fg` | WCAG AA contrast-adjusted accent color for standalone links and highlighted text |
| `accent_text` | Contrast-computed foreground text on `accent` fills |
| `danger` | Destructive actions, errors, missing-dependency alerts |

### Corner Roundness (`CornerRoundness`)
All surfaces, cards, controls, and pills derive their radius from `Radii::from_roundness(roundness)`:
- `Square`: `0.0` across all tokens
- `SlightlySquare` (default): `surface: 6.0`, `card: 5.0`, `control: 4.0`, `pill: 4.0`
- `SlightlyRound`: `surface: 12.0`, `card: 10.0`, `control: 8.0`, `pill: 8.0`
- `Round`: `surface: 16.0`, `card: 14.0`, `control: 10.0`, `pill: 999.0`

### Accent Colors & Backgrounds (`AccentMode`)
- **`Octo` (default):** Official OctoWoW purple.
- **`System`:** Live-follows OS theme and accent color (Linux & Windows).
- **`Artwork`:** Extracts and caches dominant accent color from the active background artwork (`artworks/accents.toml`).
- **Presets:** Built-in curated accent presets (`Amber`, `Teal`, `Blue`, `Green`, etc.).
- **Artwork backgrounds:** When a background artwork is active, enforce Dark theme surfaces with subtle translucency so the artwork shows through without losing readability.

---

## 4. COSMIC Component Guidelines

### Frameless Window & Header
- Custom frameless window (`decorations: false`, `resizable: true`) with drag handle on the header bar.
- **Left:** Monochrome SVG logo (`logo.rs`) + stacked title (`OctoWoW` / `Mysteries of Azeroth`) using modular MIT title fonts.
- **Center:** Segmented pill bar for primary tabs using `segmented_bar_style`. Active tab uses `accent` fill with `accent_text`.
- **Right:** Client locale `pick_list`, Settings gear `circle_btn`, and window controls (`Minimize`, `Maximize`/`Restore` icon reflecting actual `is_maximized` state, `Close`).

### Settings & Option Rows
- Group related settings inside `card_container` separated by `1px` `horizontal_rule` dividers.
- Left side: concise title + muted 1-line description. Right side: single control (`toggler`, `pick_list`, `text_input`, or `button`).
- Mutually exclusive options (e.g. `Minimize to tray while playing` vs `Exit launcher on play`) must enforce exclusivity in `update()`.
- Platform-specific controls (e.g. Proton/UMU/Wayland/WOW64 on Linux) must be gated cleanly so Windows builds only show relevant controls.

### Recommended Item Highlighting
- Recommended tweaks, addons, mods, and packs are indicated by **accent-colored title text via `widgets::accent_text` (`p.accent_fg` with subtle drop shadow)** — never add extra prefix glyphs/dots before the name.
- Addon rows include: `?` detail modal trigger, `!` missing-dependency warning (when applicable), external repository link (`LINK_EXTERNAL`), description, and install/update/remove controls.

### Bottom Action Bar
- **Left:** Priority login link + live status / progress feedback.
- **Right:** Secondary `Verify` button + primary `Install` / `Play` / `Cancel` button (and `Live` / `PTR` server toggle in Settings).

---

## 5. Icons & Typography

- **Icon Pack (Mandatory):** Use **exclusively** MIT-licensed **Tabler Icons** (`assets/tabler-icons.ttf`, exposed via `TABLER_FONT`, `icons::*`, and `tabler_icon()` in [theme.rs](file:///home/me/vscode/octo-rs/src/ui/theme.rs)).
- **Forbidden:** Never mix icon fonts (`codicon.ttf`, Material Icons, etc.) and never use raw Unicode symbols or emojis (`●`, `▸`, `★`, `⚙`, `✖`) as UI icons.
- **Sizing:** Use consistent integer sizes (`12`, `14`, `16`, `18`) matching surrounding typography and button dimensions.
- **Typography:** Use the system default sans-serif font for body/UI; use modular MIT title fonts (`assets/fonts/`, default `Azerothian`) for the header brand title; use monospace only for hex/logs/paths where alignment matters.
