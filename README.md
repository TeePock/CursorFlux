# CursorFlux · Native Rust

[![Download latest release](https://img.shields.io/badge/download-v4.6.1-35c9bd)](https://github.com/TeePock/CursorFlux/releases/latest)

**English** · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Українська](README.uk.md) · [Español](README.es.md)

Customize all 17 Windows pointers on Windows 10 and 11 x64. Pick a built-in design, import a pack, or try a click effect in the preview before applying it.

[Download v4.6.1 directly](https://github.com/TeePock/CursorFlux/releases/download/v4.6.1/CursorFlux-4.6.1-rust-win-x64.zip) · [SHA-256 checksum](https://github.com/TeePock/CursorFlux/releases/download/v4.6.1/CursorFlux-4.6.1-rust-win-x64.zip.sha256) · [Release notes](https://github.com/TeePock/CursorFlux/releases/tag/v4.6.1)

## Create a cursor in 4.6.1

Select any of the 17 pointer roles and click **Editor**. Drop a PNG into CursorFlux or click **New** for a blank 64 × 64 canvas.

Drop a GIF or several PNGs into the editor. Use **+ PNG** to append frames, **Ctrl + ← / →** to reorder them and the speed controls to play at 25–400%. All frames share one hotspot. Save up to 360 frames in a pack or export the animation as **ANI**.

[![Cursor editor with a pixel grid, drawing tools and previews on light and dark backgrounds](docs/screenshots/en-animation.png)](docs/screenshots/en-animation.png)

Use **Fill** and right-click a solid background to clear it. Select **Hotspot** and click the pixel that should register a click. Check the previews, then choose **Save as new pack → Apply**. The original pack stays intact.

Export a PNG or a Windows CUR file with 32, 48 and 64 px images. PNG input supports up to 32 MB and 25 megapixels.

## 10 new animated pointers

[![PRISM, FOCUS, RIBBON, GLIDER, PIXEL, SALEM, KOI, SLIME, DART and NOVA moving and reacting to clicks](docs/screenshots/motion.gif)](docs/screenshots/motion.gif)

In **4.5.1**, sharp turns leave the previous trail in place. Both sides of DART share one tip. Select **No trail** to keep just the click animation, then use **Test click** to preview it. [See the controls](docs/screenshots/en-dart-no-trail.png).

In **Motion**, each new pointer has its own click animation. Try SALEM’s paw or NOVA’s starburst, switch to **Flash**, **Ripple** or **Sparks**, or turn clicks off. PIXEL starts with a small flash. Set the duration from 150 to 650 ms and press **Test click**.

## 6 new classic arrows

**Classic** keeps the familiar Windows pointers for text, links and resizing wherever available. The arrow has no trail or click animation by default. You can enable clicks alone and change the accent on EDGE or NOTCH.

[![PURE, INK, SLIM, SOFT, EDGE and NOTCH at 32, 48 and 64 px on light and dark backgrounds](docs/screenshots/classic.png)](docs/screenshots/classic.png)

<details>
<summary>Earlier releases</summary>

**4.5.7** shows release notes in a dark window without the Windows chime. Press Esc or Enter to close it.

**4.5.6** checks for updates on startup. To install them without confirmation, choose **Settings → Enable auto-install**. CursorFlux shows the release notes after updating. Reopen them under **Settings → What’s new**.

**4.5.5** adds a screen eyedropper and an RGB palette. Click the color rectangle to mix a shade or the eyedropper to sample a screen pixel. Esc cancels. Hover over **ⓘ** or use Tab for help.

</details>

## Download and run

1. Open [Releases](https://github.com/TeePock/CursorFlux/releases/latest).
2. Download `CursorFlux-4.6.1-rust-win-x64.zip` (or the latest version) from **Assets**, not the source-code archive.
3. Extract the ZIP into its own folder and launch `CursorFluxRust.exe`.

No installer, Rust, Cargo, .NET or administrator privileges are required for normal use.

**Already using 4.5.7?** Select **Check for updates** in the title bar.

## Inside CursorFlux

[![CursorFlux 4.5.1 with NOVA selected and the click animation controls visible](docs/screenshots/en-125.png)](docs/screenshots/en-125.png)

| ORBIT ring and click pulse | Assign CUR and ANI files to 17 pointers | Startup and interface scale |
| --- | --- | --- |
| [![ORBIT ring and click pulse](docs/screenshots/en-orbit.png)](docs/screenshots/en-orbit.png) | [![Assign CUR and ANI files to 17 pointers](docs/screenshots/en-import.png)](docs/screenshots/en-import.png) | [![Startup and interface scale](docs/screenshots/ensettings-125.png)](docs/screenshots/ensettings-125.png) |

## Features

- Per-monitor 4K/2K scaling (Auto or 100–200%), draggable library scrollbar and a five-second update notice.
- **ION** — minimalist pointer with a smooth, fading trail and no glow.
- **ORBIT** — responsive inertial ring with bounded lag, adjustable response and a click pulse.
- All 17 Windows cursor roles, animated loading indicators, live previews on light and dark backgrounds.
- Detect installed schemes and import `.cur`, `.ani`, ZIP archives and folders.
- Customize colors (including HEX), shapes, size, thickness, smoothing and motion.
- Independent rendering thread keeps the motion effect responsive during window dragging.
- Optional startup and persistent cursor selection. Restore the original system cursor with one click.

With persistence enabled, static pointers stay in place after you exit. Leave CursorFlux running in the system tray for motion and click effects. Closing the studio window normally minimizes it to the tray.

## Updates

Starting with 4.4.0, CursorFlux uses Windows curl to download updates and verifies the SHA-256 digest published by GitHub. Git is no longer required. To upgrade from 4.3.0 without Git, close CursorFlux, extract the new ZIP and run CursorFluxRust.exe.

## Build and test

Windows x64, stable Rust (GNU Windows target).

```powershell
cd Rust
cargo build --release --locked
cargo test --release --locked
```

- `CursorFluxRust.exe --self-test` — checks cursor files, UI, independent rendering and catalog without changing the active system scheme.
- `CursorFluxRust.exe --test-live` — tests ION, ORBIT, SALEM and EDGE, then restores all 17 Windows entries. Do not run alongside another active instance.
- `CursorFluxRust.exe --restore` — restores the previous cursor from the saved backup after the application has closed.

The code lives in [Rust/src](Rust/src). See [motion.rs](Rust/src/motion.rs) for animations and [classic.rs](Rust/src/classic.rs) for the native arrows. The original C# implementation is on the `legacy-csharp` branch.

Releases use stable `vX.Y.Z` tags and keep the ZIP and its checksum under `Release/` for the in-app updater, in addition to downloadable GitHub Release assets.
