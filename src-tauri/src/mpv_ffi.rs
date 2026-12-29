use crate::config::AppConfig;
use crate::dsp::build_mpv_audio_filter;
use libloading::Library;
use serde::{Deserialize, Serialize};
use std::ffi::{c_char, c_double, c_int, c_void, CStr, CString};
use std::path::PathBuf;
use std::ptr;

#[repr(C)]
pub struct MpvHandle {
    _private: [u8; 0],
}

#[repr(C)]
pub struct MpvEvent {
    pub event_id: c_int,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

#[repr(C)]
pub struct MpvEventEndFile {
    pub reason: c_int,
    pub error: c_int,
    pub playlist_entry_id: i64,
    pub playlist_insert_id: i64,
    pub playlist_insert_num_entries: c_int,
}

pub const MPV_END_FILE_REASON_EOF: c_int = 0;

#[allow(dead_code)]
pub const MPV_FORMAT_NONE: c_int = 0;
#[allow(dead_code)]
pub const MPV_FORMAT_STRING: c_int = 1;
#[allow(dead_code)]
pub const MPV_FORMAT_OSD_STRING: c_int = 2;
#[allow(dead_code)]
pub const MPV_FORMAT_FLAG: c_int = 3;
#[allow(dead_code)]
pub const MPV_FORMAT_INT64: c_int = 4;
#[allow(dead_code)]
pub const MPV_FORMAT_DOUBLE: c_int = 5;

#[allow(dead_code)]
pub const MPV_EVENT_NONE: c_int = 0;
#[allow(dead_code)]
pub const MPV_EVENT_SHUTDOWN: c_int = 1;
#[allow(dead_code)]
pub const MPV_EVENT_START_FILE: c_int = 6;
#[allow(dead_code)]
pub const MPV_EVENT_END_FILE: c_int = 7;
#[allow(dead_code)]
pub const MPV_EVENT_FILE_LOADED: c_int = 8;
#[allow(dead_code)]
pub const MPV_EVENT_PROPERTY_CHANGE: c_int = 22;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaTrackInfo {
    pub id: i64,
    pub track_type: String, // "video" | "audio" | "sub"
    pub title: String,
    pub lang: String,
    pub codec: String,
    pub selected: bool,
    pub external: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterMarker {
    pub index: usize,
    pub title: String,
    pub time_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GeekTelemetry {
    pub video_codec: String,
    pub audio_codec: String,
    pub hwdec_current: String,
    pub width: i64,
    pub height: i64,
    pub fps: f64,
    pub estimated_fps: f64,
    pub dropped_frames: i64,
    pub video_bitrate_kbps: f64,
    pub audio_bitrate_kbps: f64,
    pub pixel_format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSnapshot {
    pub active_path: Option<String>,
    pub title: String,
    pub folder: String,
    pub media_type: String, // "video" | "audio"
    pub artist: String,
    pub album: String,
    pub cover_data_url: String,
    pub sample_rate_hz: i64,
    pub channels: i64,
    pub paused: bool,
    pub position_sec: f64,
    pub duration_sec: f64,
    pub buffered_end_sec: f64,
    pub volume_pct: f64,
    pub muted: bool,
    pub speed: f64,
    pub audio_delay_ms: i32,
    pub sub_delay_ms: i32,
    pub chapters: Vec<ChapterMarker>,
    pub tracks: Vec<MediaTrackInfo>,
    pub telemetry: GeekTelemetry,
    pub backend_status: String,
    pub mpv_available: bool,
}

type FnMpvCreate = unsafe extern "C" fn() -> *mut MpvHandle;
type FnMpvInitialize = unsafe extern "C" fn(*mut MpvHandle) -> c_int;
type FnMpvTerminateDestroy = unsafe extern "C" fn(*mut MpvHandle);
type FnMpvSetOption =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, c_int, *mut c_void) -> c_int;
type FnMpvSetOptionString =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, *const c_char) -> c_int;
type FnMpvSetProperty =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, c_int, *mut c_void) -> c_int;
type FnMpvSetPropertyString =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, *const c_char) -> c_int;
type FnMpvGetProperty =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, c_int, *mut c_void) -> c_int;
type FnMpvGetPropertyString = unsafe extern "C" fn(*mut MpvHandle, *const c_char) -> *mut c_char;
type FnMpvCommand = unsafe extern "C" fn(*mut MpvHandle, *mut *const c_char) -> c_int;
type FnMpvWaitEvent = unsafe extern "C" fn(*mut MpvHandle, c_double) -> *mut MpvEvent;
type FnMpvObserveProperty =
    unsafe extern "C" fn(*mut MpvHandle, u64, *const c_char, c_int) -> c_int;
