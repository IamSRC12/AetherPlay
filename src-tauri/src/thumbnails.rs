use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex};
use tauri::{AppHandle, Emitter};

pub const THUMB_WIDTH: u32 = 280;
pub const THUMB_HEIGHT: u32 = 158;
pub const THUMB_BYTES: usize = (THUMB_WIDTH * THUMB_HEIGHT * 4) as usize; // 176,960 bytes (~11.3 MB for 64 entries)

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThumbnailResult {
    pub path: String,
    pub bucket_sec: i64,
    pub data_url: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AmbientCornerColors {
    pub top_left: String,
    pub top_right: String,
    pub bottom_left: String,
    pub bottom_right: String,
}

#[derive(Debug, Clone)]
struct ThumbRequest {
    path: String,
    bucket_sec: i64,
}

struct LruThumbCache {
    capacity: usize,
    order: VecDeque<String>,
    map: HashMap<String, Vec<u8>>, // Stores 280x158 BGRA/RGBA BMP bytes (177 KB each)
}

impl LruThumbCache {
    fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.clamp(16, 64),
            order: VecDeque::with_capacity(64),
            map: HashMap::with_capacity(64),
        }
    }

    fn key(path: &str, bucket_sec: i64) -> String {
        format!("{path}::{bucket_sec}")
    }

    fn get(&mut self, key: &str) -> Option<Vec<u8>> {
        if let Some(val) = self.map.get(key).cloned() {
            self.order.retain(|k| k != key);
            self.order.push_back(key.to_string());
            return Some(val);
        }
        None
    }

    fn insert(&mut self, key: String, bytes: Vec<u8>) {
        if self.map.contains_key(&key) {
            self.order.retain(|k| k != &key);
        } else if self.order.len() >= self.capacity {
            if let Some(evicted) = self.order.pop_front() {
                self.map.remove(&evicted);
            }
        }
        self.order.push_back(key.clone());
        self.map.insert(key, bytes);
    }

    fn clear(&mut self) {
        self.order.clear();
        self.map.clear();
    }

    fn memory_bytes(&self) -> usize {
        self.map.values().map(|v| v.len()).sum()
    }
}

pub struct ThumbnailWorker {
    cache: Arc<Mutex<LruThumbCache>>,
    pending: Arc<(Mutex<Option<ThumbRequest>>, Condvar)>,
}

impl ThumbnailWorker {
    pub fn start(max_entries: usize, app: AppHandle) -> Self {
        let cache = Arc::new(Mutex::new(LruThumbCache::new(max_entries)));
        let pending = Arc::new((Mutex::new(None::<ThumbRequest>), Condvar::new()));

        let worker_cache = Arc::clone(&cache);
        let worker_pending = Arc::clone(&pending);

        std::thread::Builder::new()
            .name("aether-thumb-keyframe".into())
            .spawn(move || loop {
                let req = {
                    let (lock, cvar) = &*worker_pending;
                    let mut guard = match lock.lock() {
                        Ok(g) => g,
                        Err(_) => break,
                    };
                    while guard.is_none() {
                        guard = match cvar.wait(guard) {
                            Ok(g) => g,
                            Err(_) => return,
                        };
                    }
                    guard.take()
                };

                let Some(req) = req else { continue };
                let cache_key = LruThumbCache::key(&req.path, req.bucket_sec);

                if let Ok(mut c) = worker_cache.lock() {
                    if let Some(existing) = c.get(&cache_key) {
                        let _ = app.emit(
                            "thumbnail:ready",
                            ThumbnailResult {
                                path: req.path.clone(),
                                bucket_sec: req.bucket_sec,
                                data_url: format!(
                                    "data:image/bmp;base64,{}",
                                    B64.encode(&existing)
                                ),
                                width: THUMB_WIDTH,
                                height: THUMB_HEIGHT,
                            },
                        );
                        continue;
                    }
                }

                if let Some(bmp_bytes) = decode_keyframe_bmp(&req.path, req.bucket_sec as f64) {
                    let data_url = format!("data:image/bmp;base64,{}", B64.encode(&bmp_bytes));
                    if let Ok(mut c) = worker_cache.lock() {
                        c.insert(cache_key, bmp_bytes);
                    }
                    let _ = app.emit(
                        "thumbnail:ready",
                        ThumbnailResult {
                            path: req.path,
                            bucket_sec: req.bucket_sec,
                            data_url,
                            width: THUMB_WIDTH,
                            height: THUMB_HEIGHT,
                        },
                    );
                }
            })
            .ok();

        Self { cache, pending }
    }

