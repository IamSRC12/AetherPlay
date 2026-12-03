# Architecture Dossier: Reference Media Player Inspection (VLC 3.0.23 & PotPlayer 1.7.21486)

> **Purpose:** Evidence-first architectural study of Windows hardware-accelerated media playback pipelines prior to application scaffolding. Every technical claim below explicitly separates **Observed Binary/Asset Evidence** from **Unobserved Internals & Inferences / Design Recommendations**.

---

## 1. Inspection Provenance, Tooling Status & Coverage Limits

### 1.1 REA Skill & Tooling Availability
- **REA MCP Server:** Not registered/connected in this session (`open_binary`, `inspect_pe_imports`, `analyze_function`, etc. were unavailable).
- **REA CLI (`npx -y rea-agents@6.8.0 doctor --client antigravity --json`):** Failed during execution because `rea-agents@6.8.0` requires Node.js `^22.23.4 || ^24.22.1 || >=26.12.1` (for `node:zlib` `zstdDecompress`), while the host environment has Node.js `v22.14.0`. No Ghidra, IDA, or Hopper decompiler is installed on the host.
- **Consequence:** **No REA Evidence IDs or native pseudocode decompilations were produced.** Following REA's fallback rule (`references/connection-and-recovery.md`), all factual observations below were gathered using Python `pefile`, SHA-256 hashing, PE header/section/import/delay-import/export/resource parsing, ASCII/UTF-16LE string extraction, and inspection of shipped configuration/skin/shader assets.

### 1.2 Target Binaries Inspected