type FnMpvFree = unsafe extern "C" fn(*mut c_void);

pub struct MpvEngine {
    _lib: Library,
    handle: *mut MpvHandle,
    mpv_terminate_destroy: FnMpvTerminateDestroy,
    mpv_set_property: FnMpvSetProperty,
    mpv_set_property_string: FnMpvSetPropertyString,
    mpv_get_property: FnMpvGetProperty,
    mpv_get_property_string: FnMpvGetPropertyString,
    mpv_command: FnMpvCommand,
    mpv_wait_event: FnMpvWaitEvent,
    mpv_free: FnMpvFree,
}

unsafe impl Send for MpvEngine {}

impl MpvEngine {
    pub fn load_and_init(child_hwnd: isize, config: &AppConfig) -> Result<Self, String> {
        let lib = load_mpv_library()?;
        unsafe {
            let mpv_create: FnMpvCreate = *lib
                .get::<FnMpvCreate>(b"mpv_create\0")
                .map_err(|e| format!("sym mpv_create: {e}"))?;
            let mpv_initialize: FnMpvInitialize = *lib
                .get::<FnMpvInitialize>(b"mpv_initialize\0")
                .map_err(|e| format!("sym mpv_initialize: {e}"))?;
            let mpv_terminate_destroy: FnMpvTerminateDestroy = *lib
                .get::<FnMpvTerminateDestroy>(b"mpv_terminate_destroy\0")
                .map_err(|e| format!("sym mpv_terminate_destroy: {e}"))?;
            let mpv_set_option: FnMpvSetOption = *lib
                .get::<FnMpvSetOption>(b"mpv_set_option\0")
                .map_err(|e| format!("sym mpv_set_option: {e}"))?;
            let mpv_set_option_string: FnMpvSetOptionString = *lib
                .get::<FnMpvSetOptionString>(b"mpv_set_option_string\0")
                .map_err(|e| format!("sym mpv_set_option_string: {e}"))?;
            let mpv_set_property: FnMpvSetProperty = *lib
                .get::<FnMpvSetProperty>(b"mpv_set_property\0")
                .map_err(|e| format!("sym mpv_set_property: {e}"))?;
            let mpv_set_property_string: FnMpvSetPropertyString = *lib
                .get::<FnMpvSetPropertyString>(b"mpv_set_property_string\0")
                .map_err(|e| format!("sym mpv_set_property_string: {e}"))?;
            let mpv_get_property: FnMpvGetProperty = *lib
                .get::<FnMpvGetProperty>(b"mpv_get_property\0")
                .map_err(|e| format!("sym mpv_get_property: {e}"))?;
            let mpv_get_property_string: FnMpvGetPropertyString = *lib
                .get::<FnMpvGetPropertyString>(b"mpv_get_property_string\0")
                .map_err(|e| format!("sym mpv_get_property_string: {e}"))?;
            let mpv_command: FnMpvCommand = *lib
                .get::<FnMpvCommand>(b"mpv_command\0")
                .map_err(|e| format!("sym mpv_command: {e}"))?;
            let mpv_wait_event: FnMpvWaitEvent = *lib
                .get::<FnMpvWaitEvent>(b"mpv_wait_event\0")
                .map_err(|e| format!("sym mpv_wait_event: {e}"))?;
            let mpv_observe_property: FnMpvObserveProperty = *lib
                .get::<FnMpvObserveProperty>(b"mpv_observe_property\0")
                .map_err(|e| format!("sym mpv_observe_property: {e}"))?;
            let mpv_free: FnMpvFree = *lib
                .get::<FnMpvFree>(b"mpv_free\0")
                .map_err(|e| format!("sym mpv_free: {e}"))?;

            let handle = mpv_create();
            if handle.is_null() {
                return Err("mpv_create returned null".into());
            }

            let set_opt = |k: &str, v: &str| {
                if let (Ok(ck), Ok(cv)) = (CString::new(k), CString::new(v)) {
                    mpv_set_option_string(handle, ck.as_ptr(), cv.as_ptr());
                }
            };

            if child_hwnd != 0 {
                let mut wid = child_hwnd as i64;
                let key = CString::new("wid").unwrap();
                mpv_set_option(
                    handle,
                    key.as_ptr(),
                    MPV_FORMAT_INT64,
                    &mut wid as *mut i64 as *mut c_void,
                );
            }

            // Zero-copy D3D11VA -> IDXGISwapChain3 flip-model pipeline (with safe fallbacks)
            set_opt("vo", "gpu-next,gpu");
            set_opt("gpu-api", "d3d11");
            set_opt("d3d11-flip", "yes");
            set_opt("hwdec", map_hwdec(&config.video_gpu.hw_decoder));
            set_opt("keep-open", "no");
            set_opt("osc", "no");
            set_opt("osd-level", "0");
            set_opt("input-default-bindings", "no");
            set_opt("input-vo-keyboard", "no");
            set_opt("ao", "wasapi");
            set_opt("volume-max", "200");
            set_opt("cache", "yes");
            set_opt(
                "demuxer-max-bytes",
                &format!("{}MiB", config.network_system.lan_buffer_mb),
            );

            let rc = mpv_initialize(handle);
            if rc < 0 {
                mpv_terminate_destroy(handle);
                return Err(format!("mpv_initialize failed with code {rc}"));
            }

            for (idx, prop) in [
                "pause",
                "duration",
                "chapter",
                "track-list/count",
                "eof-reached",
            ]
            .iter()
            .enumerate()
            {
                if let Ok(cp) = CString::new(*prop) {
                    mpv_observe_property(handle, idx as u64 + 1, cp.as_ptr(), MPV_FORMAT_NONE);
                }
            }

            let engine = Self {
                _lib: lib,
                handle,
                mpv_terminate_destroy,
                mpv_set_property,
                mpv_set_property_string,
                mpv_get_property,
                mpv_get_property_string,
                mpv_command,
                mpv_wait_event,
                mpv_free,
            };
            engine.apply_config(config);
            Ok(engine)
        }
    }

