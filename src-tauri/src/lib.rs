mod config;
mod dsp;
mod mpv_ffi;
mod network;
mod store;
mod thumbnails;
mod win32_host;

use config::AppConfig;
use dsp::compute_eq_curve;
use mpv_ffi::{
    MpvEngine, PlaybackSnapshot, MPV_END_FILE_REASON_EOF, MPV_EVENT_END_FILE,
    MPV_EVENT_FILE_LOADED, MPV_EVENT_NONE, MPV_EVENT_PROPERTY_CHANGE,
};
use network::{discover_dlna_renderers, validate_stream_url, DlnaDevice};
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use store::{
    chrono_unix_ts, detect_next_episode, detect_prev_episode, is_audio_path, MediaStore,
    PinnedFolder, RecentMediaItem,
};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Position, Size,
    State, WindowEvent,
};
use thumbnails::{AmbientCornerColors, ThumbnailResult, ThumbnailWorker};
use tokio::sync::mpsc;

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum EngineCommand {
    LoadMedia {
        path: String,
        start_pos: Option<f64>,
    },
    StopMedia,
    SetPaused(bool),
    TogglePause,
    SeekAbsolute(f64),
    SeekRelative(f64),
    FrameStep(i32),
    SetVolume(f64),
    ToggleMute,
    SetSpeed(f64),
    SetTrack {
        track_type: String,
        id: i64,
    },
    SetSecondarySub(i64),
    AddExternalSub(String),
    SetSubDelayMs(i32),
    SetAudioDelayMs(i32),
    SetAbLoop(Option<f64>, Option<f64>),
    CaptureScreenshot(String),
    ApplyConfig(AppConfig),
}

#[derive(Debug, Clone)]
pub struct SavedWindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

pub struct AppState {
    pub config: Arc<Mutex<AppConfig>>,
    pub config_path: PathBuf,
    pub store: Arc<MediaStore>,
    pub thumb_worker: Arc<ThumbnailWorker>,
    pub cmd_tx: mpsc::Sender<EngineCommand>,
    pub snapshot: Arc<Mutex<PlaybackSnapshot>>,
    pub osd_visible: Arc<AtomicBool>,
    pub video_active: Arc<AtomicBool>,
    pub parent_hwnd: Arc<Mutex<isize>>,
    pub child_hwnd: Arc<Mutex<isize>>,
    pub saved_bounds: Arc<Mutex<Option<SavedWindowBounds>>>,
    pub launch_path: Arc<Mutex<Option<String>>>,
}

#[tauri::command]
async fn get_config(state: State<'_, AppState>) -> Result<AppConfig, String> {
    state
        .config
        .lock()
        .map(|c| c.clone())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_config(
    state: State<'_, AppState>,
    mut next: AppConfig,
) -> Result<AppConfig, String> {
    next.sanitize();
    next.save_to(&state.config_path)?;
    if let Ok(mut guard) = state.config.lock() {
        *guard = next.clone();
    }
    if !state.video_active.load(Ordering::Relaxed) {
        if let Ok(hwnd) = state.parent_hwnd.lock() {
            win32_host::platform::apply_win11_backdrop(*hwnd, &next.appearance.theme);
        }
    }
    let _ = state
        .cmd_tx
        .send(EngineCommand::ApplyConfig(next.clone()))
        .await;
    Ok(next)
}

#[tauri::command]
fn export_config_json(state: State<'_, AppState>) -> Result<String, String> {
    let guard = state.config.lock().map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&*guard).map_err(|e| e.to_string())
}

#[tauri::command]
async fn import_config_json(state: State<'_, AppState>, json: String) -> Result<AppConfig, String> {
    let mut parsed: AppConfig =
        serde_json::from_str(&json).map_err(|e| format!("Invalid config JSON: {e}"))?;
    parsed.sanitize();
    parsed.save_to(&state.config_path)?;
    if let Ok(mut guard) = state.config.lock() {
        *guard = parsed.clone();
    }
    let _ = state
        .cmd_tx
        .send(EngineCommand::ApplyConfig(parsed.clone()))
        .await;
    Ok(parsed)
}

#[tauri::command]
fn get_eq_response_curve(bands: Vec<config::EqBandConfig>) -> Vec<(f64, f64)> {
    compute_eq_curve(&bands, 96)
}