| Target | Exact Path | Size (bytes) | SHA-256 | Protection / Inspection Coverage |
| :--- | :--- | ---: | :--- | :--- |
| **PotPlayer Launcher** | `C:\Program Files\DAUM\PotPlayer\PotPlayerMini64.exe` | 252,864 | `cb0622cd904b82c23d290b94714e5dfbf14a75b281b2817d10330f2727afcfe8` | Unpacked PE32+; PDB path `PotPlayerMini64.pdb`; imports & strings fully visible. |
| **PotPlayer Core** | `C:\Program Files\DAUM\PotPlayer\PotPlayer64.dll` | 31,340,640 | `5eb465f5c54c02ad366124264a2400af852a0eb62338990c06a54112a60b99d2` | **PE-protected/obfuscated** (unnamed code section, `dgrwdgmo`, `kqsprbqt`, `.taggant`, 1 import stub/DLL). `.rsrc`, exports, and delay-load imports are readable; `.text` logic is **unobserved**. |
| **PotPlayer FFmpeg** | `C:\Program Files\DAUM\PotPlayer\ffcodec64.dll` | 25,593,344 | `507524e6dfd20b423a13de259a16ed5a67dfb16de01ee0805d6112b26190898b` | Unpacked PE32+; 224 exports (`GetHWCodec`, `SetHWFunction`, FFmpeg `av_*` APIs). |
| **PotPlayer QSV** | `C:\Program Files\DAUM\PotPlayer\Module\QuickSync64.dll` | — | — | Unpacked PE32+; 32 exports (`CreateQuickSync`, `MFX*`). |
| **PotPlayer BASS** | `C:\Program Files\DAUM\PotPlayer\Module\Bass64\bass.dll` | — | — | Unpacked PE32+; 102 exports (`BASS_*` 2.4 audio engine). |
| **VLC Host** | `C:\Program Files\VideoLAN\VLC\vlc.exe` | — | — | Unpacked PE32+ (`3.0.23`); imports `libvlc.dll` (7 APIs). |
| **LibVLC API** | `C:\Program Files\VideoLAN\VLC\libvlc.dll` | 192,408 | `8ae9f16a72441f43fb4ae8f72c843736726e067ea4a8def2646748631cc4e872` | Unpacked PE32+; 316 exports (`libvlc_*`). |
| **VLC Core** | `C:\Program Files\VideoLAN\VLC\libvlccore.dll` | 2,817,432 | `d3475b834dd3eb77910f37f71b0341d358bcbdda5b9f04cc4a3a8e2be1bc8e35` | Unpacked PE32+; 764 exports (`aout_*`, `vout_*`, `input_*`, `spu_*`, `var_*`). |
| **VLC D3D11VA** | `C:\Program Files\VideoLAN\VLC\plugins\codec\libd3d11va_plugin.dll` | 278,936 | `31b4e9045c306d7a4439e8d4732a3b22f0749deb953873ecf2a96d66a7de39a9` | Unpacked PE32+; source refs `d3d11va.c`, `d3d11_fmt.c`, `va_surface.c`. |
| **VLC DXVA2** | `C:\Program Files\VideoLAN\VLC\plugins\codec\libdxva2_plugin.dll` | 312,728 | `06c86a10f9f7cf5a673e2233409a1502417fba77fa4823655c3eed4089dc4f0a` | Unpacked PE32+; source ref `dxva2.c`. |
| **VLC D3D11 Vout** | `C:\Program Files\VideoLAN\VLC\plugins\video_output\libdirect3d11_plugin.dll` | 408,472 | `c1ba837963b15835645ab157dc8efb63e1083d211f4d74010237a3e87d7f0ce8` | Unpacked PE32+; source refs `direct3d11.c`, `d3d11_quad.c`, `d3d11_shaders.c`, `d3d11_scaler.cpp`, `d3d11_tonemap.cpp`. |
| **VLC D3D9 Vout** | `C:\Program Files\VideoLAN\VLC\plugins\video_output\libdirect3d9_plugin.dll` | — | — | Unpacked PE32+; source ref `direct3d9.c`. |
| **VLC D3D11 Filters** | `C:\Program Files\VideoLAN\VLC\plugins\d3d11\libdirect3d11_filters_plugin.dll` | 210,840 | `d66d6c9b3191e12862237c5697913de275fea4d18302000379742668c76cf3f0` | Unpacked PE32+; source refs `d3d11_deinterlace.c`, `d3d11_filters.c`, `d3d11_surface.c`. |
| **VLC Drawable** | `C:\Program Files\VideoLAN\VLC\plugins\video_output\libdrawable_plugin.dll` | 41,880 | `77a03dde2adb93cf621c40a35af77c9fd68a6d22e7a1cc0fb319e08b84097bbd` | Unpacked PE32+; source ref `drawable.c`. |
| **VLC Qt GUI** | `C:\Program Files\VideoLAN\VLC\plugins\gui\libqt_plugin.dll` | — | — | Unpacked PE32+; imports 172 symbols from `libvlccore.dll`. |
| **VLC IPC / Hotkeys** | `libwin_msg_plugin.dll`, `liboldrc_plugin.dll`, `libhotkeys_plugin.dll` | 43,928 / 95,640 / 87,448 | — | Unpacked PE32+; IPC, socket/console RC, hotkey OSD triggers. |
| **VLC SPU / Subs** | `libmarq_plugin.dll`, `libsubsdelay_plugin.dll`, `liblibass_plugin.dll` | — | — | Unpacked PE32+; OSD marquee, sub delay filter, libass renderer. |
| **VLC Audio DSP / Out** | `libequalizer_plugin.dll`, `libparam_eq_plugin.dll`, `libgain_plugin.dll`, `libnormvol_plugin.dll`, `libfloat_mixer_plugin.dll`, `libwasapi_plugin.dll`, `libmmdevice_plugin.dll` | — | — | Unpacked PE32+; 10-band & 5-band EQ, software gain, MMDevice/WASAPI. |

Additional shipped non-PE assets inspected:
- `C:\Program Files\DAUM\PotPlayer\Language\English.ini`
- `C:\Program Files\DAUM\PotPlayer\Skins\Default.dsf` (ZIP archive containing `VideoSkin.xml`, `ChildSkin.xml`, `BottomVideo.txt`, `SubCommon.txt`, etc.)
- `C:\Program Files\DAUM\PotPlayer\PxShader\Procamp.txt`
- `C:\Program Files\DAUM\PotPlayer\Extension\api.txt`

---

## 2. Goal 1 — Zero-Copy Video Pipeline (`d3d11va` / `dxva2` → Child Window / SwapChain)

### 2.1 Observed Binary & Asset Evidence