    pub fn command(&self, args: &[&str]) {
        let cstrings: Vec<CString> = args.iter().filter_map(|s| CString::new(*s).ok()).collect();
        let mut ptrs: Vec<*const c_char> = cstrings.iter().map(|s| s.as_ptr()).collect();
        ptrs.push(ptr::null());
        unsafe {
            (self.mpv_command)(self.handle, ptrs.as_mut_ptr());
        }
    }

    pub fn set_prop_str(&self, name: &str, val: &str) {
        if let (Ok(cn), Ok(cv)) = (CString::new(name), CString::new(val)) {
            unsafe {
                (self.mpv_set_property_string)(self.handle, cn.as_ptr(), cv.as_ptr());
            }
        }
    }

    pub fn set_prop_f64(&self, name: &str, mut val: f64) {
        if let Ok(cn) = CString::new(name) {
            unsafe {
                (self.mpv_set_property)(
                    self.handle,
                    cn.as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    &mut val as *mut f64 as *mut c_void,
                );
            }
        }
    }

    pub fn set_prop_i64(&self, name: &str, mut val: i64) {
        if let Ok(cn) = CString::new(name) {
            unsafe {
                (self.mpv_set_property)(
                    self.handle,
                    cn.as_ptr(),
                    MPV_FORMAT_INT64,
                    &mut val as *mut i64 as *mut c_void,
                );
            }
        }
    }