#[tauri::command]
async fn open_media(
    state: State<'_, AppState>,
    path: String,
    resume_from_history: Option<bool>,
) -> Result<(), String> {
    let validated = validate_stream_url(&path)?;
    let cfg = state
        .config
        .lock()
        .map(|c| c.clone())
        .map_err(|e| e.to_string())?;

    let start_pos = if resume_from_history.unwrap_or(cfg.playback.auto_resume) {
        state.store.get_resume_position(&validated)
    } else {
        None
    };

    if !cfg.network_system.incognito_mode {
        let p = Path::new(&validated);
        let title = p
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| validated.clone());
        let folder = p
            .parent()
            .map(|d| d.to_string_lossy().to_string())
            .unwrap_or_else(|| "Network Stream".into());
        let _ = state.store.upsert_recent(&RecentMediaItem {
            path: validated.clone(),
            title,
            folder,
            position_sec: start_pos.unwrap_or(0.0),
            duration_sec: 0.0,
            last_played_ts: chrono_unix_ts(),
            resolution_label: String::new(),
            codec_label: String::new(),
            hdr_label: String::new(),
            thumbnail_data_url: String::new(),
            pinned: false,
        });
    }

    state
        .cmd_tx
        .send(EngineCommand::LoadMedia {
            path: validated,
            start_pos,
        })
        .await
        .map_err(|e| format!("send load command: {e}"))
}