#### VLC (`libd3d11va_plugin.dll`, `libdirect3d11_plugin.dll`, `libdrawable_plugin.dll`, `libdxva2_plugin.dll`, `libdirect3d9_plugin.dll`, `libdirect3d11_filters_plugin.dll`)
1. **Shared D3D11 Device & Surface Pool (No CPU Copy):**
   - `libd3d11va_plugin.dll` dynamically loads `D3D11.DLL` (`LoadLibraryW` / `GetProcAddress`), resolves `D3D11CreateDevice`, queries `ID3D11VideoDevice` and `ID3D11VideoContext`, and allocates an array of decoder output views (`ID3D11VideoDecoderOutputView succeed with %d surfaces (%dx%d)`, `CreateTexture2D failed for the %d pool`).
   - Both `libd3d11va_plugin.dll` and `libdirect3d11_plugin.dll` contain the string `Reusing Direct3D11 device` / `D3D11 pool succeed with %d surfaces (%dx%d) context 0x%p`, plus `VA_NV12`, `VA_P010`, `NV12N`, `I420_OPAQUE`.
   - `libdirect3d11_plugin.dll` contains `CanUseTextureArray`, `Texture2D%s shaderTexture[4];`, `Could not Create the Texture ResourceView %d slice %d. (hr=0x%lX)`, `D3D11_AllocateShaderView`, and HLSL sampling expressions:
     - `sample.x = shaderTexture[0].Sample(samplerState, coords).x;`
     - `sample.yz = shaderTexture[1].Sample(samplerState, coords).xy;`
     This proves NV12/P010 luminance (`Y`) and chrominance (`UV`) planes are bound directly as Shader Resource Views (`ID3D11ShaderResourceView`) indexing a specific `ArraySlice` of the decoder's `ID3D11Texture2D` array, then sampled and color-converted in a pixel shader (`D3D11_CompilePixelShader`).
2. **SwapChain Presentation & GPU Synchronization:**
   - `libdirect3d11_plugin.dll` queries `IDXGISwapChain3` (`could not get a IDXGISwapChain3`), attempts 10-bit swapchain output before falling back (`10 bits swapchain failed, try 8 bits`), configures HDR/color space (`D3D11SetColorSpace`, `d3d11-hdr-mode`, `D3D11_TonemapperCreate`, `D3D11_UpscalerCreate`), and presents (`SwapChain Present failed. (hr=0x%lX)`). It also supports `winrt-swapchain`.
   - Synchronization avoids CPU pixel readback by using a GPU fence (`using GPU render fence`, `waited %lld ms for the render fence`).
   - Staging textures (`CreateStaging`, `Failed to allocate the staging texture`, and `D3D11OpenCPUConverter` / `assert_staging` in `libdirect3d11_filters_plugin.dll`) are isolated to explicit CPU-conversion/snapshot paths (`picture_CopyPixels`, `plane_CopyPixels`).
3. **Child Window Embedding (`HWND`):**
   - `libdrawable_plugin.dll` exposes `drawable-hwnd` and `embed-hwnd` (`HWND 0x%zX is busy`), while `libvlc.dll` exports `libvlc_media_player_set_hwnd` / `libvlc_media_player_get_hwnd`.
   - `libdirect3d11_plugin.dll` imports `CreateWindowExW`, `SetParent`, `SetWindowPos`, `GetClientRect`, `AdjustWindowRect`, `MonitorFromWindow` and implements `Win32VoutCreateWindow` (`created video sub-window`, window title `VLC (Direct3D11 output)`). Thus, D3D11 renders into a dedicated child `HWND` parented to the host UI window.
4. **DXVA2 / D3D9 Path:**
   - `libdxva2_plugin.dll` loads `DXVA2.DLL`, calls `DXVA2CreateDirect3DDeviceManager9`, obtains `IDirect3DDeviceManager9` + `IDirectXVideoDecoderService`, and allocates a `Direct3D9CreatePicturePool` (`VA_NV12`, `VA_P010`). `libdirect3d9_plugin.dll` renders `NV12DXA9` / `P010DXA0` surfaces via `IDirect3DDevice9_StretchRect` + pixel shader (`Direct3D9CompileShader`, `DXVAHD_CreateDevice`).

#### PotPlayer (`ffcodec64.dll`, `QuickSync64.dll`, `PotPlayer64.dll` `.rsrc`, `English.ini`, `Default.dsf`)
1. **Codec & Hardware Surface Bridges:**
   - `ffcodec64.dll` exports `GetHWCodec` and `SetHWFunction`, and contains FFmpeg `d3d11va` / `dxva2` / `nvdec` / `cuvid` / `qsv` / `amf` paths (`AVD3D11VAFramesContext.texture not set.`, `AMF initialisation succeeded via D3D11.`).
   - `Module\QuickSync64.dll` imports `DXVA2CreateDirect3DDeviceManager9` and `Direct3DCreate9Ex`, dynamically loads `D3D11CreateDevice`, and exposes `CD3D11Device`, `D3D11FrameAllocator`, `CD3D9Device`, `D3D9Device`, `DXGI1Device`, `MFXVideoCORE_SetFrameAllocator`.