    pub fn set_prop_flag(&self, name: &str, val: bool) {
        if let Ok(cn) = CString::new(name) {
            let mut flag: c_int = if val { 1 } else { 0 };
            unsafe {
                (self.mpv_set_property)(
                    self.handle,
                    cn.as_ptr(),
                    MPV_FORMAT_FLAG,
                    &mut flag as *mut c_int as *mut c_void,
                );
            }
        }
    }

    pub fn get_prop_f64(&self, name: &str) -> Option<f64> {
        let cn = CString::new(name).ok()?;
        let mut out: f64 = 0.0;
        let rc = unsafe {
            (self.mpv_get_property)(
                self.handle,
                cn.as_ptr(),
                MPV_FORMAT_DOUBLE,
                &mut out as *mut f64 as *mut c_void,
            )
        };
        if rc >= 0 {
            Some(out)
        } else {
            None
        }
    }

    pub fn get_prop_i64(&self, name: &str) -> Option<i64> {
        let cn = CString::new(name).ok()?;
        let mut out: i64 = 0;
        let rc = unsafe {
            (self.mpv_get_property)(
                self.handle,
                cn.as_ptr(),
                MPV_FORMAT_INT64,
                &mut out as *mut i64 as *mut c_void,
            )
        };
        if rc >= 0 {
            Some(out)
        } else {
            None
        }
    }

    pub fn get_prop_flag(&self, name: &str) -> Option<bool> {
        let cn = CString::new(name).ok()?;
        let mut out: c_int = 0;
        let rc = unsafe {
            (self.mpv_get_property)(
                self.handle,
                cn.as_ptr(),
                MPV_FORMAT_FLAG,
                &mut out as *mut c_int as *mut c_void,
            )
        };
        if rc >= 0 {
            Some(out != 0)
        } else {
            None
        }
    }

    pub fn get_prop_str(&self, name: &str) -> Option<String> {
        let cn = CString::new(name).ok()?;
        unsafe {
            let ptr = (self.mpv_get_property_string)(self.handle, cn.as_ptr());
            if ptr.is_null() {
                return None;
            }
            let s = CStr::from_ptr(ptr).to_string_lossy().to_string();
            (self.mpv_free)(ptr as *mut c_void);
            Some(s)
        }
    }

    pub fn poll_event(&self, timeout_sec: f64) -> (c_int, Option<c_int>) {
        unsafe {
            let ev = (self.mpv_wait_event)(self.handle, timeout_sec);
            if ev.is_null() {
                (MPV_EVENT_NONE, None)
            } else {
                let id = (*ev).event_id;
                let end_reason = if id == MPV_EVENT_END_FILE && !(*ev).data.is_null() {
                    let ef = (*ev).data as *const MpvEventEndFile;
                    Some((*ef).reason)
                } else {
                    None
                };
                (id, end_reason)
            }
        }
    }

    pub fn read_chapters(&self) -> Vec<ChapterMarker> {
        let count = self.get_prop_i64("chapter-list/count").unwrap_or(0).max(0) as usize;
        let mut list = Vec::with_capacity(count);
        for i in 0..count {
            let title = self
                .get_prop_str(&format!("chapter-list/{i}/title"))
                .unwrap_or_else(|| format!("Chapter {}", i + 1));
            let time_sec = self
                .get_prop_f64(&format!("chapter-list/{i}/time"))
                .unwrap_or(0.0);
            list.push(ChapterMarker {
                index: i,
                title,
                time_sec,
            });
        }
        list
    }

    pub fn read_tracks(&self) -> Vec<MediaTrackInfo> {
        let count = self.get_prop_i64("track-list/count").unwrap_or(0).max(0) as usize;
        let mut tracks = Vec::with_capacity(count);
        for i in 0..count {
            let id = self
                .get_prop_i64(&format!("track-list/{i}/id"))
                .unwrap_or(0);
            let track_type = self
                .get_prop_str(&format!("track-list/{i}/type"))
                .unwrap_or_default();
            let title = self
                .get_prop_str(&format!("track-list/{i}/title"))
                .unwrap_or_default();
            let lang = self
                .get_prop_str(&format!("track-list/{i}/lang"))
                .unwrap_or_default();
            let codec = self
                .get_prop_str(&format!("track-list/{i}/codec"))
                .unwrap_or_default();
            let selected = self
                .get_prop_flag(&format!("track-list/{i}/selected"))
                .unwrap_or(false);
            let external = self
                .get_prop_flag(&format!("track-list/{i}/external"))
                .unwrap_or(false);

            tracks.push(MediaTrackInfo {
                id,
                track_type,
                title,
                lang,
                codec,
                selected,
                external,
            });
        }
        tracks
    }