    /// Coalescing non-blocking request: returns immediately if cached, otherwise overwrites the
    /// single pending slot (dropping stale hover requests) and wakes the worker.
    pub fn request(
        &self,
        path: &str,
        timestamp_sec: f64,
        duration_sec: f64,
    ) -> Option<ThumbnailResult> {
        if !is_safe_local_media_path(path) {
            return None;
        }
        let step = if duration_sec > 3600.0 {
            5
        } else if duration_sec > 900.0 {
            2
        } else {
            1
        };
        let bucket_sec = ((timestamp_sec.max(0.0) as i64) / step) * step;
        let cache_key = LruThumbCache::key(path, bucket_sec);

        if let Ok(mut c) = self.cache.lock() {
            if let Some(bmp) = c.get(&cache_key) {
                return Some(ThumbnailResult {
                    path: path.to_string(),
                    bucket_sec,
                    data_url: format!("data:image/bmp;base64,{}", B64.encode(&bmp)),
                    width: THUMB_WIDTH,
                    height: THUMB_HEIGHT,
                });
            }
        }

        // Single-slot overwrite so rapid cursor scrubbing never builds a queue
        let (lock, cvar) = &*self.pending;
        if let Ok(mut guard) = lock.lock() {
            *guard = Some(ThumbRequest {
                path: path.to_string(),
                bucket_sec,
            });
            cvar.notify_one();
        }
        None
    }

    /// Synchronous bounded lookup/decode used for hero frame capture on Homescreen recents.
    pub fn capture_sync(&self, path: &str, timestamp_sec: f64) -> Option<String> {
        if !is_safe_local_media_path(path) {
            return None;
        }
        let bucket_sec = timestamp_sec.max(0.0) as i64;
        let cache_key = LruThumbCache::key(path, bucket_sec);
        if let Ok(mut c) = self.cache.lock() {
            if let Some(bmp) = c.get(&cache_key) {
                return Some(format!("data:image/bmp;base64,{}", B64.encode(&bmp)));
            }
        }
        let bmp = decode_keyframe_bmp(path, timestamp_sec)?;
        let url = format!("data:image/bmp;base64,{}", B64.encode(&bmp));
        if let Ok(mut c) = self.cache.lock() {
            c.insert(cache_key, bmp);
        }
        Some(url)
    }

    /// Extracts embedded album cover art (if present in MP3/FLAC/M4A/OGG) as a square 480x480 JPEG data URL.
    pub fn extract_album_art(&self, path: &str) -> Option<String> {
        if !is_safe_local_media_path(path) {
            return None;
        }
        let output = ffmpeg_cmd()
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-i",
                path,
                "-an",
                "-map",
                "0:v:0",
                "-frames:v",
                "1",
                "-vf",
                "scale=480:480:force_original_aspect_ratio=increase,crop=480:480",
                "-c:v",
                "mjpeg",
                "-q:v",
                "3",
                "-f",
                "image2pipe",
                "pipe:1",
            ])
            .output()
            .ok()?;
        if !output.status.success() || output.stdout.is_empty() {
            return None;
        }
        Some(format!(
            "data:image/jpeg;base64,{}",
            B64.encode(&output.stdout)
        ))
    }

    pub fn clear(&self) {
        if let Ok(mut c) = self.cache.lock() {
            c.clear();
        }
    }

    pub fn stats(&self) -> (usize, usize) {
        if let Ok(c) = self.cache.lock() {
            (c.order.len(), c.memory_bytes())
        } else {
            (0, 0)
        }
    }

    /// Samples coarse 2x2 corner colors at the requested timestamp for adaptive cinema edge glow.
    pub fn sample_ambient_corners(
        &self,
        path: &str,
        timestamp_sec: f64,
    ) -> Option<AmbientCornerColors> {
        if !is_safe_local_media_path(path) {
            return None;
        }
        let output = ffmpeg_cmd()
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-skip_frame",
                "nokey",
                "-ss",
                &format!("{:.2}", timestamp_sec.max(0.0)),
                "-i",
                path,
                "-frames:v",
                "1",
                "-vf",
                "scale=2:2:flags=area",
                "-pix_fmt",
                "rgb24",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .output()
            .ok()?;

        if !output.status.success() || output.stdout.len() < 12 {
            return None;
        }
        let b = &output.stdout;
        Some(AmbientCornerColors {
            top_left: format!("rgba({}, {}, {}, 0.24)", b[0], b[1], b[2]),
            top_right: format!("rgba({}, {}, {}, 0.24)", b[3], b[4], b[5]),
            bottom_left: format!("rgba({}, {}, {}, 0.20)", b[6], b[7], b[8]),
            bottom_right: format!("rgba({}, {}, {}, 0.20)", b[9], b[10], b[11]),
        })
    }
}