2. **Native Zero-Copy vs. Copy-Back / Renderless Distinction:**
   - `Language\English.ini` explicitly documents the architectural tradeoff:
     - `4533`: *"Prefers D3D11 DXVA usage with any Video Renderer"* / *"Prefers D3D11 DXVA usage only with Built-in Direct3D 11 Video Renderer"*.
     - `3195`: *"A.k.a. DXVA Renderless Mode... its a little slower than the native DXVA but all video processing can be used with it."*
     - `3221`: *"DXVA2 Copy-Back:"*
     - `2190`: *"It is not possible to capture video directly. Try to disable Native DXVA or use one of Renderless or Custom Present renderers."*
     - `4217` / `4211` / `4159`: `D3D11 Video Processor`, `DXVA-HD Video Processor`, `DXVA Video Processor`.
   - `PotPlayer64.dll` `.rsrc` embeds compiled DXBC HLSL shader resource `D3D11_SHADER` (ID `486`, compiler `6.3.9600.16384`) referencing `nowTex`, `prevTex`, `Texture0`, `Texture1`, `$Globals`.
   - `Skins\Default.dsf` (`VideoSkin.xml`, `ChildSkin.xml`) embeds `<Static Align='Client' Contain='CMD_VIDEO_WINDOW' />` as the dedicated child video container.

### 2.2 Unobserved / Inferred & Target App Design
- **Unobserved:** Exact `DXGI_SWAP_CHAIN_DESC1` flags (`SwapEffect`, `BufferCount`) inside `libdirect3d11_plugin.dll`'s `.text` section, and PotPlayer's internal render-loop synchronization inside obfuscated `PotPlayer64.dll`.
- **Inferred / Recommended Design:**
  - Create **one** `ID3D11Device` (with `D3D11_CREATE_DEVICE_VIDEO_SUPPORT` + `ID3D10Multithread::SetMultithreadProtected(TRUE)`) shared by the FFmpeg `AV_HWDEVICE_TYPE_D3D11VA` decoder context and the renderer.
  - Decode into a `Texture2DArray` (`D3D11_BIND_DECODER | D3D11_BIND_SHADER_RESOURCE`, `NV12` / `P010`), create per-slice `ID3D11ShaderResourceView`s (`R8_UNORM` + `R8G8_UNORM` for NV12, `R16_UNORM` + `R16G16_UNORM` for P010), and sample them in a pixel shader directly onto an `IDXGISwapChain3` (`DXGI_SWAP_EFFECT_FLIP_DISCARD` or `FLIP_SEQUENTIAL`) bound to a dedicated child `HWND` (or DirectComposition visual for borderless/layered UI).
  - Never call `CopyResource` to a `D3D11_USAGE_STAGING` texture on the playback hot path; reserve staging textures solely for explicit frame-export/snapshot actions.

---

## 3. Goal 2 — Instant Scrubbing Thumbnail Previews

### 3.1 Observed Binary & Asset Evidence

#### VLC (`libqt_plugin.dll`, `libvlccore.dll`, `libvlc.dll`)
- **Negative Observation (Important):** VLC `3.0.23` does **not** implement hover video-frame thumbnail previews on its seekbar.
  - `libqt_plugin.dll` (`modules/gui/qt/util/input_slider.cpp`, `styles/seekstyle.cpp`, `input_manager.cpp`) implements `SeekSlider`, `SeekPoints`, and `TimeTooltip`.
  - Seekbar scrubbing uses `startSeekTimer()`, `sliderUpdate(float)`, `sliderDragged(float)`, and `seekRequested(float)` to debounce UI drag events before pushing `INPUT_CONTROL_SET_POSITION` / `INPUT_CONTROL_SET_TIME` via `input_ControlPush`.
  - `libvlccore.dll`'s `src/video_output/snapshot.c` (`vout_GetSnapshot`, `VoutSaveSnapshot`, `VoutOsdSnapshot`) is strictly for user-triggered frame capture, not seekbar hover previews.

