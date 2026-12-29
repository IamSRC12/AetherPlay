use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EqBandConfig {
    pub id: String,
    pub label: String,
    pub filter_type: String, // "lowshelf" | "peaking" | "highshelf"
    pub freq_hz: f32,
    pub q: f32,
    pub gain_db: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackSettings {
    pub auto_resume: bool,
    pub auto_play_next_in_folder: bool,
    pub default_seek_step_sec: u32, // 5 | 10 | 30
    pub playback_speed: f64,        // 0.25 .. 4.0 (0.05 increments)
    pub hold_space_boost_speed: f64,
    pub sleep_timer_minutes: u32,   // 0 = disabled
    pub auto_shutdown_after_playback: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoGpuSettings {
    pub hw_decoder: String,        // "d3d11va" | "qsv" | "dxva2" | "sw"
    pub scaler: String,            // "bilinear" | "bicubic" | "lanczos" | "spline36"
    pub hdr_tonemap: String,       // "hable" | "bt.2390" | "reinhard"
    pub deinterlace: bool,
    pub aspect_ratio: String,      // "fit" | "fill" | "16:9" | "21:9" | "4:3"
    pub rotation_deg: i32,         // 0 | 90 | 180 | 270
    pub mirror_horizontal: bool,
    pub zoom_percent: i32,         // 50 .. 300
    pub pan_x: f32,                // -1.0 .. 1.0
    pub pan_y: f32,                // -1.0 .. 1.0
    pub brightness: i32,           // -100 .. 100
    pub contrast: i32,             // -100 .. 100
    pub saturation: i32,           // -100 .. 100
    pub gamma: i32,                // -100 .. 100
    pub hue: i32,                  // -100 .. 100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioEqSettings {
    pub output_mode: String,       // "wasapi-shared" | "wasapi-exclusive"
    pub output_device_id: String,  // "auto" or WASAPI device name
    pub max_volume_boost_pct: u32, // 100 .. 200
    pub soft_limiter: bool,
    pub night_mode_compressor: bool,
    pub eq_enabled: bool,
    pub eq_preset: String,
    pub eq_bands: Vec<EqBandConfig>,
    pub pitch_correction: bool,
    pub channel_downmix: String,   // "auto" | "stereo" | "mono" | "5.1"
    pub audio_sync_offset_ms: i32, // -5000 .. +5000 (25ms steps)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleSettings {
    pub primary_track: i32,
    pub secondary_track: i32,
    pub libass_override: bool,
    pub font_family: String,
    pub font_size: u32,
    pub font_weight: u32,
    pub text_color: String,
    pub outline_thickness: f32,
    pub shadow_depth: f32,
    pub box_opacity: f32,          // 0.0 .. 1.0
    pub vertical_margin_px: i32,
    pub sync_offset_ms: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceSettings {
    pub theme: String,             // "obsidian" | "oled" | "mica"
    pub accent_color: String,      // default "#6366F1"
    pub ambient_glow: bool,
    pub osd_timeout_sec: u32,      // 1 .. 5
    pub always_on_top: String,     // "never" | "always" | "playing"
    pub borderless_snapping: bool,
    pub screenshot_format: String, // "png" | "webp"
    pub screenshot_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutSettings {
    pub bindings: BTreeMap<String, String>,
    pub mouse_wheel_action: String, // "volume" | "seek"
    pub double_click_action: String, // "fullscreen" | "play_pause"
    pub screen_lock_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSystemSettings {
    pub lan_buffer_mb: u32,
    pub dlna_discovery: bool,
    pub incognito_mode: bool,
    pub max_thumb_cache_entries: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub playback: PlaybackSettings,
    pub video_gpu: VideoGpuSettings,
    pub audio_eq: AudioEqSettings,
    pub subtitles: SubtitleSettings,
    pub appearance: AppearanceSettings,
    pub shortcuts: ShortcutSettings,
    pub network_system: NetworkSystemSettings,
}

pub fn default_eq_bands() -> Vec<EqBandConfig> {
    vec![
        EqBandConfig {
            id: "low-shelf".into(),
            label: "Low Shelf".into(),
            filter_type: "lowshelf".into(),
            freq_hz: 80.0,
            q: 0.707,
            gain_db: 0.0,
        },
        EqBandConfig {
            id: "low-mid".into(),
            label: "Warmth".into(),
            filter_type: "peaking".into(),
            freq_hz: 250.0,
            q: 1.0,
            gain_db: 0.0,
        },
        EqBandConfig {
            id: "mid".into(),
            label: "Presence".into(),
            filter_type: "peaking".into(),
            freq_hz: 1000.0,
            q: 1.0,
            gain_db: 0.0,
        },
        EqBandConfig {
            id: "high-mid".into(),
            label: "Clarity".into(),
            filter_type: "peaking".into(),
            freq_hz: 4000.0,
            q: 1.1,
            gain_db: 0.0,
        },
        EqBandConfig {
            id: "high-shelf".into(),
            label: "Air".into(),
            filter_type: "highshelf".into(),
            freq_hz: 12000.0,
            q: 0.707,
            gain_db: 0.0,
        },
    ]
}

pub fn default_shortcuts() -> BTreeMap<String, String> {
    let pairs = [
        ("playPause", "Space"),
        ("seekBack", "ArrowLeft"),
        ("seekForward", "ArrowRight"),
        ("volumeUp", "ArrowUp"),
        ("volumeDown", "ArrowDown"),
        ("mute", "M"),
        ("fullscreen", "F"),
        ("frameStepForward", "."),
        ("frameStepBackward", ","),
        ("speedDecrease", "["),
        ("speedIncrease", "]"),
        ("speedReset", "Backspace"),
        ("cycleAspect", "A"),
        ("screenshot", "S"),
        ("toggleGeekHud", "Tab"),
        ("subSyncEarlier", "Z"),
        ("subSyncLater", "X"),
        ("toggleSubtitles", "V"),
        ("cycleAudioTrack", "#"),
        ("abLoop", "L"),
        ("commandPalette", "Ctrl+K"),
        ("openSettings", "Ctrl+,"),
        ("goHome", "Escape"),
    ];
    pairs
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

impl Default for AppConfig {
    fn default() -> Self {
        let pictures = directories::UserDirs::new()
            .and_then(|u| u.picture_dir().map(|p| p.join("AetherPlay")))
            .unwrap_or_else(|| PathBuf::from("Screenshots"));

        Self {
            playback: PlaybackSettings {
                auto_resume: true,
                auto_play_next_in_folder: true,
                default_seek_step_sec: 10,
                playback_speed: 1.0,
                hold_space_boost_speed: 2.0,
                sleep_timer_minutes: 0,
                auto_shutdown_after_playback: false,
            },
            video_gpu: VideoGpuSettings {
                hw_decoder: "d3d11va".into(),
                scaler: "spline36".into(),
                hdr_tonemap: "bt.2390".into(),
                deinterlace: false,
                aspect_ratio: "fit".into(),
                rotation_deg: 0,
                mirror_horizontal: false,
                zoom_percent: 100,
                pan_x: 0.0,
                pan_y: 0.0,
                brightness: 0,
                contrast: 0,
                saturation: 0,
                gamma: 0,
                hue: 0,
            },
            audio_eq: AudioEqSettings {
                output_mode: "wasapi-shared".into(),
                output_device_id: "auto".into(),
                max_volume_boost_pct: 200,
                soft_limiter: true,
                night_mode_compressor: false,
                eq_enabled: false,
                eq_preset: "Flat".into(),
                eq_bands: default_eq_bands(),
                pitch_correction: true,
                channel_downmix: "auto".into(),
                audio_sync_offset_ms: 0,
            },
            subtitles: SubtitleSettings {
                primary_track: 1,
                secondary_track: 0,
                libass_override: false,
                font_family: "Plus Jakarta Sans".into(),
                font_size: 42,
                font_weight: 600,
                text_color: "#F4F4F5".into(),
                outline_thickness: 2.0,
                shadow_depth: 1.2,
                box_opacity: 0.0,
                vertical_margin_px: 36,
                sync_offset_ms: 0,
            },
            appearance: AppearanceSettings {
                theme: "obsidian".into(),
                accent_color: "#6366F1".into(),
                ambient_glow: true,
                osd_timeout_sec: 3,
                always_on_top: "never".into(),
                borderless_snapping: true,
                screenshot_format: "png".into(),
                screenshot_dir: pictures.to_string_lossy().to_string(),
            },
            shortcuts: ShortcutSettings {
                bindings: default_shortcuts(),
                mouse_wheel_action: "volume".into(),
                double_click_action: "fullscreen".into(),
                screen_lock_enabled: false,
            },
            network_system: NetworkSystemSettings {
                lan_buffer_mb: 64,
                dlna_discovery: true,
                incognito_mode: false,
                max_thumb_cache_entries: 64,
            },
        }
    }
}

impl AppConfig {
    pub fn sanitize(&mut self) {
        self.playback.playback_speed = self.playback.playback_speed.clamp(0.25, 4.0);
        self.playback.hold_space_boost_speed = self.playback.hold_space_boost_speed.clamp(1.25, 4.0);
        if ![5, 10, 30].contains(&self.playback.default_seek_step_sec) {
            self.playback.default_seek_step_sec = 10;
        }
        self.video_gpu.zoom_percent = self.video_gpu.zoom_percent.clamp(50, 300);
        self.video_gpu.brightness = self.video_gpu.brightness.clamp(-100, 100);
        self.video_gpu.contrast = self.video_gpu.contrast.clamp(-100, 100);
        self.video_gpu.saturation = self.video_gpu.saturation.clamp(-100, 100);
        self.video_gpu.gamma = self.video_gpu.gamma.clamp(-100, 100);
        self.video_gpu.hue = self.video_gpu.hue.clamp(-100, 100);
        self.audio_eq.max_volume_boost_pct = self.audio_eq.max_volume_boost_pct.clamp(100, 200);
        self.audio_eq.audio_sync_offset_ms = self.audio_eq.audio_sync_offset_ms.clamp(-5000, 5000);
        for band in &mut self.audio_eq.eq_bands {
            band.gain_db = band.gain_db.clamp(-12.0, 12.0);
            band.q = band.q.clamp(0.2, 8.0);
        }
        self.appearance.osd_timeout_sec = self.appearance.osd_timeout_sec.clamp(1, 5);
        self.network_system.lan_buffer_mb = self.network_system.lan_buffer_mb.clamp(8, 512);
        self.network_system.max_thumb_cache_entries =
            self.network_system.max_thumb_cache_entries.clamp(16, 64);
    }

    pub fn load_or_create(path: &Path) -> Self {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(mut cfg) = serde_json::from_str::<Self>(&raw) {
                cfg.sanitize();
                return cfg;
            }
        }
        let cfg = Self::default();
        let _ = cfg.save_to(path);
        cfg
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create config dir: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| format!("serialize config: {e}"))?;
        fs::write(path, json).map_err(|e| format!("write config: {e}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static CFG_TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_config_path(tag: &str) -> PathBuf {
        let seq = CFG_TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir()
            .join(format!("aetherplay_cfg_test_{tag}_{}_{seq}", std::process::id()))
            .join("config.json")
    }

    #[test]
    fn sanitize_clamps_out_of_range_values() {
        let mut cfg = AppConfig::default();
        cfg.playback.playback_speed = 9.0;
        cfg.playback.hold_space_boost_speed = 0.5;
        cfg.playback.default_seek_step_sec = 7;
        cfg.video_gpu.zoom_percent = 999;
        cfg.video_gpu.brightness = -250;
        cfg.audio_eq.max_volume_boost_pct = 500;
        cfg.audio_eq.audio_sync_offset_ms = 9999;
        cfg.audio_eq.eq_bands[0].gain_db = 42.0;
        cfg.audio_eq.eq_bands[0].q = 0.01;
        cfg.appearance.osd_timeout_sec = 20;
        cfg.network_system.lan_buffer_mb = 1;
        cfg.network_system.max_thumb_cache_entries = 200;

        cfg.sanitize();

        assert_eq!(cfg.playback.playback_speed, 4.0);
        assert_eq!(cfg.playback.hold_space_boost_speed, 1.25);
        assert_eq!(cfg.playback.default_seek_step_sec, 10);
        assert_eq!(cfg.video_gpu.zoom_percent, 300);
        assert_eq!(cfg.video_gpu.brightness, -100);
        assert_eq!(cfg.audio_eq.max_volume_boost_pct, 200);
        assert_eq!(cfg.audio_eq.audio_sync_offset_ms, 5000);
        assert_eq!(cfg.audio_eq.eq_bands[0].gain_db, 12.0);
        assert_eq!(cfg.audio_eq.eq_bands[0].q, 0.2);
        assert_eq!(cfg.appearance.osd_timeout_sec, 5);
        assert_eq!(cfg.network_system.lan_buffer_mb, 8);
        assert_eq!(cfg.network_system.max_thumb_cache_entries, 64);
    }

    #[test]
    fn save_and_load_roundtrip_and_fallback_on_corrupt_json() {
        let path = temp_config_path("roundtrip");
        let mut cfg = AppConfig::default();
        cfg.playback.default_seek_step_sec = 30;
        cfg.appearance.theme = "oled".into();
        cfg.save_to(&path).expect("save config");

        let loaded = AppConfig::load_or_create(&path);
        assert_eq!(loaded.playback.default_seek_step_sec, 30);
        assert_eq!(loaded.appearance.theme, "oled");

        fs::write(&path, "{not-valid-json").expect("write corrupt");
        let recovered = AppConfig::load_or_create(&path);
        assert_eq!(recovered.playback.default_seek_step_sec, 10);

        let _ = fs::remove_dir_all(path.parent().unwrap());
    }
}