/// Only allows existing local regular files and blocks CLI flag injection (`-...`)
/// plus network/ffmpeg pseudo-protocol schemes (`http:`, `smb:`, `rtp:`, `udp:`, `concat:`, etc.).
fn is_safe_local_media_path(path: &str) -> bool {
    let trimmed = path.trim();
    if trimmed.is_empty() || trimmed.starts_with('-') {
        return false;
    }
    let lower = trimmed.to_ascii_lowercase();
    const BLOCKED_PREFIXES: &[&str] = &[
        "http:", "https:", "rtsp:", "rtp:", "udp:", "tcp:", "smb:", "ftp:", "ftps:", "sftp:",
        "file:", "concat:", "subfile:", "pipe:", "data:", "lavfi:", "fd:", "mmsh:", "mmst:",
        "rtmp:", "rtmps:", "tls:", "crypto:", "gopher:", "hls:", "icecast:",
    ];
    if BLOCKED_PREFIXES.iter().any(|p| lower.starts_with(p)) || lower.contains("://") {
        return false;
    }
    std::path::Path::new(trimmed).is_file()
}

fn ffmpeg_cmd() -> Command {
    let mut cmd = Command::new("ffmpeg");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Decodes a single keyframe (`AVDISCARD_NONKEY` via `-skip_frame nokey`) scaled to 280x158 BGRA
/// and wraps it in an uncompressed 32-bit top-down BMP header for zero-overhead WebView2 rendering.
fn decode_keyframe_bmp(path: &str, timestamp_sec: f64) -> Option<Vec<u8>> {
    let output = ffmpeg_cmd()
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-skip_frame",
            "nokey",
            "-ss",
            &format!("{:.2}", timestamp_sec.max(0.0)),
            "-i",
            path,
            "-frames:v",
            "1",
            "-vf",
            "scale=280:158:force_original_aspect_ratio=decrease,pad=280:158:(ow-iw)/2:(oh-ih)/2:color=#09090B",
            "-pix_fmt",
            "bgra",
            "-f",
            "rawvideo",
            "pipe:1",
        ])
        .output()
        .ok()?;

    if !output.status.success() || output.stdout.len() < THUMB_BYTES {
        return None;
    }

    let pixel_bytes = &output.stdout[..THUMB_BYTES];
    let file_size = 54 + THUMB_BYTES;
    let mut bmp = Vec::with_capacity(file_size);
    // BITMAPFILEHEADER (14 bytes)
    bmp.extend_from_slice(b"BM");
    bmp.extend_from_slice(&(file_size as u32).to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&54u32.to_le_bytes());
    // BITMAPINFOHEADER (40 bytes, negative height = top-down scanlines)
    bmp.extend_from_slice(&40u32.to_le_bytes());
    bmp.extend_from_slice(&(THUMB_WIDTH as i32).to_le_bytes());
    bmp.extend_from_slice(&(-(THUMB_HEIGHT as i32)).to_le_bytes());
    bmp.extend_from_slice(&1u16.to_le_bytes());
    bmp.extend_from_slice(&32u16.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&(THUMB_BYTES as u32).to_le_bytes());
    bmp.extend_from_slice(&2835i32.to_le_bytes());
    bmp.extend_from_slice(&2835i32.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(&0u32.to_le_bytes());
    bmp.extend_from_slice(pixel_bytes);
    Some(bmp)
}