#### PotPlayer (`Language\English.ini`, `ffcodec64.dll`, `Skins\Default.dsf`)
- `Language\English.ini` directly documents PotPlayer's hover preview capabilities and constraints:
  - `3869`: *"Display Thumbnail Previews when seeking with mouse on the navigation bar"* (`3066=Show thumbnail previews on nav. bar`).
  - `3048`: *"Generate thumbnails by keyframe search"*.
  - `2158`: *"You can preview scenes during offline playback only."*
  - `3072`: *"Use 16:9 thumbnail ratio"* / `101_0_9_9_7_1..6`: Scene browser thumbnail grids (`2..7` rows).
- `ffcodec64.dll` contains container-level thumbnail metadata hooks (`WM/MediaThumbType`, `(timed thumbnails)`).
- `Skins\Default.dsf` (`BottomVideo.txt`) defines `CMD_TIMEBAR_CTRL` as the navigation slider target.

### 3.2 Unobserved / Inferred & Target App Design
- **Unobserved:** Because `PotPlayer64.dll` is obfuscated, its exact background demuxer/decoder thread count, cache eviction limits, and IPC protocol between the navigation bar and thumbnail worker cannot be observed statically.
- **Inferred / Recommended Design (Zero-Stall, Bounded-RAM):**
  1. **Isolated Secondary Pipeline:** Never seek the primary playback demuxer/decoder for hover previews. Spawn a dedicated lightweight worker (separate `AVFormatContext` + decoder context) on local/seekable files (`2158` offline/seekable constraint).
  2. **Keyframe-Only Decode (`AVDISCARD_NONKEY`):** Mirror PotPlayer string `3048` (*"Generate thumbnails by keyframe search"*): seek with `AVSEEK_FLAG_BACKWARD` and set `skip_frame = AVDISCARD_NONKEY` (or decode only the single IDR frame at the target GOP) in software or a low-resolution hardware/scale pass, downscaling immediately (e.g., 240–320 px wide, 16:9 or source SAR) so each thumbnail is ~150–250 KB RGBA.
  3. **Coalesced Single-Slot Pending Request + Bounded LRU Cache:** Debounce mouse-move events (e.g., 30–60 ms or quantized bucket size `max(1s, duration / 300)`), overwrite any unstarted pending timestamp rather than queueing all intermediate mouse positions, and store decoded thumbnails in a fixed-capacity LRU cache (e.g., max 64–128 entries ≈ 15–30 MB RAM) or pre-warmed sparse index.

---

## 4. Goal 3 — Low-Latency Control IPC & OSD

### 4.1 Observed Binary & Asset Evidence

#### VLC (`libwin_msg_plugin.dll`, `liboldrc_plugin.dll`, `libhotkeys_plugin.dll`, `libqt_plugin.dll`, `libvlccore.dll`, `libdirect3d11_plugin.dll`, `libmarq_plugin.dll`, `libsubsdelay_plugin.dll`, `liblibass_plugin.dll`)
1. **Dedicated IPC & Control Threads (No UI Thread Blocking):**
   - `libwin_msg_plugin.dll` spawns a dedicated helper thread via `vlc_clone` (`one instance mode DISABLED (IPC helper thread couldn't be created)`), creates an internal Win32 message window (`CreateWindowExW` named `"VLC ipc 3.0.23"`), and runs its own `GetMessageW` / `TranslateMessage` / `DispatchMessageW` loop to handle single-instance `WM_COPYDATA`/`SendMessageW` commands and push items via `playlist_AddExt` without touching the Qt GUI thread.
   - `liboldrc_plugin.dll` spawns a dedicated remote-control thread (`vlc_clone`) reading commands over TCP/pipe (`net_Listen`, `net_Accept`, `net_Read`) and dispatching non-blocking `input_Control` / `playlist_Control` / `var_GetAndSet` calls.
