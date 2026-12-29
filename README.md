# AetherPlay

[![CI](https://github.com/IamSRC12/AetherPlay/actions/workflows/ci.yml/badge.svg)](https://github.com/IamSRC12/AetherPlay/actions/workflows/ci.yml)
[![Latest Release](https://img.shields.io/github/v/release/IamSRC12/AetherPlay?style=flat-square)](https://github.com/IamSRC12/AetherPlay/releases/latest)
[![License](https://img.shields.io/github/license/IamSRC12/AetherPlay?style=flat-square)](LICENSE)

An ultra-lightweight, native Windows 11 desktop video player built with **Tauri v2 (Rust)**, **Svelte 5 (Runes)**, **Tailwind CSS v4**, and **libmpv / FFmpeg D3D11VA**.

- **[Download Latest Release (`v1.1.0`)](https://github.com/IamSRC12/AetherPlay/releases/latest)** · [Architecture Dossier](ARCHITECTURE_DOSSIER.md) · [Changelog](CHANGELOG.md) · [MIT License](LICENSE)


## Screenshots

![AetherPlay Homescreen](assets/preview.png)

| Command Palette (`Ctrl+K`) | 7-Tab Settings Inspector (`Ctrl+,`) |
| :---: | :---: |
| ![AetherPlay Command Palette](assets/preview-command-palette.png) | ![AetherPlay Settings Drawer](assets/preview-settings.png) |

## Architecture & Feature Overview

```mermaid
flowchart LR
  UI["Svelte 5 (Runes) HUD\nTransparent WebView2"] <-->|"tokio::mpsc (256)\n15 Hz OSD / 0 Hz idle"| CORE["Rust / Tauri v2 Core\nstore (SQLite WAL) · config · dsp"]
  CORE --> MPV["libmpv-2.dll\nD3D11VA / WS_POPUP Surface"]
  CORE --> THUMB["FFmpeg Thumbnail Worker\n64-entry LRU Cache"]
```

| Layer / Feature | Implementation | Notes |
| --- | --- | --- |
| **Desktop Shell** | Tauri v2 (Rust) + Svelte 5 (Runes) + Tailwind CSS v4 | Frameless Windows 11 window, Mini Player & drag-and-drop |
| **Video Pipeline** | `libmpv-2.dll` (`gpu-next`/`gpu`, `d3d11va` with `qsv`/`dxva2`/`sw` fallback) | Unowned `WS_POPUP` D3D11 surface below WebView2 HUD |
| **Audio DSP** | 5-Band Parametric RBJ Biquad EQ + 200% boost + soft-knee limiter | Night-Mode compressor, WASAPI Shared/Exclusive, audio delay sync |
| **Playback Parity** | Keyboard shortcuts (rebindable), Space-hold 2x boost, A-B loop, frame step | Audio/subtitle track switching, external `.srt`/`.ass`/`.vtt` subtitles |
| **Persistence** | SQLite (`WAL`) via `rusqlite` + JSON config | Saves recents, pins, resume positions, pinned folders & auto-next queue |
| **Thumbnails & Glow** | Single-slot FFmpeg worker + 64-entry LRU RAM cache (~11.3 MB) | Non-blocking hover scrub previews & 0.5 Hz ambient edge sampling |
| **IPC & Efficiency** | `tokio::mpsc` (256 slots) with 15 Hz OSD emission | Drops periodic polling to 0 Hz when controls auto-hide |

## Architecture Highlights (Grounded in [ARCHITECTURE_DOSSIER.md](ARCHITECTURE_DOSSIER.md))

- **Zero-Copy D3D11 `WS_POPUP` Surface Pipeline:** Dynamically binds `libmpv-2.dll` (`--vo=gpu-next,gpu`, `--gpu-api=d3d11`, `--d3d11-flip=yes`, `--hwdec=d3d11va` with `qsv`/`dxva2`/`sw` fallback) to an unowned `WS_POPUP` video surface (`WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`) synchronized directly underneath Tauri v2's transparent WebView2 HUD so DirectComposition transparency never obscures video output.
- **Isolated Keyframe Thumbnail Worker:** Separate single-slot coalesced background worker (`-skip_frame nokey` + `-ss` fast backward seek) scaling keyframes to `280×158` into a bounded **64-entry LRU RAM cache** (~11.3 MB max). Rapid hover scrubbing overwrites pending requests so playback never stalls. Ambient edge glow samples corner colors at `0.5 Hz` via FFmpeg when enabled.
- **Async Lock-Free IPC & 0 Hz Idle Polling:** Non-blocking `tokio::mpsc` command channel (`256` slots) emits coalesced `15 Hz` state snapshots while the OSD is visible and drops periodic UI polling to `0 Hz` when controls auto-hide.
- **Float32 Audio DSP (200% Boost + 5-Band Parametric EQ):** RBJ biquad filter cascade (`80 Hz` Low Shelf, `250 Hz` / `1 kHz` / `4 kHz` Peaking, `12 kHz` High Shelf), software amplification up to `200%`, Night-Mode dynamic compressor, and soft-knee `tanh` limiter routed to WASAPI Shared/Exclusive output via `libmpv` `lavfi` filters.
- **Minimalist Homescreen & 7-Tab Inspector (`Ctrl+,`):** Continue Watching hero card, time-grouped Recents with right-click context menu, Smart Local Library with sequential episode detection, Audio Studio view, Mini Player, `Ctrl+K` Command Palette (LAN/SMB/DLNA/HLS streams), and searchable 7-tab settings.

### Known Limitations
- **DLNA / Cast:** SSDP device discovery lists active LAN MediaRenderers, but UPnP `AVTransport` remote playback casting is not yet implemented (selecting a device displays a target toast only).
- **Audio Studio Visualizer:** The 40-bar canvas visualizer uses stylized reactive motion driven by playback state, speed, volume, and EQ settings rather than live FFT audio spectrum analysis.

## Download & Install (Windows 11 x64)

Download `AetherPlay-Setup-1.1.0.exe` from the [Latest Release (`v1.1.0`)](https://github.com/IamSRC12/AetherPlay/releases/latest) page (bundles `aetherplay.exe` + `libmpv-2.dll` with Desktop/Start Menu shortcuts and media file associations).

## Build From Source (Windows 11)

### Prerequisites
- **Node.js** `>= 22`
- **Rust** (`stable-x86_64-pc-windows-msvc`) + **Visual Studio 2022 Build Tools** (`Desktop development with C++`)
- **FFmpeg** on `PATH` (for offline hover keyframe thumbnail generation)
- **Inno Setup 6** (optional, for building `AetherPlay-Setup-*.exe`)

### Commands
```powershell
npm install
npm run check
powershell -ExecutionPolicy Bypass -File .\build_installer.ps1
# Optional: pin SHA-256 of the downloaded libmpv archive:
powershell -ExecutionPolicy Bypass -File .\build_installer.ps1 -ExpectedMpvSha256 "<sha256>"
# Enable WebView2 DevTools explicitly for debugging:
npx tauri dev -- --features devtools
```
