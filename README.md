# AetherPlay

An ultra-lightweight, native Windows 11 desktop video player built with **Tauri v2 (Rust)**, **Svelte 5 (Runes)**, **Tailwind CSS v4**, and **libmpv / FFmpeg D3D11VA**.

## Architecture Highlights (Grounded in [ARCHITECTURE_DOSSIER.md](ARCHITECTURE_DOSSIER.md))

- **Zero-Copy D3D11 Child-HWND Pipeline:** Dynamically binds `libmpv-2.dll` (`--vo=gpu-next`, `--gpu-api=d3d11`, `--d3d11-flip=yes`, `--hwdec=d3d11va` with `qsv`/`dxva2`/`sw` fallback) to a dedicated Win32 child `HWND` (`HWND_BOTTOM`) underneath a transparent WebView2 HUD. CPU staging textures are avoided during playback and used strictly for user-triggered frame snapshots.
- **Isolated Keyframe Thumbnail Worker:** Separate single-slot coalesced background worker (`-skip_frame nokey` + `-ss` fast backward seek) scaling keyframes to `280×158` into a bounded **64-entry LRU RAM cache** (~11.3 MB max). Rapid hover scrubbing overwrites pending requests so playback never stalls.
- **Async Lock-Free IPC & 0 Hz Idle Polling:** Non-blocking `tokio::mpsc` command channel (`256` slots) emits coalesced `15 Hz` state snapshots while the OSD is visible and drops periodic UI polling to `0 Hz` when controls auto-hide.
- **Float32 Audio DSP (200% Boost + 5-Band Parametric EQ):** RBJ biquad filter cascade (`80 Hz` Low Shelf, `250 Hz` / `1 kHz` / `4 kHz` Peaking, `12 kHz` High Shelf), software amplification up to `200%`, Night-Mode dynamic compressor, and soft-knee `tanh` limiter routed to WASAPI Shared/Exclusive output.
- **Minimalist Homescreen & 7-Tab Inspector (`Ctrl+,`):** Continue Watching hero card, time-grouped Recents with right-click context menu, Smart Local Library with sequential episode detection, `Ctrl+K` Command Palette (LAN/SMB/DLNA/HLS streams), and searchable 7-tab settings.

## Download & Install (Windows 11 x64)

Download `AetherPlay-Setup-1.0.0.exe` from the [Releases](https://github.com/IamSRC12/AetherPlay/releases) page (bundles `aetherplay.exe` + `libmpv-2.dll` with Desktop/Start Menu shortcuts and media file associations).

## Build From Source (Windows 11)

### Prerequisites
- **Node.js** `>= 22`
- **Rust** (`stable-x86_64-pc-windows-msvc`) + **Visual Studio 2022 Build Tools** (`Desktop development with C++`)
- **FFmpeg** on `PATH` (for offline hover keyframe thumbnail generation)
- **Inno Setup 6** (optional, for building `AetherPlay-Setup-1.0.0.exe`)

### Commands
```powershell
npm install
npm run check
powershell -ExecutionPolicy Bypass -File .\build_installer.ps1
```
