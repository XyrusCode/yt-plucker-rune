# Video Plucker Desktop (Rune) — UI contract

**This file is the canonical design contract for the Rune desktop app.** The
visual language is Stitch's **Cobalt & Obsidian** design system; the full token
tables, screen inventory and mapping live in
[`docs/stitch-design-spec.md`](docs/stitch-design-spec.md).

| | |
|---|---|
| Canonical design source | `docs/stitch-design-spec.md` (Stitch project 2121406605423092015, Cobalt & Obsidian v3.0.0) |
| Implementation | `src-tauri/src/design.rs` (tokens) and `src-tauri/src/ui.rs` (views) |
| Enforced by | CI: `cargo check/test` plus headless `--snap`/`--tree` renders of every seeded scene |
| Product truth | `PRODUCT.md` |

This supersedes the 4.9/4.18 Zorin-era contract, which described a Tauri web
frontend (`src/styles.css`) that no longer exists in this repository. The
mission for this rework is explicit: implement the Stitch design. That is a
recorded deviation from the old anti-card and anti-uppercase rules, not an
accident.

## Principles

1. **Instrument, not document.** Every element is a control, a navigation
   item, or a reading. Nothing decorates.
2. **One accent family, semantic jobs.** Cobalt marks active, primary and
   progress; teal marks live/ready/completed speed; amber marks queued and
   saved; rose marks failure. Status is always a word plus a colour.
3. **Surfaces step, they do not glow.** Obsidian-indigo steps
   (`background → surface-dim → surface → surface-container → surface-container-high`)
   with 1px borders and no gradients. Shadows only for things that float
   (toast, menus, dialogs).
4. **Words over shapes.** A status is a word in a pill. A download's identity
   is its title. Never encode one fact twice.
5. **Everything is reachable by keyboard**, with a visible focus ring.

## Shell

- **Title bar (40 pt):** brand lockup (cobalt tile, wordmark, version chip) on
  the left; engine state on the right. The OS keeps its own window controls.
- **Rail (240 pt):** six destinations in use order (Pluck, Queue, Saved, Files,
  Search, Settings), 40 pt items, active = cobalt container with a cobalt icon
  and a 1px cobalt border. Queue carries an amber count badge. The bottom of
  the rail is a session widget: active transfers, queue length, a progress
  line and the destination folder. Stitch's storage meter is replaced because
  `std` has no cross-platform free-space source and a fake meter is worse than
  none.
- **Page header (64 pt):** destination title plus a tone-coded pill
  ("Transfer hub", counts). Actions live in the view they act on.
- **Content:** 24 pt gutter, cards grouped by section.
- **Status bar (28 pt):** engine dot and word, active count, destination,
  `yt-dlp · ffmpeg`. Always visible.

## Type

Hanken Grotesk (bundled, OFL) for UI; Rune's mono family for URLs, file names,
sizes and speeds. Sizes follow the Stitch ramp: page 20/600, title 15/600,
body 13/400, label 12/500, meta 11/400, section 11/600. Tabular numerals for
anything that ticks. The previous "no uppercase" rule is superseded for section
eyebrows only (Stitch's overline); no other text is uppercased.

## Controls

| Control | Treatment |
|---|---|
| Primary | cobalt fill, white label, 10 pt radius, 40 pt tall |
| Secondary | surface-container fill, outline border, text label |
| Ghost | transparent, secondary label, hover tint |
| Danger | error-container fill, rose label and border |
| Input / select | surface-container fill, outline border, 14 pt radius, 40 pt tall, cobalt focus |
| Toggle / switch | cobalt container when on, surface-container when off |
| Nav item | 40 pt tall, cobalt container when active |
| Row action | 40 pt target, hover tint |

## Content rules

- **Transfers are cards, not a bare table.** Each job shows a media tile, its
  title, a status pill, a progress bar with the percentage, and its actions.
  This is the Stitch grouping, adopted deliberately.
- **Analysis tiles** show the title and status; a duplicate gets an amber
  banner with "Download anyway".
- **Saved** is a list of bookmark cards with site pills; Pluck all is primary.
- **Files** rows carry platform and status pills plus Download again/Remove.
- **Search** results are cards in a wrapping grid; the series detail is an
  inline pane with an episode checklist, never a modal.
- **Settings** is a pill tab row over one card per pane; control rows are
  label + description on the left, control on the right.
- **Empty states name what will fill the space and how to start it.**

## Iconography (recorded deviation)

Rune has no bundled general icon set and this repo ships no icon assets. Media
tiles and controls therefore use a small set of text glyphs (`↓ ≡ ▤ ★ ▶ ✓ ▾`)
until an icon set is vendored. They are never the only label: every tile sits
beside its title, and icon-only controls carry `role`/`label` for
accessibility.

## Accessibility

- 4.5:1 for body text, 3:1 for large text and non-text state indicators.
- Status is a word plus a colour, never colour alone.
- Every icon-only control has a `label`; interactive elements are
  `focusable`.
- 40 pt desktop controls with 24 pt gaps; the app remains usable at the
  920x680 default and its minimum size.
- Tabular numerals for ticking values.

## Motion

150 ms ease-out for hover/press, 250 ms ease-in-out for surfaces. No page-load
choreography. Progress animates linearly.