#[tauri::command]
async fn stop_playback(state: State<'_, AppState>) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::StopMedia)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_paused(state: State<'_, AppState>, paused: bool) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::SetPaused(paused))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn toggle_pause(state: State<'_, AppState>) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::TogglePause)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn seek_absolute(state: State<'_, AppState>, seconds: f64) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::SeekAbsolute(seconds.max(0.0)))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn seek_relative(state: State<'_, AppState>, delta_sec: f64) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::SeekRelative(delta_sec))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn frame_step(state: State<'_, AppState>, direction: i32) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::FrameStep(direction))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_volume(state: State<'_, AppState>, volume_pct: f64) -> Result<(), String> {
    let max_vol = state
        .config
        .lock()
        .map(|c| c.audio_eq.max_volume_boost_pct as f64)
        .unwrap_or(200.0);
    state
        .cmd_tx
        .send(EngineCommand::SetVolume(volume_pct.clamp(0.0, max_vol)))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn toggle_mute(state: State<'_, AppState>) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::ToggleMute)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_playback_speed(state: State<'_, AppState>, speed: f64) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::SetSpeed(speed.clamp(0.25, 4.0)))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_track(state: State<'_, AppState>, track_type: String, id: i64) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::SetTrack { track_type, id })
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_secondary_subtitle(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::SetSecondarySub(id))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn load_external_subtitle(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.starts_with('-') {
        return Err("Invalid subtitle file path".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("://")
        || [
            "smb:", "rtp:", "udp:", "http:", "https:", "rtsp:", "file:", "concat:", "subfile:",
            "pipe:", "data:", "lavfi:",
        ]
        .iter()
        .any(|p| lower.starts_with(p))
    {
        return Err("Remote or pseudo-protocol subtitle paths are not allowed".into());
    }
    let sub_path = Path::new(trimmed);
    if !sub_path.is_file() {
        return Err("Subtitle file does not exist".into());
    }
    let ext = sub_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .unwrap_or_default();
    const ALLOWED_SUB_EXTS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub", "idx", "sup", "lrc"];
    if !ALLOWED_SUB_EXTS.contains(&ext.as_str()) {
        return Err(format!("Unsupported subtitle extension: .{ext}"));
    }
    state
        .cmd_tx
        .send(EngineCommand::AddExternalSub(trimmed.to_string()))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_sub_delay_ms(state: State<'_, AppState>, delay_ms: i32) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::SetSubDelayMs(delay_ms))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_audio_delay_ms(state: State<'_, AppState>, delay_ms: i32) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::SetAudioDelayMs(delay_ms))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_ab_loop(
    state: State<'_, AppState>,
    a_sec: Option<f64>,
    b_sec: Option<f64>,
) -> Result<(), String> {
    state
        .cmd_tx
        .send(EngineCommand::SetAbLoop(a_sec, b_sec))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn capture_screenshot(state: State<'_, AppState>) -> Result<String, String> {
    let (dir, fmt) = {
        let cfg = state.config.lock().map_err(|e| e.to_string())?;
        (
            cfg.appearance.screenshot_dir.clone(),
            cfg.appearance.screenshot_format.clone(),
        )
    };
    std::fs::create_dir_all(&dir).map_err(|e| format!("create screenshot dir: {e}"))?;
    let out = PathBuf::from(dir).join(format!("AetherPlay_{}.{fmt}", chrono_unix_ts()));
    let out_str = out.to_string_lossy().to_string();
    state
        .cmd_tx
        .send(EngineCommand::CaptureScreenshot(out_str.clone()))
        .await
        .map_err(|e| e.to_string())?;
    Ok(out_str)
}

#[tauri::command]
fn set_osd_visible(state: State<'_, AppState>, visible: bool) {
    state.osd_visible.store(visible, Ordering::Relaxed);
}

#[tauri::command]
fn get_playback_snapshot(state: State<'_, AppState>) -> Result<PlaybackSnapshot, String> {
    state
        .snapshot
        .lock()
        .map(|s| s.clone())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn request_hover_thumbnail(
    state: State<'_, AppState>,
    path: String,
    timestamp_sec: f64,
    duration_sec: f64,
) -> Option<ThumbnailResult> {
    state
        .thumb_worker
        .request(&path, timestamp_sec, duration_sec)
}

#[tauri::command]
async fn sample_ambient_glow(
    state: State<'_, AppState>,
    path: String,
    timestamp_sec: f64,
) -> Result<Option<AmbientCornerColors>, String> {
    let worker = Arc::clone(&state.thumb_worker);
    tokio::task::spawn_blocking(move || worker.sample_ambient_corners(&path, timestamp_sec))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_recents(state: State<'_, AppState>) -> Result<Vec<RecentMediaItem>, String> {
    state.store.list_recents()
}

#[tauri::command]
fn toggle_pin_recent(state: State<'_, AppState>, path: String) -> Result<bool, String> {
    state.store.toggle_pin_recent(&path)
}

#[tauri::command]
fn remove_recent(state: State<'_, AppState>, path: String) -> Result<(), String> {
    state.store.remove_recent(&path)
}

#[tauri::command]
fn clear_recents_and_cache(state: State<'_, AppState>) -> Result<(), String> {
    state.thumb_worker.clear();
    state.store.clear_recents()
}

#[tauri::command]
fn get_thumb_cache_stats(state: State<'_, AppState>) -> (usize, usize) {
    state.thumb_worker.stats()
}

#[tauri::command]
fn pin_library_folder(
    state: State<'_, AppState>,
    path: String,
    label: Option<String>,
) -> Result<(), String> {
    state.store.pin_folder(&path, label)
}

#[tauri::command]
fn unpin_library_folder(state: State<'_, AppState>, path: String) -> Result<(), String> {
    state.store.unpin_folder(&path)
}

#[tauri::command]
fn list_library_folders(state: State<'_, AppState>) -> Result<Vec<PinnedFolder>, String> {
    state.store.list_pinned_folders()
}

#[tauri::command]
fn take_launch_media_path(state: State<'_, AppState>) -> Option<String> {
    state.launch_path.lock().ok().and_then(|mut g| g.take())
}

#[tauri::command]
fn get_next_episode(current_path: String) -> Option<String> {
    detect_next_episode(&current_path)
}

#[tauri::command]
fn get_prev_episode(current_path: String) -> Option<String> {
    detect_prev_episode(&current_path)
}

#[tauri::command]
fn set_mini_player(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
    media_kind: Option<String>,
) -> Result<(), String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found".to_string())?;

    if enabled {
        if win.is_fullscreen().unwrap_or(false) {
            let _ = win.set_fullscreen(false);
        }
        let was_maximized = win.is_maximized().unwrap_or(false);
        if let Ok(mut guard) = state.saved_bounds.lock() {
            if guard.is_none() {
                let pos = win
                    .outer_position()
                    .unwrap_or(PhysicalPosition::new(100, 100));
                let size = win.outer_size().unwrap_or(PhysicalSize::new(1280, 760));
                *guard = Some(SavedWindowBounds {
                    x: pos.x,
                    y: pos.y,
                    width: size.width,
                    height: size.height,
                    maximized: was_maximized,
                });
            }
        }
        if was_maximized {
            let _ = win.unmaximize();
        }
        let _ = win.set_min_size(Some(Size::Logical(LogicalSize::new(320.0, 120.0))));
        let (target_w, target_h) = if media_kind.as_deref() == Some("audio") {
            (420.0, 160.0)
        } else {
            (460.0, 260.0)
        };
        let _ = win.set_size(Size::Logical(LogicalSize::new(target_w, target_h)));
        let _ = win.set_always_on_top(true);

        if let Ok(Some(mon)) = win.current_monitor() {
            let wa = mon.work_area();
            let scale = mon.scale_factor();
            let phys_w = (target_w * scale).round() as i32;
            let phys_h = (target_h * scale).round() as i32;
            let margin = (24.0 * scale).round() as i32;
            let x = wa.position.x + (wa.size.width as i32 - phys_w - margin).max(0);
            let y = wa.position.y + (wa.size.height as i32 - phys_h - margin).max(0);
            let _ = win.set_position(Position::Physical(PhysicalPosition::new(x, y)));
        }
    } else {
        let _ = win.set_min_size(Some(Size::Logical(LogicalSize::new(820.0, 500.0))));
        let bounds = state.saved_bounds.lock().ok().and_then(|mut g| g.take());
        if let Some(b) = bounds {
            let _ = win.set_size(Size::Physical(PhysicalSize::new(b.width, b.height)));
            let _ = win.set_position(Position::Physical(PhysicalPosition::new(b.x, b.y)));
            if b.maximized {
                let _ = win.maximize();
            }
        } else {
            let _ = win.set_size(Size::Logical(LogicalSize::new(1280.0, 760.0)));
            let _ = win.center();
        }
        let always_on_top = state
            .config
            .lock()
            .map(|c| {
                c.appearance.always_on_top == "always"
                    || (c.appearance.always_on_top == "playing"
                        && state
                            .snapshot
                            .lock()
                            .map(|s| s.active_path.is_some() && !s.paused)
                            .unwrap_or(false))
            })
            .unwrap_or(false);
        let _ = win.set_always_on_top(always_on_top);
    }

    let p = state.parent_hwnd.lock().map(|g| *g).unwrap_or(0);
    let c = state.child_hwnd.lock().map(|g| *g).unwrap_or(0);
    win32_host::platform::resize_video_child_hwnd(p, c, state.video_active.load(Ordering::Relaxed));
    Ok(())
}

#[tauri::command]
fn open_file_location(path: String) -> Result<(), String> {
    win32_host::open_file_location_in_explorer(&path)
}

#[tauri::command]
async fn scan_dlna_devices() -> Result<Vec<DlnaDevice>, String> {
    tokio::task::spawn_blocking(|| discover_dlna_renderers(900))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn trigger_sleep_shutdown() -> Result<(), String> {
    win32_host::trigger_windows_shutdown()
}

#[allow(clippy::too_many_arguments)]
fn spawn_engine_actor(
    app: AppHandle,
    parent_hwnd: isize,
    child_hwnd: isize,
    config: Arc<Mutex<AppConfig>>,
    store: Arc<MediaStore>,
    thumb_worker: Arc<ThumbnailWorker>,
    snapshot: Arc<Mutex<PlaybackSnapshot>>,
    osd_visible: Arc<AtomicBool>,
    video_active: Arc<AtomicBool>,
    mut cmd_rx: mpsc::Receiver<EngineCommand>,
) {
    std::thread::Builder::new()
        .name("aether-mpv-actor".into())
        .spawn(move || {
            let initial_cfg = config.lock().map(|c| c.clone()).unwrap_or_default();
            let mpv = match MpvEngine::load_and_init(child_hwnd, &initial_cfg) {
                Ok(engine) => {
                    if let Ok(mut s) = snapshot.lock() {
                        s.mpv_available = true;
                        s.backend_status = "D3D11VA Zero-Copy Ready".into();
                    }
                    Some(engine)
                }
                Err(err) => {
                    if let Ok(mut s) = snapshot.lock() {
                        s.mpv_available = false;
                        s.backend_status = err;
                    }
                    None
                }
            };

            let mut last_emit = std::time::Instant::now();
            let mut last_checkpoint = std::time::Instant::now();

            loop {
                let mut discrete_event = false;

                while let Ok(cmd) = cmd_rx.try_recv() {
                    if let Some(ref engine) = mpv {
                        discrete_event = true;
                        match cmd {
                            EngineCommand::LoadMedia { path, start_pos } => {
                                let audio_only = is_audio_path(&path);
                                video_active.store(!audio_only, Ordering::Relaxed);
                                let theme_mode = config
                                    .lock()
                                    .map(|c| c.appearance.theme.clone())
                                    .unwrap_or_else(|_| "obsidian".into());
                                win32_host::platform::set_video_child_visible(
                                    parent_hwnd,
                                    child_hwnd,
                                    !audio_only,
                                    &theme_mode,
                                );
                                if let Ok(mut s) = snapshot.lock() {
                                    let p = Path::new(&path);
                                    s.active_path = Some(path.clone());
                                    s.title = p
                                        .file_stem()
                                        .map(|x| x.to_string_lossy().to_string())
                                        .unwrap_or_else(|| path.clone());
                                    s.folder = p
                                        .parent()
                                        .map(|x| x.to_string_lossy().to_string())
                                        .unwrap_or_default();
                                    s.media_type =
                                        if audio_only { "audio" } else { "video" }.into();
                                    s.artist.clear();
                                    s.album.clear();
                                    s.cover_data_url.clear();
                                    s.sample_rate_hz = 0;
                                    s.channels = 0;
                                    s.position_sec = start_pos.unwrap_or(0.0);
                                    s.paused = false;
                                }
                                engine.set_prop_str("vid", if audio_only { "no" } else { "auto" });
                                if let Some(pos) = start_pos {
                                    engine.set_prop_str("start", &format!("{pos:.3}"));
                                } else {
                                    engine.set_prop_str("start", "none");
                                }
                                engine.command(&["loadfile", &path, "replace"]);
                                engine.set_prop_flag("pause", false);
                            }
                            EngineCommand::StopMedia => {
                                let final_pos = engine.get_prop_f64("time-pos");
                                let final_dur = engine.get_prop_f64("duration");
                                engine.command(&["stop"]);
                                video_active.store(false, Ordering::Relaxed);
                                let theme_mode = config
                                    .lock()
                                    .map(|c| c.appearance.theme.clone())
                                    .unwrap_or_else(|_| "obsidian".into());
                                win32_host::platform::set_video_child_visible(
                                    parent_hwnd,
                                    child_hwnd,
                                    false,
                                    &theme_mode,
                                );
                                let is_incognito = config
                                    .lock()
                                    .map(|c| c.network_system.incognito_mode)
                                    .unwrap_or(false);
                                if let Ok(mut s) = snapshot.lock() {
                                    if !is_incognito {
                                        if let Some(ref active) = s.active_path {
                                            let pos = final_pos.unwrap_or(s.position_sec);
                                            let dur = final_dur.unwrap_or(s.duration_sec);
                                            if pos > 1.0 {
                                                let _ = store.update_position(active, pos, dur);
                                            }
                                        }
                                    }
                                    s.active_path = None;
                                    s.media_type = "video".into();
                                    s.artist.clear();
                                    s.album.clear();
                                    s.cover_data_url.clear();
                                    s.sample_rate_hz = 0;
                                    s.channels = 0;
                                    s.paused = true;
                                    s.position_sec = 0.0;
                                    s.duration_sec = 0.0;
                                    s.chapters.clear();
                                    s.tracks.clear();
                                }
                                let _ = app.emit("playback:stopped", ());
                                discrete_event = false;
                            }
                            EngineCommand::SetPaused(p) => engine.set_prop_flag("pause", p),
                            EngineCommand::TogglePause => engine.command(&["cycle", "pause"]),
                            EngineCommand::SeekAbsolute(sec) => {
                                engine.command(&["seek", &format!("{sec:.3}"), "absolute"]);
                            }
                            EngineCommand::SeekRelative(delta) => {
                                engine.command(&["seek", &format!("{delta:.3}"), "relative"]);
                            }
                            EngineCommand::FrameStep(dir) => {
                                if dir >= 0 {
                                    engine.command(&["frame-step"]);
                                } else {
                                    engine.command(&["frame-back-step"]);
                                }
                            }
                            EngineCommand::SetVolume(vol) => {
                                engine.set_prop_f64("volume", vol);
                                if let Ok(mut s) = snapshot.lock() {
                                    s.volume_pct = vol;
                                }
                            }
                            EngineCommand::ToggleMute => engine.command(&["cycle", "mute"]),
                            EngineCommand::SetSpeed(spd) => engine.set_prop_f64("speed", spd),
                            EngineCommand::SetTrack { track_type, id } => {
                                let prop = match track_type.as_str() {
                                    "audio" => "aid",
                                    "sub" => "sid",
                                    _ => "vid",
                                };
                                if id <= 0 {
                                    engine.set_prop_str(prop, "no");
                                } else {
                                    engine.set_prop_i64(prop, id);
                                }
                                let tracks = engine.read_tracks();
                                if let Ok(mut s) = snapshot.lock() {
                                    s.tracks = tracks;
                                }
                            }
                            EngineCommand::SetSecondarySub(id) => {
                                if id <= 0 {
                                    engine.set_prop_str("secondary-sid", "no");
                                } else {
                                    engine.set_prop_i64("secondary-sid", id);
                                }
                            }
                            EngineCommand::AddExternalSub(path) => {
                                engine.command(&["sub-add", &path, "select"]);
                                let tracks = engine.read_tracks();
                                if let Ok(mut s) = snapshot.lock() {
                                    s.tracks = tracks;
                                }
                            }
                            EngineCommand::SetSubDelayMs(ms) => {
                                engine.set_prop_f64("sub-delay", (ms as f64) / 1000.0);
                                if let Ok(mut s) = snapshot.lock() {
                                    s.sub_delay_ms = ms;
                                }
                            }
                            EngineCommand::SetAudioDelayMs(ms) => {
                                engine.set_prop_f64("audio-delay", (ms as f64) / 1000.0);
                                if let Ok(mut s) = snapshot.lock() {
                                    s.audio_delay_ms = ms;
                                }
                            }
                            EngineCommand::SetAbLoop(a, b) => {
                                match a {
                                    Some(val) => engine.set_prop_f64("ab-loop-a", val),
                                    None => engine.set_prop_str("ab-loop-a", "no"),
                                }
                                match b {
                                    Some(val) => engine.set_prop_f64("ab-loop-b", val),
                                    None => engine.set_prop_str("ab-loop-b", "no"),
                                }
                            }
                            EngineCommand::CaptureScreenshot(out_path) => {
                                engine.command(&["screenshot-to-file", &out_path, "video"]);
                            }
                            EngineCommand::ApplyConfig(cfg) => {
                                engine.apply_config(&cfg);
                            }
                        }
                    } else if let EngineCommand::StopMedia = cmd {
                        video_active.store(false, Ordering::Relaxed);
                        let theme_mode = config
                            .lock()
                            .map(|c| c.appearance.theme.clone())
                            .unwrap_or_else(|_| "obsidian".into());
                        win32_host::platform::set_video_child_visible(
                            parent_hwnd,
                            child_hwnd,
                            false,
                            &theme_mode,
                        );
                        if let Ok(mut s) = snapshot.lock() {
                            s.active_path = None;
                        }
                        let _ = app.emit("playback:stopped", ());
                    }
                }

                if let Some(ref engine) = mpv {
                    loop {
                        let (ev, end_reason) = engine.poll_event(0.01);
                        if ev == MPV_EVENT_NONE {
                            break;
                        }
                        if ev == MPV_EVENT_PROPERTY_CHANGE {
                            discrete_event = true;
                        } else if ev == MPV_EVENT_FILE_LOADED {
                            discrete_event = true;
                            let tracks = engine.read_tracks();
                            let chapters = engine.read_chapters();
                            let telemetry = engine.read_telemetry();
                            let (tag_title, artist, album, sample_rate_hz, channels) =
                                engine.read_audio_tags();
                            let dur = engine.get_prop_f64("duration").unwrap_or(0.0);

                            let bg_meta = if let Ok(mut s) = snapshot.lock() {
                                let path_str = s.active_path.clone().unwrap_or_default();
                                let audio_only = is_audio_path(&path_str)
                                    || (telemetry.width <= 0
                                        && !tracks.iter().any(|t| t.track_type == "video"));
                                video_active.store(!audio_only, Ordering::Relaxed);
                                let theme_mode = config
                                    .lock()
                                    .map(|c| c.appearance.theme.clone())
                                    .unwrap_or_else(|_| "obsidian".into());
                                win32_host::platform::set_video_child_visible(
                                    parent_hwnd,
                                    child_hwnd,
                                    !audio_only,
                                    &theme_mode,
                                );

                                s.media_type = if audio_only { "audio" } else { "video" }.into();
                                if audio_only && !tag_title.is_empty() {
                                    s.title = tag_title;
                                }
                                s.artist = artist;
                                s.album = album;
                                s.sample_rate_hz = sample_rate_hz;
                                s.channels = channels;
                                s.tracks = tracks;
                                s.chapters = chapters;
                                s.telemetry = telemetry.clone();
                                s.duration_sec = dur;
                                s.active_path.clone().map(|p| {
                                    (
                                        p,
                                        s.title.clone(),
                                        s.folder.clone(),
                                        s.position_sec,
                                        audio_only,
                                    )
                                })
                            } else {
                                None
                            };

                            if let Some((path, title, folder, pos, audio_only)) = bg_meta {
                                let tw = Arc::clone(&thumb_worker);
                                let st = Arc::clone(&store);
                                let snap_arc = Arc::clone(&snapshot);
                                let app_handle = app.clone();
                                let is_incognito = config
                                    .lock()
                                    .map(|c| c.network_system.incognito_mode)
                                    .unwrap_or(false);
                                std::thread::spawn(move || {
                                    let thumb = if audio_only {
                                        tw.extract_album_art(&path).unwrap_or_default()
                                    } else {
                                        tw.capture_sync(&path, pos.max(5.0)).unwrap_or_default()
                                    };
                                    if audio_only && !thumb.is_empty() {
                                        if let Ok(mut s) = snap_arc.lock() {
                                            if s.active_path.as_deref() == Some(&path) {
                                                s.cover_data_url = thumb.clone();
                                                let _ =
                                                    app_handle.emit("playback:snapshot", s.clone());
                                            }
                                        }
                                    }
                                    if !is_incognito {
                                        let _ = st.upsert_recent(&RecentMediaItem {
                                            path,
                                            title,
                                            folder,
                                            position_sec: pos,
                                            duration_sec: dur,
                                            last_played_ts: chrono_unix_ts(),
                                            resolution_label: if audio_only {
                                                "Audio".into()
                                            } else if telemetry.height >= 2160 {
                                                "4K".into()
                                            } else if telemetry.height >= 1080 {
                                                "1080p".into()
                                            } else if telemetry.height > 0 {
                                                format!("{}p", telemetry.height)
                                            } else {
                                                String::new()
                                            },
                                            codec_label: if audio_only {
                                                telemetry.audio_codec.to_uppercase()
                                            } else {
                                                telemetry.video_codec.to_uppercase()
                                            },
                                            hdr_label: if audio_only {
                                                if sample_rate_hz > 0 {
                                                    format!(
                                                        "{:.1} kHz",
                                                        sample_rate_hz as f64 / 1000.0
                                                    )
                                                } else {
                                                    "Studio".into()
                                                }
                                            } else if telemetry.pixel_format.contains("p010") {
                                                "10-bit".into()
                                            } else {
                                                "8-bit".into()
                                            },
                                            thumbnail_data_url: thumb,
                                            pinned: false,
                                        });
                                    }
                                });
                            }
                        } else if ev == MPV_EVENT_END_FILE
                            && end_reason == Some(MPV_END_FILE_REASON_EOF)
                        {
                            discrete_event = true;
                            let _ = app.emit("playback:ended", ());
                        }
                    }

                    // 15 Hz coalesced emission ONLY when OSD is visible; 0 Hz periodic polling when hidden
                    let osd_up = osd_visible.load(Ordering::Relaxed);
                    if discrete_event || (osd_up && last_emit.elapsed().as_millis() >= 66) {
                        if let Ok(mut s) = snapshot.lock() {
                            if s.active_path.is_some() {
                                s.paused = engine.get_prop_flag("pause").unwrap_or(s.paused);
                                s.position_sec =
                                    engine.get_prop_f64("time-pos").unwrap_or(s.position_sec);
                                s.duration_sec =
                                    engine.get_prop_f64("duration").unwrap_or(s.duration_sec);
                                s.buffered_end_sec = engine
                                    .get_prop_f64("demuxer-cache-time")
                                    .unwrap_or(s.position_sec);
                                s.volume_pct =
                                    engine.get_prop_f64("volume").unwrap_or(s.volume_pct);
                                s.muted = engine.get_prop_flag("mute").unwrap_or(s.muted);
                                s.speed = engine.get_prop_f64("speed").unwrap_or(s.speed);
                                s.tracks = engine.read_tracks();
                                s.telemetry = engine.read_telemetry();
                                let _ = app.emit("playback:snapshot", s.clone());
                            }
                        }
                        last_emit = std::time::Instant::now();
                    }

                    // Persist resume checkpoint every 3s without touching UI thread
                    if last_checkpoint.elapsed().as_secs() >= 3 {
                        if let Ok(s) = snapshot.lock() {
                            if let Some(ref path) = s.active_path {
                                let is_incognito = config
                                    .lock()
                                    .map(|c| c.network_system.incognito_mode)
                                    .unwrap_or(false);
                                if !is_incognito && s.position_sec > 1.0 {
                                    let _ =
                                        store.update_position(path, s.position_sec, s.duration_sec);
                                }
                            }
                        }
                        last_checkpoint = std::time::Instant::now();
                    }
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
            }
        })
        .ok();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let proj_dirs = directories::ProjectDirs::from("dev", "aetherplay", "AetherPlay")
                .ok_or("Could not resolve app data directory")?;
            let data_dir = proj_dirs.data_local_dir().to_path_buf();
            let config_path = data_dir.join("config.json");
            let db_path = data_dir.join("aetherplay.db");

            let config = Arc::new(Mutex::new(AppConfig::load_or_create(&config_path)));
            let store = Arc::new(MediaStore::open(&db_path)?);
            let max_thumbs = config
                .lock()
                .map(|c| c.network_system.max_thumb_cache_entries)
                .unwrap_or(64);
            let thumb_worker = Arc::new(ThumbnailWorker::start(max_thumbs, app.handle().clone()));
            let osd_visible = Arc::new(AtomicBool::new(true));
            let video_active = Arc::new(AtomicBool::new(false));

            let snapshot = Arc::new(Mutex::new(PlaybackSnapshot {
                active_path: None,
                title: String::new(),
                folder: String::new(),
                media_type: "video".into(),
                artist: String::new(),
                album: String::new(),
                cover_data_url: String::new(),
                sample_rate_hz: 0,
                channels: 0,
                paused: true,
                position_sec: 0.0,
                duration_sec: 0.0,
                buffered_end_sec: 0.0,
                volume_pct: 100.0,
                muted: false,
                speed: 1.0,
                audio_delay_ms: 0,
                sub_delay_ms: 0,
                chapters: Vec::new(),
                tracks: Vec::new(),
                telemetry: Default::default(),
                backend_status: "Initializing".into(),
                mpv_available: false,
            }));

            let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCommand>(256);

            let parent_hwnd = Arc::new(Mutex::new(0isize));
            let child_hwnd = Arc::new(Mutex::new(0isize));
            let saved_bounds = Arc::new(Mutex::new(None));
            let initial_arg = std::env::args()
                .skip(1)
                .find(|a| !a.starts_with('-') && Path::new(a).is_file());
            let launch_path = Arc::new(Mutex::new(initial_arg));

            if let Some(main_win) = app.get_webview_window("main") {
                if let Some(p_hwnd) = win32_host::platform::parent_hwnd_from_webview(&main_win) {
                    if let Ok(mut g) = parent_hwnd.lock() {
                        *g = p_hwnd;
                    }
                    let theme = config
                        .lock()
                        .map(|c| c.appearance.theme.clone())
                        .unwrap_or_else(|_| "obsidian".into());
                    win32_host::platform::apply_win11_backdrop(p_hwnd, &theme);
                    if let Ok(c_hwnd) = win32_host::platform::create_video_child_hwnd(p_hwnd) {
                        if let Ok(mut cg) = child_hwnd.lock() {
                            *cg = c_hwnd;
                        }
                    }
                }
            }

            let resolved_parent = parent_hwnd.lock().map(|g| *g).unwrap_or(0);
            let resolved_child = child_hwnd.lock().map(|g| *g).unwrap_or(0);
            spawn_engine_actor(
                app.handle().clone(),
                resolved_parent,
                resolved_child,
                Arc::clone(&config),
                Arc::clone(&store),
                Arc::clone(&thumb_worker),
                Arc::clone(&snapshot),
                Arc::clone(&osd_visible),
                Arc::clone(&video_active),
                cmd_rx,
            );

            app.manage(AppState {
                config,
                config_path,
                store,
                thumb_worker,
                cmd_tx,
                snapshot,
                osd_visible,
                video_active,
                parent_hwnd,
                child_hwnd,
                saved_bounds,
                launch_path,
            });

            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::Moved(_)
            | WindowEvent::Resized(_)
            | WindowEvent::ScaleFactorChanged { .. }
            | WindowEvent::Focused(true) => {
                if let Some(state) = window.try_state::<AppState>() {
                    let p = state.parent_hwnd.lock().map(|g| *g).unwrap_or(0);
                    let c = state.child_hwnd.lock().map(|g| *g).unwrap_or(0);
                    let active = state.video_active.load(Ordering::Relaxed);
                    win32_host::platform::resize_video_child_hwnd(p, c, active);
                }
            }
            WindowEvent::Destroyed => {
                if let Some(state) = window.try_state::<AppState>() {
                    let c = state.child_hwnd.lock().map(|g| *g).unwrap_or(0);
                    win32_host::platform::destroy_video_child_hwnd(c);
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            update_config,
            export_config_json,
            import_config_json,
            get_eq_response_curve,
            open_media,
            stop_playback,
            set_paused,
            toggle_pause,
            seek_absolute,
            seek_relative,
            frame_step,
            set_volume,
            toggle_mute,
            set_playback_speed,
            set_track,
            set_secondary_subtitle,
            load_external_subtitle,
            set_sub_delay_ms,
            set_audio_delay_ms,
            set_ab_loop,
            capture_screenshot,
            set_osd_visible,
            get_playback_snapshot,
            request_hover_thumbnail,
            sample_ambient_glow,
            list_recents,
            toggle_pin_recent,
            remove_recent,
            clear_recents_and_cache,
            get_thumb_cache_stats,
            pin_library_folder,
            unpin_library_folder,
            list_library_folders,
            take_launch_media_path,
            get_next_episode,
            get_prev_episode,
            set_mini_player,
            open_file_location,
            scan_dlna_devices,
            trigger_sleep_shutdown
        ])
        .run(tauri::generate_context!())
        .expect("error while running AetherPlay");
}
