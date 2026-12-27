# CursorFlux · Native Rust

[![Download latest release](https://img.shields.io/badge/download-v4.3.0-35c9bd)](https://github.com/TeePock/CursorFlux/releases/latest)

**English** · [Русский](README.ru.md) · [Deutsch](README.de.md) · [Українська](README.uk.md) · [Español](README.es.md)

Customize all 17 Windows pointers, choose a color and shape, and preview a fading trail or a ring that follows your mouse. CursorFlux runs on Windows 10 and 11 x64 without .NET.

[![CursorFlux 4.4.0 preview with the ION trail, pointer library and motion controls](docs/screenshots/en-125.png)](docs/screenshots/en-125.png)

> Preview build **4.4.0** adds My packs, ZIP export, independent motion, English controls, keyboard navigation and a first-run preview. Updates use system curl and GitHub release digests. The download instructions below refer to the public 4.3.0 release.

## Download and run

1. Open [Releases](https://github.com/TeePock/CursorFlux/releases/latest).
2. Download `CursorFlux-4.3.0-rust-win-x64.zip` (or the latest version) from **Assets**, not the source-code archive.
3. Extract the ZIP into its own folder and launch `CursorFluxRust.exe`.

[Download v4.3.0 directly](https://github.com/TeePock/CursorFlux/releases/download/v4.3.0/CursorFlux-4.3.0-rust-win-x64.zip) · [SHA-256 checksum](https://github.com/TeePock/CursorFlux/releases/download/v4.3.0/CursorFlux-4.3.0-rust-win-x64.zip.sha256)

No installer, Rust, Cargo, .NET or administrator privileges are required for normal use. The application interface in 4.3.0 is currently in Russian; the documentation translations do not change the UI language.

| ORBIT ring and click pulse | Assign CUR and ANI files to 17 pointers | Startup and interface scale |
| --- | --- | --- |
| [![ORBIT ring and click pulse](docs/screenshots/orbit.png)](docs/screenshots/orbit.png) | [![Assign CUR and ANI files to 17 pointers](docs/screenshots/import.png)](docs/screenshots/import.png) | [![Startup and interface scale](docs/screenshots/ensettings-125.png)](docs/screenshots/ensettings-125.png) |

## Features

- Per-monitor 4K/2K scaling (Auto or 100–200%), draggable library scrollbar and a five-second update notice.
- **ION:** minimalist pointer with a smooth, fading trail and no glow.
- **ORBIT:** responsive inertial ring with bounded lag, adjustable response and a click pulse.
- All 17 Windows cursor roles, animated loading indicators, live previews on light and dark backgrounds.
- Detect installed schemes; import `.cur`, `.ani`, ZIP archives and folders.
- Customize colors (including HEX), shapes, size, thickness, smoothing and motion.
- Independent rendering thread keeps the motion effect responsive during window dragging.
- Optional startup and persistent cursor selection; restore the original system cursor with one click.

Static cursor shapes can remain after completely closing CursorFlux if persistence is enabled. The ION trail and ORBIT ring require the application to remain running; enable startup if desired. Closing the studio window normally minimizes to the tray.

## Updates

Use the update button at the top of the app to check for a newer stable tag. The current updater needs **Git for Windows**; the repository is public and does not require GitHub sign-in for downloading. It retrieves the tagged ZIP, checks SHA-256, backs up the old executable and then replaces and relaunches it. Your settings and imported packs remain. Automatic installation is not required: you can also download the new ZIP manually.

## Build and test

Windows x64, stable Rust (GNU Windows target).

```powershell
cd Rust
cargo build --release --locked
cargo test --release --locked
```

- `CursorFluxRust.exe --self-test`: checks cursor files, UI, independent rendering and catalog without changing the active system scheme.
- `CursorFluxRust.exe --test-live`: temporarily applies ION/ORBIT and restores all 17 Windows entries. Do not run alongside another active instance.
- `CursorFluxRust.exe --restore`: restores the previous cursor from the saved backup after the application has closed.

The implementation is in [Rust/src](Rust/src): `model.rs` (schemes), `art.rs` (CUR/ANI), `overlay.rs` (motion), `studio.rs` (UI), `updater.rs` (updates) and `main.rs` (entry point and tests). The historical C# implementation remains in `legacy-csharp`, not in the default branch.

Releases use stable `vX.Y.Z` tags and keep the ZIP and its checksum under `Release/` for the in-app updater, in addition to downloadable GitHub Release assets.