2. **Thread-Safe Core↔UI Event & State Synchronization:**
   - `libvlccore.dll` uses an internal typed variable & callback bus (`var_Create`, `var_SetChecked`, `var_GetChecked`, `var_AddCallback`, `var_DelCallback`, `var_TriggerCallback`) plus an asynchronous input control FIFO (`input_ControlPush`: `INPUT_CONTROL_SET_TIME`, `INPUT_CONTROL_SET_POSITION`, `INPUT_CONTROL_SET_SEEKPOINT`, `INPUT_CONTROL_SET_TITLE`).
   - `libqt_plugin.dll` (`modules/gui/qt/input_manager.cpp`) registers callbacks on core variables (`chapter`, `next-chapter`, `prev-chapter`, `audio-es`, `audio-delay`, `spu-es`, `spu-delay`) and marshals updates onto the Qt UI thread via `IMEvent` + `QCoreApplication::postEvent` / `QMetaObject::invokeMethod` (`Dead lock detected in BlockingQueuedConnection`).
   - `libhotkeys_plugin.dll` (`modules/control/hotkeys.c`) directly mutates `audio-delay`, `spu-delay`, `audio-es`, `spu-es`, `next-chapter`, `prev-chapter` and immediately renders OSD feedback via `libvlccore.dll` exports: `vout_RegisterSubpictureChannel`, `vout_FlushSubpictureChannel`, `vout_OSDMessage`, `vout_OSDSlider`, `vout_OSDIcon`, `vout_OSDEpg`.
3. **Hardware-Blended SPU / OSD / Subtitle Pipeline:**
   - `libdirect3d11_plugin.dll` composites subpictures and OSD directly on the GPU (`Direct3D11MapSubpicture`, `Failed to create %dx%d shader view for OSD`, `direct3d11-hw-blending`) rather than stalling or drawing GDI text over the swapchain.
   - `liblibass_plugin.dll` manages complex ASS/SSA subtitle rendering with persistent `fontconfig` + HarfBuzz + `ass_cache.c` / `metrics_cache` caches so per-frame subtitle rasterization avoids disk/font-scan stalls.
   - `libsubsdelay_plugin.dll` (`modules/spu/subsdelay.c`) adjusts subtitle timestamps in-flight inside the SPU filter chain (`subsdelay-mode`, `subsdelay-factor`) without re-demuxing or reloading the subtitle file.

#### PotPlayer (`Language\English.ini`, `Skins\Default.dsf`, `Extension\api.txt`)
- `Skins\Default.dsf` (`BottomVideo.txt`, `SubCommon.txt`) dispatches UI controls via discrete command IDs: `CMD_CURRENTTIME_MESSAGE`, `CMD_TOTALTIME_MESSAGE`, `CMD_POPUPMENU_STREAM_SELECT`, `CMD_POPUPMENU_AUDIO_LANG`, `ID_CAPTION_SLOW_SYNC`, `ID_CAPTION_FAST_SYNC`, `ID_CAPTION_RESET_SYNC`, `ID_AUDIO_SLOWER`, `ID_AUDIO_FASTER`, `ID_AUDIO_NORMAL`.
- `Language\English.ini` confirms incremental sync offsets (`3310=Subtitle sync intervals:`, `4123=Subtitle Sync : %s (%d ms)`, `3970=Audio sync : %g sec.`), `Keep subtitle sync changes over whole runtime` (`3380`), and `OSD Messages` (`2062`).
- `Extension\api.txt` exposes `HostCallProcAsync` for non-blocking background extension calls.

### 4.2 Unobserved / Inferred & Target App Design
- **Unobserved:** Exact `WM_USER` / `WM_COPYDATA` command table inside obfuscated `PotPlayer64.dll`; exact lock-free queue implementation inside `libvlccore.dll`'s `input_ControlPush` (not disassembled).
- **Inferred / Recommended Design:**
  - Decouple the **UI thread**, **Player Engine/Demux thread**, and **Control IPC** (e.g., Named Pipe `\\.\pipe\...` or JSON-RPC / Tauri IPC channel) using an asynchronous command queue (`Seek`, `SetChapter`, `SetAudioTrack`, `SetSubTrack`, `SetSubDelayMs`, `SetAudioDelayMs`) and coalesced state snapshots pushed at ~10–30 Hz (or on discrete state transitions) rather than synchronous UI polling.
  - Keep **OSD and subtitles in the D3D11 render pass** (pre-rasterized texture atlas / `libass` bitmap upload to `ID3D11ShaderResourceView` + alpha-blended quad) so subtitle sync adjustments (`pts + delay_ms`) and OSD toasts never block the Win32 message pump.

---

## 5. Goal 4 — Audio Boost (up to 200%) & 5-Band EQ Filters

