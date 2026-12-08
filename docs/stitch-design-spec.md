# Video Plucker (Rune) — Stitch design spec

Status: committed before implementation. This file is the durable record of the
visual rework so the work survives context loss.

## Source

| Item | Value |
|---|---|
| Stitch project | `2121406605423092015` — "COPY of Universal Video Downloader" |
| URL | https://stitch.withgoogle.com/projects/2121406605423092015 |
| Exported screens | 12 (7 desktop 1280x1024, 5 mobile 390x884/911) |
| Design system | **Video Plucker — Cobalt & Obsidian**, version **3.0.0** |
| Iteration used | **Cobalt & Obsidian v3.0.0** — the only design system and iteration present in the project. No "Plucker Noir" or "Vivid Velocity" residue exists in the current screens or tokens; those are historical names. |
| Reference exports | `/tmp/opencode/stitch/screens/*.html`, `/tmp/opencode/stitch/DESIGN.md` (session-local, not committed) |

The desktop screens are the primary reference for this app: Pluck, Queue, Saved,
Files, Discover, Series Detail, Settings. The mobile screens inform component
states only (this is a desktop app; the mobile bottom tab bar is not adopted).

## Rune release

This app is built on **Rune**, Anomaly's native UI framework
(https://github.com/anomalyco/rune). Rune is pre-release: it publishes no tags or
GitHub releases, and its README says to pin a `dev` revision, which is never
rewritten. "Latest stable Rune" is therefore the current head of `dev`,
resolved from Anomaly's official repository at the start of this work:

| Item | Value |
|---|---|
| Branch | `dev` |
| Resolved revision | `554c6fd612efe7aaf74118b2cc256e5b63cd0b98` |
| Previous pin | `67e1dc2b8674e97327dadec2b2f2caa9b9f7115d` |

All `rune`, `rune-kit` and eight `[patch.crates-io]` entries are bumped
together to the resolved revision.

## Design tokens

### Colour (dark, as specified by Stitch)

| Role | Hex |
|---|---|
| background | `#0B0D14` |
| surface | `#171B2B` |
| surface-dim | `#111420` |
| surface-container | `#20263B` |
| surface-container-high | `#2A324D` |
| border | `#262D45` |
| outline | `#343D5C` |
| border-subtle | `#1D2236` |
| text-primary | `#F8FAFC` |
| text-secondary | `#A3B1CC` |
| text-muted | `#6B7A99` |
| primary | `#4F7DFF` |
| primary-hover | `#6891FF` |
| on-primary | `#FFFFFF` |
| primary-container | `#1A2B5C` |
| on-primary-container | `#DBEAFE` |
| secondary (teal) | `#14B8A6` |
| secondary-container | `#113836` |
| on-secondary-container | `#5EEAD4` |
| tertiary (amber) | `#F59E0B` |
| tertiary-container | `#3D2B10` |
| on-tertiary-container | `#FCD34D` |
| error | `#F43F5E` |
| error-container | `#3B1520` |
| success | `#22C55E` |
| success-container | `#123622` |

### Colour (light)

Stitch only mocks the dark theme, but this app has a persisted light/dark theme
setting, so a complete light palette is kept. Values are derived from the same
hues, with text and accents darkened for 4.5:1 contrast on light surfaces:
background `#F4F6FB`, surface `#FFFFFF`, surface-dim `#EDF0F7`,
surface-container `#F1F4FA`, surface-container-high `#E4E9F4`,
border `#DDE3EF`, outline `#CBD3E4`, text-primary `#0F1420`,
text-secondary `#4A5568`, text-muted `#6B7A99`, primary `#2F5FE0`,
primary-container `#E1E9FF`, on-primary-container `#12265C`,
secondary `#0F766E`, tertiary `#B45309`, error `#C0284A`.

### Type

Family: **Hanken Grotesk** (bundled, OFL) for UI; Rune's mono family for URLs,
file names, sizes and speeds. Scale (from Stitch DESIGN.md):

| Token | Size / line / weight |
|---|---|
| display-lg | 48 / 1.2 / 700 |
| headline-lg | 32 / 1.25 / 700 |
| headline-md | 24 / 1.25 / 600 |
| headline-sm | 20 / 1.3 / 600 |
| title-lg | 18 / 1.3 / 600 |
| body-md | 15 / 1.5 / 400 |
| body-sm | 13 / 1.5 / 400 |
| label-lg | 14 / 1.4 / 500 |
| label-md | 13 / 1.4 / 500 |
| label-sm | 12 / 1.4 / 500 |

Numeric text uses tabular figures.

### Space, radius, motion

- Spacing unit 8: 4, 8, 16, 24, 32; content gutter 24 on desktop.
- Radius: 4, 6, 8, 10, 14, 18, full. Cards 18, inputs 14, buttons 10, chips 8, pills full.
- Motion: fast 150 ms ease-out, standard 250 ms ease-in-out.

## Component mapping (Stitch census -> Rune)

| Stitch pattern | Rune implementation |
|---|---|
| Brand lockup + version chip | `brand()` |
| Desktop nav rail item (active pill) | `nav_item()` |
| Queue count badge | part of `nav_item()` |
| Storage widget | `storage_meter()` |
| Page header + status pill + actions | `page_header()` |
| Status bar footer | `status_bar()` (existing) |
| Card container | `card()` |
| Media icon tile | `media_tile()` |
| Primary/secondary/ghost/destructive button | `button()` variants |
| Metadata chip / status pill | `chip()` / `pill()` |
| Progress bar | `progress()` |
| Section eyebrow | `section_title()` |
| Select | `picker()` (existing) |
| Text input / textarea | Rune `text_input` / existing `TextEdit` |
| Toggle | `toggle()` |
| Segmented control | `segmented()` |
| Episode checkbox row | `check_row()` |

## Screen mapping

| Stitch screen | Rune screen | Notes |
|---|---|---|
| Pluck (Desktop) | `pluck_view` | URL card, options strip, active transfers, jobs table. Single/Batch toggle and playlist switch preserved. |
| Queue (Desktop) | `queue_view` | Active / queued / paused rows with the same actions. |
| Saved (Desktop) | `saved_view` | Bookmark cards, Pluck / Queue / remove, Pluck all. |
| Files (Desktop) | `history_view` | Search, grouped rows, play / folder / delete. |
| Discover + Series Detail | `search_view` | Search form, quick sites, results, detail pane, episode checklist. |
| Settings (Desktop) | `settings_view` | Category tabs and the five panes. |

## Deliberate deviations from Stitch

1. **Behaviour is frozen.** Every action, key binding, event and state in
   `ui.rs` is preserved; only presentation changes.
2. **Thumbnails stay where they exist.** Stitch shows icon tiles everywhere
   (only one poster image in the whole project); the app keeps its real media
   rows and adds thumbnails where the data exists.
3. **Light theme is kept** even though Stitch mocks dark only, because the app
   has a persisted theme setting. Values are documented above.
4. **Real version and status data**, not Stitch's mock `v5.1` chip or
   `/home/xyrus/Videos/Plucked/` path.
5. **Desktop only.** The mobile bottom tab bar and mobile-only layouts are not
   adopted.
6. **No CSS/Tailwind artefacts.** Stitch's HTML is a reference, not shipped
   code; the implementation is Rune elements in `src-tauri/src/ui.rs`.

## Accessibility

- Text and UI contrast at least 4.5:1 (3:1 for large text and boundaries).
- Interactive targets at least 48 px (desktop minimum 36 px where dense, with
  padding keeping the hit area 44+).
- Icons that are the only label carry `role`/`label`; decorative glyphs are
  hidden from the accessibility tree where Rune supports it.
- State is never encoded by colour alone: pills carry text, progress carries a
  percentage.
- Keyboard focus is visible and every action is reachable by keyboard.

## Verification

- CI (`cargo check`, `cargo test`, headless renders of the 9 seeded scenes,
  migration check) is the only build authority. No local cargo verification.
- The CI `rune-ui-snapshots` artifact supplies the PR screenshots for each
  reworked screen.
- Unverified until CI runs: final pixel rendering, font loading, all 9 scenes.