    pub fn read_audio_tags(&self) -> (String, String, String, i64, i64) {
        let title = self
            .get_prop_str("metadata/by-key/title")
            .or_else(|| self.get_prop_str("media-title"))
            .unwrap_or_default();
        let artist = self
            .get_prop_str("metadata/by-key/artist")
            .or_else(|| self.get_prop_str("metadata/by-key/album_artist"))
            .unwrap_or_default();
        let album = self
            .get_prop_str("metadata/by-key/album")
            .unwrap_or_default();
        let sample_rate = self.get_prop_i64("audio-params/samplerate").unwrap_or(0);
        let channels = self.get_prop_i64("audio-params/channel-count").unwrap_or(0);
        (title, artist, album, sample_rate, channels)
    }

    pub fn read_telemetry(&self) -> GeekTelemetry {
        GeekTelemetry {
            video_codec: self.get_prop_str("video-codec").unwrap_or_default(),
            audio_codec: self.get_prop_str("audio-codec").unwrap_or_default(),
            hwdec_current: self
                .get_prop_str("hwdec-current")
                .unwrap_or_else(|| "none".into()),
            width: self.get_prop_i64("video-params/w").unwrap_or(0),
            height: self.get_prop_i64("video-params/h").unwrap_or(0),
            fps: self.get_prop_f64("container-fps").unwrap_or(0.0),
            estimated_fps: self.get_prop_f64("estimated-vf-fps").unwrap_or(0.0),
            dropped_frames: self.get_prop_i64("frame-drop-count").unwrap_or(0),
            video_bitrate_kbps: self.get_prop_f64("video-bitrate").unwrap_or(0.0) / 1000.0,
            audio_bitrate_kbps: self.get_prop_f64("audio-bitrate").unwrap_or(0.0) / 1000.0,
            pixel_format: self
                .get_prop_str("video-params/hw-pixelformat")
                .unwrap_or_default(),
        }
    }