### 5.1 Observed Binary & Asset Evidence

#### VLC (`libmmdevice_plugin.dll`, `libwasapi_plugin.dll`, `libfloat_mixer_plugin.dll`, `libgain_plugin.dll`, `libnormvol_plugin.dll`, `libequalizer_plugin.dll`, `libparam_eq_plugin.dll`, `libvlccore.dll`, `libvlc.dll`, `libqt_plugin.dll`)
1. **Software Amplification (up to 200%) & Clipping Protection:**
   - `libmmdevice_plugin.dll` (`modules/audio_output/mmdevice.c`) binds to Windows Core Audio `ISimpleAudioVolume` (`cannot get simple volume`, `cannot get volume range`, `vlc_AudioSessionEvents_OnSimpleVolumeChanged`) and `IAudioVolumeDuckNotification`. Hardware/session endpoint attenuation only spans `0.0` to `1.0` (`0%`–`100%`).
   - Above `100%` (controlled by `qt-max-volume` in `libqt_plugin.dll` and `libvlc_audio_set_volume` in `libvlc.dll`), `libvlccore.dll` (`src/audio_output/volume.c`: `aout_VolumeUpdate`, `aout_VolumeSet`) drives software volume amplification via `libfloat_mixer_plugin.dll` (*"Single precision audio volume"*) or `libinteger_mixer_plugin.dll` (*"Integer audio volume"*).
   - `libgain_plugin.dll` (`modules/audio_filter/gain.c`) provides an explicit linear float gain stage (`gain-value`, *"Increase or decrease the gain (default 1.0)"*, `gain multiplier sets to %.2fx`).
   - `libnormvol_plugin.dll` implements sliding-window RMS/power normalization (`norm-buff-size`, `norm-max-level`).
   - `libvlccore.dll` also exposes ReplayGain preamp + peak protection (`audio-replay-gain-preamp`, `audio-replay-gain-peak-protection`: *"Protect against sound clipping"*).
2. **5-Band Parametric EQ vs. 10-Band Graphic EQ:**
   - `libparam_eq_plugin.dll` directly implements a **5-band Parametric Equalizer** (`param_eq`) with the following observed parameters:
     1. Low shelf: `param-eq-lowf` (`Low freq (Hz)`), `param-eq-lowgain` (`Low freq gain (dB)`)
     2. Peaking band 1: `param-eq-f1` (`Freq 1 (Hz)`), `param-eq-q1` (`Freq 1 Q`), `param-eq-gain1` (`Freq 1 gain (dB)`)
     3. Peaking band 2: `param-eq-f2` (`Freq 2 (Hz)`), `param-eq-q2` (`Freq 2 Q`), `param-eq-gain2` (`Freq 2 gain (dB)`)
     4. Peaking band 3: `param-eq-f3` (`Freq 3 (Hz)`), `param-eq-q3` (`Freq 3 Q`), `param-eq-gain3` (`Freq 3 gain (dB)`)
     5. High shelf: `param-eq-highf` (`High freq (Hz)`), `param-eq-highgain` (`High freq gain (dB)`)
   - `libequalizer_plugin.dll` (`modules/audio_filter/equalizer.c`) separately implements a 10-band ISO/VLC graphic EQ (`equalizer-bands`, `-20dB` to `20dB`, `equalizer-preamp`, `equalizer-2pass`, `equalizer-vlcfreqs`), exposed through `libvlc.dll` (`libvlc_audio_equalizer_new`, `libvlc_audio_equalizer_set_preamp`, `libvlc_audio_equalizer_set_amp_at_index`, `libvlc_media_player_set_equalizer`).
   - Both run inside `libvlccore.dll`'s `aout_FiltersPipelineCreate` / `aout_FiltersPlay` chain before `libfloat_mixer_plugin.dll` and `libwasapi_plugin.dll` (`mmdevice`).

