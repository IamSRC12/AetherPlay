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
    chrono_unix_ts, detect_next_episode, MediaStore, PinnedFolder, RecentMediaItem,
};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use thumbnails::{AmbientCornerColors, ThumbnailResult, ThumbnailWorker};
use tokio::sync::mpsc;

#[derive(Debug)]
pub enum EngineCommand {
    LoadMedia { path: String, start_pos: Option<f64> },
    StopMedia,
    SetPaused(bool),
    TogglePause,
    SeekAbsolute(f64),
    SeekRelative(f64),
    FrameStep(i32),
    SetVolume(f64),
    ToggleMute,
    SetSpeed(f64),
    SetTrack { track_type: String, id: i64 },
    SetSecondarySub(i64),
    AddExternalSub(String),
    SetSubDelayMs(i32),
    SetAudioDelayMs(i32),
    SetAbLoop(Option<f64>, Option<f64>),
    CaptureScreenshot(String),
    ApplyConfig(AppConfig),
}

pub struct AppState {
    pub config: Arc<Mutex<AppConfig>>,
    pub config_path: PathBuf,
    pub store: Arc<MediaStore>,
    pub thumb_worker: Arc<ThumbnailWorker>,
    pub cmd_tx: mpsc::Sender<EngineCommand>,
    pub snapshot: Arc<Mutex<PlaybackSnapshot>>,
    pub osd_visible: Arc<AtomicBool>,
    pub parent_hwnd: Arc<Mutex<isize>>,
    pub child_hwnd: Arc<Mutex<isize>>,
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
async fn update_config(state: State<'_, AppState>, mut next: AppConfig) -> Result<AppConfig, String> {
    next.sanitize();
    next.save_to(&state.config_path)?;
    if let Ok(mut guard) = state.config.lock() {
        *guard = next.clone();
    }
    if let Ok(hwnd) = state.parent_hwnd.lock() {
        win32_host::platform::apply_win11_backdrop(*hwnd, &next.appearance.theme);
    }
    let _ = state.cmd_tx.send(EngineCommand::ApplyConfig(next.clone())).await;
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
    let _ = state.cmd_tx.send(EngineCommand::ApplyConfig(parsed.clone())).await;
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
    let cfg = state.config.lock().map(|c| c.clone()).map_err(|e| e.to_string())?;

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
    state
        .cmd_tx
        .send(EngineCommand::AddExternalSub(path))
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
    state.thumb_worker.request(&path, timestamp_sec, duration_sec)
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
fn get_next_episode(current_path: String) -> Option<String> {
    detect_next_episode(&current_path)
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

fn spawn_engine_actor(
    app: AppHandle,
    parent_hwnd: isize,
    child_hwnd: isize,
    config: Arc<Mutex<AppConfig>>,
    store: Arc<MediaStore>,
    thumb_worker: Arc<ThumbnailWorker>,
    snapshot: Arc<Mutex<PlaybackSnapshot>>,
    osd_visible: Arc<AtomicBool>,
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
                                win32_host::platform::set_video_child_visible(
                                    parent_hwnd,
                                    child_hwnd,
                                    true,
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
                                    s.position_sec = start_pos.unwrap_or(0.0);
                                    s.paused = false;
                                }
                                if let Some(pos) = start_pos {
                                    engine.set_prop_str("start", &format!("{pos:.3}"));
                                } else {
                                    engine.set_prop_str("start", "none");
                                }
                                engine.command(&["loadfile", &path, "replace"]);
                                engine.set_prop_flag("pause", false);
                            }
                            EngineCommand::StopMedia => {
                                engine.command(&["stop"]);
                                win32_host::platform::set_video_child_visible(
                                    parent_hwnd,
                                    child_hwnd,
                                    false,
                                );
                                if let Ok(mut s) = snapshot.lock() {
                                    s.active_path = None;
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
                        win32_host::platform::set_video_child_visible(
                            parent_hwnd,
                            child_hwnd,
                            false,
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
                            let dur = engine.get_prop_f64("duration").unwrap_or(0.0);

                            let bg_meta = if let Ok(mut s) = snapshot.lock() {
                                s.tracks = tracks;
                                s.chapters = chapters;
                                s.telemetry = telemetry.clone();
                                s.duration_sec = dur;
                                s.active_path.clone().map(|p| {
                                    (p, s.title.clone(), s.folder.clone(), s.position_sec)
                                })
                            } else {
                                None
                            };

                            if let Some((path, title, folder, pos)) = bg_meta {
                                let is_incognito = config
                                    .lock()
                                    .map(|c| c.network_system.incognito_mode)
                                    .unwrap_or(false);
                                if !is_incognito {
                                    let tw = Arc::clone(&thumb_worker);
                                    let st = Arc::clone(&store);
                                    std::thread::spawn(move || {
                                        let thumb =
                                            tw.capture_sync(&path, pos.max(5.0)).unwrap_or_default();
                                        let _ = st.upsert_recent(&RecentMediaItem {
                                            path,
                                            title,
                                            folder,
                                            position_sec: pos,
                                            duration_sec: dur,
                                            last_played_ts: chrono_unix_ts(),
                                            resolution_label: if telemetry.height >= 2160 {
                                                "4K".into()
                                            } else if telemetry.height >= 1080 {
                                                "1080p".into()
                                            } else if telemetry.height > 0 {
                                                format!("{}p", telemetry.height)
                                            } else {
                                                String::new()
                                            },
                                            codec_label: telemetry.video_codec.to_uppercase(),
                                            hdr_label: if telemetry.pixel_format.contains("p010") {
                                                "10-bit".into()
                                            } else {
                                                "8-bit".into()
                                            },
                                            thumbnail_data_url: thumb,
                                            pinned: false,
                                        });
                                    });
                                }
                            }
                        } else if ev == MPV_EVENT_END_FILE {
                            if end_reason == Some(MPV_END_FILE_REASON_EOF) {
                                discrete_event = true;
                                let _ = app.emit("playback:ended", ());
                            }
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

            let snapshot = Arc::new(Mutex::new(PlaybackSnapshot {
                active_path: None,
                title: String::new(),
                folder: String::new(),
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
                parent_hwnd,
                child_hwnd,
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(
                event,
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }
            ) {
                if let Some(state) = window.try_state::<AppState>() {
                    let p = state.parent_hwnd.lock().map(|g| *g).unwrap_or(0);
                    let c = state.child_hwnd.lock().map(|g| *g).unwrap_or(0);
                    win32_host::platform::resize_video_child_hwnd(p, c);
                }
            }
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
            get_next_episode,
            open_file_location,
            scan_dlna_devices,
            trigger_sleep_shutdown
        ])
        .run(tauri::generate_context!())
        .expect("error while running AetherPlay");
}