    pub fn apply_config(&self, cfg: &AppConfig) {
        self.set_prop_f64("speed", cfg.playback.playback_speed);
        self.set_prop_str("hwdec", map_hwdec(&cfg.video_gpu.hw_decoder));
        self.set_prop_str("scale", &cfg.video_gpu.scaler);
        self.set_prop_str("tone-mapping", &cfg.video_gpu.hdr_tonemap);
        self.set_prop_flag("deinterlace", cfg.video_gpu.deinterlace);

        match cfg.video_gpu.aspect_ratio.as_str() {
            "fill" => {
                self.set_prop_str("video-aspect-override", "-1");
                self.set_prop_f64("panscan", 1.0);
            }
            "fit" => {
                self.set_prop_str("video-aspect-override", "-1");
                self.set_prop_f64("panscan", 0.0);
            }
            other => {
                self.set_prop_f64("panscan", 0.0);
                self.set_prop_str("video-aspect-override", other);
            }
        }

        self.set_prop_i64("video-rotate", cfg.video_gpu.rotation_deg as i64);
        self.set_prop_str(
            "vf",
            if cfg.video_gpu.mirror_horizontal {
                "hflip"
            } else {
                ""
            },
        );
        let zoom_log = ((cfg.video_gpu.zoom_percent as f64) / 100.0).log2();
        self.set_prop_f64("video-zoom", zoom_log);
        self.set_prop_f64("video-pan-x", cfg.video_gpu.pan_x as f64);
        self.set_prop_f64("video-pan-y", cfg.video_gpu.pan_y as f64);
        self.set_prop_i64("brightness", cfg.video_gpu.brightness as i64);
        self.set_prop_i64("contrast", cfg.video_gpu.contrast as i64);
        self.set_prop_i64("saturation", cfg.video_gpu.saturation as i64);
        self.set_prop_i64("gamma", cfg.video_gpu.gamma as i64);
        self.set_prop_i64("hue", cfg.video_gpu.hue as i64);

        // Audio DSP & WASAPI
        self.set_prop_flag(
            "audio-exclusive",
            cfg.audio_eq.output_mode == "wasapi-exclusive",
        );
        self.set_prop_str("audio-device", &cfg.audio_eq.output_device_id);
        self.set_prop_i64("volume-max", cfg.audio_eq.max_volume_boost_pct as i64);
        self.set_prop_flag("audio-pitch-correction", cfg.audio_eq.pitch_correction);
        self.set_prop_str(
            "audio-channels",
            if cfg.audio_eq.channel_downmix == "auto" {
                "auto-safe"
            } else {
                &cfg.audio_eq.channel_downmix
            },
        );
        self.set_prop_f64(
            "audio-delay",
            (cfg.audio_eq.audio_sync_offset_ms as f64) / 1000.0,
        );
        self.set_prop_str("af", &build_mpv_audio_filter(&cfg.audio_eq));

        // Subtitles
        self.set_prop_str(
            "sub-ass-override",
            if cfg.subtitles.libass_override {
                "force"
            } else {
                "yes"
            },
        );
        self.set_prop_str("sub-font", &cfg.subtitles.font_family);
        self.set_prop_i64("sub-font-size", cfg.subtitles.font_size as i64);
        self.set_prop_flag("sub-bold", cfg.subtitles.font_weight >= 600);
        self.set_prop_str("sub-color", &cfg.subtitles.text_color);
        self.set_prop_f64("sub-border-size", cfg.subtitles.outline_thickness as f64);
        self.set_prop_f64("sub-shadow-offset", cfg.subtitles.shadow_depth as f64);
        self.set_prop_str(
            "sub-back-color",
            &format!(
                "0.0/0.0/0.0/{:.2}",
                cfg.subtitles.box_opacity.clamp(0.0, 1.0)
            ),
        );
        self.set_prop_i64("sub-margin-y", cfg.subtitles.vertical_margin_px as i64);
        self.set_prop_f64("sub-delay", (cfg.subtitles.sync_offset_ms as f64) / 1000.0);
        if cfg.subtitles.secondary_track > 0 {
            self.set_prop_i64("secondary-sid", cfg.subtitles.secondary_track as i64);
        } else {
            self.set_prop_str("secondary-sid", "no");
        }

        // Screenshot format (staging texture capture strictly on user request)
        self.set_prop_str("screenshot-format", &cfg.appearance.screenshot_format);
        self.set_prop_str("screenshot-directory", &cfg.appearance.screenshot_dir);
    }
}

impl Drop for MpvEngine {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                (self.mpv_terminate_destroy)(self.handle);
            }
            self.handle = ptr::null_mut();
        }
    }
}

fn map_hwdec(mode: &str) -> &'static str {
    match mode {
        "d3d11va" => "d3d11va,d3d11va-copy,auto-safe",
        "qsv" => "qsv,d3d11va-copy,auto-safe",
        "dxva2" => "dxva2,dxva2-copy,auto-safe",
        "sw" => "no",
        _ => "auto-safe",
    }
}

fn load_mpv_library() -> Result<Library, String> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("libmpv-2.dll"));
            candidates.push(dir.join("mpv-2.dll"));
            candidates.push(dir.join("resources").join("libmpv-2.dll"));
        }
    }
    candidates.push(PathBuf::from("libmpv-2.dll"));
    candidates.push(PathBuf::from("mpv-2.dll"));

    for c in &candidates {
        if let Ok(lib) = unsafe { Library::new(c) } {
            return Ok(lib);
        }
    }
    Err("libmpv-2.dll not found alongside AetherPlay.exe or in PATH. Place libmpv-2.dll next to the executable for zero-copy D3D11VA playback.".into())
}