#### PotPlayer (`Module\Bass64\bass.dll`, `ffcodec64.dll`, `Language\English.ini`, `Skins\Default.dsf`)
- `Language\English.ini` explicitly shows `448_0_5=200%`, `3047=Boost audio`, `3305=Max amplification:`, `101_0_12_8_8=Pre-amplify AC3/DTS Volume to proper level`, `2263=AC3/DTS Volume pre-amplification : %d.%ddB`, `3228=Harmonic booster (%d):`.
- `Skins\Default.dsf` (`SubCommon.txt`) defines 10 EQ band sliders (`CMD_EQULIZER_0`..`9`) plus `CMD_MASTER_VOLUME` and `CMD_WAVE_VOLUME`.
- `Module\Bass64\bass.dll` exports `BASS_ChannelSetFX`, `BASS_FXSetParameters`, `BASS_ChannelSetDSP`, `BASS_ChannelSetAttribute` (importing `cosf`, `sin`, `powf`, `expf`, `logf` for biquad/DSP filter math), while `ffcodec64.dll` exposes FFmpeg's `av_buffersrc_write_frame` / `av_buffersink_get_frame` filtergraph (including biquad filter strings).

### 5.2 Unobserved / Inferred & Target App Design
- **Unobserved:** Exact biquad coefficient formulas and SIMD loops inside `libparam_eq_plugin.dll`'s `.text` section, and PotPlayer's internal `PotPlayer64.dll` audio graph wiring between `ffcodec64.dll`, `bass.dll`, and WASAPI/DirectSound.
- **Inferred / Recommended Design:**
  - Normalize decoded audio to **interleaved or planar `float32`** in the audio filter graph before output conversion.
  - **5-Band EQ Stage:** Cascade 5 RBJ biquad IIR filters per channel (1 Low-Shelf, 3 Peaking EQ with configurable $f_0, Q, \text{gain}_{\text{dB}}$, 1 High-Shelf), updating coefficients atomically (or double-buffered) on parameter change without tearing down the WASAPI stream.
  - **Boost (0%–200%) & Limiter Stage:** Apply hardware/WASAPI `ISimpleAudioVolume` for `0%..100%` (or keep WASAPI at `1.0` and apply smooth float gain), and apply software linear gain (`1.0x..2.0x`, or cubic/dB-tapered curve) in `float32` followed by a **soft-knee lookahead limiter / soft-clipper** (`tanh` or brickwall limiter) before converting to the WASAPI mix format (`IAudioRenderClient`). This prevents harsh digital wrap/clipping when boosting quiet tracks up to 200% or stacking positive EQ gains.

---

## 6. Summary Readiness Checklist (Pre-Scaffolding)

| Investigation Goal | Primary Observed Reference | Key Architectural Takeaway | Status |
| :--- | :--- | :--- | :--- |
| **1. Zero-Copy Video Pipeline** | VLC `libd3d11va_plugin.dll` + `libdirect3d11_plugin.dll` + `libdrawable_plugin.dll`; PotPlayer `English.ini` + `QuickSync64.dll` | Share one `ID3D11Device`; bind decoder `Texture2DArray` slices directly as `SRV`s in HLSL shaders; present via `IDXGISwapChain3` on child `HWND`; synchronize with GPU fences. | **Documented** |
| **2. Instant Scrubbing Thumbnails** | PotPlayer `English.ini` (`3869`, `3048`, `2158`); VLC `libqt_plugin.dll` (`SeekSlider`, `TimeTooltip` — lacks frame previews) | Isolate a secondary demux+keyframe-only decoder worker (`AVDISCARD_NONKEY`), coalesce hover seeks to 1 pending slot, and bound RAM with a fixed-size RGBA/texture LRU cache. | **Documented** |
| **3. Low-Latency Control IPC & OSD** | VLC `libwin_msg_plugin.dll`, `liboldrc_plugin.dll`, `libhotkeys_plugin.dll`, `libqt_plugin.dll`, `libdirect3d11_plugin.dll`, `libsubsdelay_plugin.dll` | Run IPC and demux/decode off the UI thread; use async command queues + coalesced state events; render OSD & subtitles as GPU textures in the D3D11 pass. | **Documented** |
| **4. Audio Boost (200%) & 5-Band EQ** | VLC `libparam_eq_plugin.dll`, `libfloat_mixer_plugin.dll`, `libmmdevice_plugin.dll`, `libgain_plugin.dll`; PotPlayer `bass.dll`, `English.ini` | Process in `float32` using a 5-biquad cascade (Low Shelf + 3 Peaking + High Shelf), software gain up to `2.0x` + soft limiter, then output via WASAPI (`mmdevice`). | **Documented** |

*Next step (awaiting user instruction): Scaffold the application architecture based on this dossier.*
