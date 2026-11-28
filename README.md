# Video Plucker Rune (Unstable)

> **UNSTABLE EXPERIMENT — DO NOT USE.** This is the native [Rune](https://github.com/anomalyco/rune)
> rebuild of the desktop app. It cannot download videos, cannot fetch saved lists, and cannot
> complete any pluck operation. There is no browser-extension pairing and no
> `yt-plucker://` deep-link integration. Use the stable Tauri app at
> [XyrusCode/video-plucker](https://github.com/XyrusCode/video-plucker) instead.

This repository preserves the Rune experiment for reference. It is versioned separately from
the stable app (`1.x` here, `5.x` there) and every release is marked as a prerelease.

## What is here

- A native GPU-rendered Rust UI (Rune + rune-kit), no webview and no npm dependency.
- The download engine, extractors, ledger, history and backup code, carried over from the
  Tauri app but not wired up to a working UI.
- Packaging for Windows (NSIS), macOS (DMG) and Linux (DEB) under the distinct name
  `yt-plucker-rune` / bundle ID `tech.xyruscode.ytplucker.rune`.

## Releases

Prerelease artifacts are mirrored to
`https://releases.xyruscode.com/desktop-rune/v<VERSION>/`. They are published only for
archival and testing of the UI shell — not for end users.
