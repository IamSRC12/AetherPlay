use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentMediaItem {
    pub path: String,
    pub title: String,
    pub folder: String,
    pub position_sec: f64,
    pub duration_sec: f64,
    pub last_played_ts: i64,
    pub resolution_label: String,
    pub codec_label: String,
    pub hdr_label: String,
    pub thumbnail_data_url: String,
    pub pinned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PinnedFolder {
    pub path: String,
    pub label: String,
    pub file_count: usize,
    pub files: Vec<LibraryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEntry {
    pub path: String,
    pub title: String,
    pub extension: String,
    pub size_bytes: u64,
    pub next_episode_path: Option<String>,
}

pub struct MediaStore {
    conn: Mutex<Connection>,
}

const VIDEO_EXTENSIONS: &[&str] = &[
    "3g2", "3gp", "3gpp", "amv", "apng", "asf", "avc", "avi", "bik", "dat", "dif", "divx", "drc",
    "dv", "dvr-ms", "f4p", "f4v", "flv", "gifv", "h264", "h265", "hevc", "ifo", "ivf", "m1v",
    "m2p", "m2t", "m2ts", "m2v", "m4p", "m4v", "mj2", "mjpeg", "mjpg", "mk3d", "mkv", "mng", "mod",
    "mov", "mp2", "mp4", "mpe", "mpeg", "mpg", "mpv", "mts", "mxf", "nsv", "ogg", "ogv", "qt",
    "rm", "rmvb", "roq", "svi", "swf", "tod", "tp", "trp", "ts", "vc1", "viv", "vob", "webm",
    "wmv", "wtv", "xvid", "yuv", "yuv10",
];

const AUDIO_EXTENSIONS: &[&str] = &[
    "aac", "ac3", "aif", "aiff", "alac", "amr", "ape", "au", "awb", "caf", "dss", "dts", "flac",
    "gsm", "m4a", "m4b", "m4p", "m4r", "mid", "midi", "mka", "mp2", "mp3", "mpa", "mpc", "oga",
    "ogg", "opus", "ra", "ram", "raw", "rf64", "sln", "tta", "voc", "vox", "wav", "wma", "wv",
    "dsf",
];

const IMAGE_EXTENSIONS: &[&str] = &[
    "ai", "apng", "arw", "avif", "bmp", "cr2", "cr3", "cur", "dds", "dng", "eps", "exr", "gif",
    "hdr", "heic", "heif", "ico", "jfif", "jp2", "jpe", "jpeg", "jpg", "jxl", "nef", "orf", "pbm",
    "pcx", "pgm", "png", "ppm", "psd", "raw", "rw2", "svg", "tga", "tif", "tiff", "webp", "xbm",
    "xcf",
];

pub fn is_audio_path(path_or_url: &str) -> bool {
    let clean = path_or_url.split('?').next().unwrap_or(path_or_url);
    Path::new(clean)
        .extension()
        .and_then(|e| e.to_str())
        .map(|ext| AUDIO_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn is_media_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| {
            let lower = ext.to_ascii_lowercase();
            VIDEO_EXTENSIONS.contains(&lower.as_str())
                || AUDIO_EXTENSIONS.contains(&lower.as_str())
                || IMAGE_EXTENSIONS.contains(&lower.as_str())
        })
        .unwrap_or(false)
}

impl MediaStore {
    pub fn open(db_path: &Path) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("create db dir: {e}"))?;
        }
        let conn = Connection::open(db_path).map_err(|e| format!("open sqlite: {e}"))?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS recents (
                path TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                folder TEXT NOT NULL,
                position_sec REAL NOT NULL DEFAULT 0,
                duration_sec REAL NOT NULL DEFAULT 0,
                last_played_ts INTEGER NOT NULL,
                resolution_label TEXT NOT NULL DEFAULT '',
                codec_label TEXT NOT NULL DEFAULT '',
                hdr_label TEXT NOT NULL DEFAULT '',
                thumbnail_data_url TEXT NOT NULL DEFAULT '',
                pinned INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS pinned_folders (
                path TEXT PRIMARY KEY,
                label TEXT NOT NULL,
                added_ts INTEGER NOT NULL
            );
            ",
        )
        .map_err(|e| format!("init schema: {e}"))?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn upsert_recent(&self, item: &RecentMediaItem) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "
            INSERT INTO recents (
                path, title, folder, position_sec, duration_sec, last_played_ts,
                resolution_label, codec_label, hdr_label, thumbnail_data_url, pinned
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            ON CONFLICT(path) DO UPDATE SET
                title = excluded.title,
                folder = excluded.folder,
                position_sec = excluded.position_sec,
                duration_sec = CASE WHEN excluded.duration_sec > 0 THEN excluded.duration_sec ELSE recents.duration_sec END,
                last_played_ts = excluded.last_played_ts,
                resolution_label = CASE WHEN excluded.resolution_label != '' THEN excluded.resolution_label ELSE recents.resolution_label END,
                codec_label = CASE WHEN excluded.codec_label != '' THEN excluded.codec_label ELSE recents.codec_label END,
                hdr_label = CASE WHEN excluded.hdr_label != '' THEN excluded.hdr_label ELSE recents.hdr_label END,
                thumbnail_data_url = CASE WHEN excluded.thumbnail_data_url != '' THEN excluded.thumbnail_data_url ELSE recents.thumbnail_data_url END
            ",
            params![
                item.path,
                item.title,
                item.folder,
                item.position_sec,
                item.duration_sec,
                item.last_played_ts,
                item.resolution_label,
                item.codec_label,
                item.hdr_label,
                item.thumbnail_data_url,
                if item.pinned { 1 } else { 0 }
            ],
        )
        .map_err(|e| format!("upsert recent: {e}"))?;
        Ok(())
    }

    pub fn update_position(
        &self,
        path: &str,
        position_sec: f64,
        duration_sec: f64,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let now = chrono_unix_ts();
        conn.execute(
            "UPDATE recents SET position_sec = ?1, duration_sec = CASE WHEN ?2 > 0 THEN ?2 ELSE duration_sec END, last_played_ts = ?3 WHERE path = ?4",
            params![position_sec, duration_sec, now, path],
        )
        .map_err(|e| format!("update position: {e}"))?;
        Ok(())
    }

    pub fn get_resume_position(&self, path: &str) -> Option<f64> {
        let conn = self.conn.lock().ok()?;
        let mut stmt = conn
            .prepare("SELECT position_sec, duration_sec FROM recents WHERE path = ?1")
            .ok()?;
        stmt.query_row(params![path], |row| {
            let pos: f64 = row.get(0)?;
            let dur: f64 = row.get(1)?;
            if dur > 10.0 && pos > 3.0 && pos < dur - 5.0 {
                Ok(pos)
            } else {
                Ok(0.0)
            }
        })
        .ok()
        .filter(|&p| p > 0.0)
    }

    pub fn list_recents(&self) -> Result<Vec<RecentMediaItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT path, title, folder, position_sec, duration_sec, last_played_ts,
                        resolution_label, codec_label, hdr_label, thumbnail_data_url, pinned
                 FROM recents
                 ORDER BY pinned DESC, last_played_ts DESC
                 LIMIT 64",
            )
            .map_err(|e| format!("prepare recents: {e}"))?;
        let rows = stmt
            .query_map([], |row| {
                Ok(RecentMediaItem {
                    path: row.get(0)?,
                    title: row.get(1)?,
                    folder: row.get(2)?,
                    position_sec: row.get(3)?,
                    duration_sec: row.get(4)?,
                    last_played_ts: row.get(5)?,
                    resolution_label: row.get(6)?,
                    codec_label: row.get(7)?,
                    hdr_label: row.get(8)?,
                    thumbnail_data_url: row.get(9)?,
                    pinned: row.get::<_, i64>(10)? != 0,
                })
            })
            .map_err(|e| format!("query recents: {e}"))?;
        let mut items = Vec::new();
        for item in rows.flatten() {
            items.push(item);
        }
        Ok(items)
    }

    pub fn toggle_pin_recent(&self, path: &str) -> Result<bool, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let current: i64 = conn
            .query_row(
                "SELECT pinned FROM recents WHERE path = ?1",
                params![path],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let next = if current == 0 { 1 } else { 0 };
        conn.execute(
            "UPDATE recents SET pinned = ?1 WHERE path = ?2",
            params![next, path],
        )
        .map_err(|e| format!("toggle pin: {e}"))?;
        Ok(next != 0)
    }

    pub fn remove_recent(&self, path: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM recents WHERE path = ?1", params![path])
            .map_err(|e| format!("remove recent: {e}"))?;
        Ok(())
    }

    pub fn clear_recents(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM recents", [])
            .map_err(|e| format!("clear recents: {e}"))?;
        Ok(())
    }

    pub fn pin_folder(&self, path: &str, label: Option<String>) -> Result<(), String> {
        let folder_path = PathBuf::from(path);
        let resolved_label = label.unwrap_or_else(|| {
            folder_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string())
        });
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR REPLACE INTO pinned_folders (path, label, added_ts) VALUES (?1, ?2, ?3)",
            params![path, resolved_label, chrono_unix_ts()],
        )
        .map_err(|e| format!("pin folder: {e}"))?;
        Ok(())
    }

    pub fn unpin_folder(&self, path: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM pinned_folders WHERE path = ?1", params![path])
            .map_err(|e| format!("unpin folder: {e}"))?;
        Ok(())
    }

    pub fn list_pinned_folders(&self) -> Result<Vec<PinnedFolder>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT path, label FROM pinned_folders ORDER BY added_ts DESC")
            .map_err(|e| format!("prepare folders: {e}"))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(|e| format!("query folders: {e}"))?;

        let mut folders = Vec::new();
        for r in rows.flatten() {
            let files = scan_folder_media(&r.0);
            folders.push(PinnedFolder {
                path: r.0,
                label: r.1,
                file_count: files.len(),
                files,
            });
        }
        Ok(folders)
    }
}

pub fn scan_folder_media(folder: &str) -> Vec<LibraryEntry> {
    let dir = Path::new(folder);
    if !dir.is_dir() {
        return Vec::new();
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    if let Ok(read_dir) = std::fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let p = entry.path();
            if p.is_file() && is_media_file(&p) {
                paths.push(p);
            }
        }
    }
    paths.sort_by(|a, b| natural_cmp(&a.to_string_lossy(), &b.to_string_lossy()));

    let mut result = Vec::with_capacity(paths.len());
    for i in 0..paths.len() {
        let p = &paths[i];
        let title = p
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().to_uppercase())
            .unwrap_or_default();
        let size_bytes = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        let next_episode_path = paths.get(i + 1).map(|n| n.to_string_lossy().to_string());
        result.push(LibraryEntry {
            path: p.to_string_lossy().to_string(),
            title,
            extension: ext,
            size_bytes,
            next_episode_path,
        });
    }
    result
}

/// Detects the next sequential media file in the same folder using natural filename ordering.
pub fn detect_next_episode(current_path: &str) -> Option<String> {
    let p = Path::new(current_path);
    let parent = p.parent()?;
    let entries = scan_folder_media(&parent.to_string_lossy());
    for entry in entries {
        if entry.path.eq_ignore_ascii_case(current_path) {
            return entry.next_episode_path;
        }
    }
    None
}

/// Detects the previous sequential media file in the same folder using natural filename ordering.
pub fn detect_prev_episode(current_path: &str) -> Option<String> {
    let p = Path::new(current_path);
    let parent = p.parent()?;
    let entries = scan_folder_media(&parent.to_string_lossy());
    for i in 0..entries.len() {
        if entries[i].path.eq_ignore_ascii_case(current_path) && i > 0 {
            return Some(entries[i - 1].path.clone());
        }
    }
    None
}

/// Natural alphanumeric comparator so `Ep 2` sorts before `Ep 10`.
fn natural_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let mut ia = a.chars().peekable();
    let mut ib = b.chars().peekable();
    while let (Some(&ca), Some(&cb)) = (ia.peek(), ib.peek()) {
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let mut na = String::new();
            while let Some(&d) = ia.peek() {
                if d.is_ascii_digit() {
                    na.push(d);
                    ia.next();
                } else {
                    break;
                }
            }
            let mut nb = String::new();
            while let Some(&d) = ib.peek() {
                if d.is_ascii_digit() {
                    nb.push(d);
                    ib.next();
                } else {
                    break;
                }
            }
            let va: u64 = na.parse().unwrap_or(0);
            let vb: u64 = nb.parse().unwrap_or(0);
            match va.cmp(&vb) {
                std::cmp::Ordering::Equal => continue,
                ord => return ord,
            }
        } else {
            let la = ca.to_ascii_lowercase();
            let lb = cb.to_ascii_lowercase();
            ia.next();
            ib.next();
            match la.cmp(&lb) {
                std::cmp::Ordering::Equal => continue,
                ord => return ord,
            }
        }
    }
    a.len().cmp(&b.len())
}

pub fn chrono_unix_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static STORE_TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(tag: &str) -> PathBuf {
        let seq = STORE_TEST_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "aetherplay_store_test_{tag}_{}_{seq}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn recent(path: &str, pos: f64, dur: f64, ts: i64) -> RecentMediaItem {
        RecentMediaItem {
            path: path.into(),
            title: "Sample".into(),
            folder: "Videos".into(),
            position_sec: pos,
            duration_sec: dur,
            last_played_ts: ts,
            resolution_label: "1080p".into(),
            codec_label: "H264".into(),
            hdr_label: "".into(),
            thumbnail_data_url: "".into(),
            pinned: false,
        }
    }

    #[test]
    fn media_and_audio_path_detection() {
        assert!(is_audio_path(r"C:\Music\track.FLAC"));
        assert!(is_audio_path("https://example.com/song.mp3?token=123"));
        assert!(!is_audio_path(r"C:\Videos\movie.mkv"));

        assert!(is_media_file(Path::new("clip.mkv")));
        assert!(is_media_file(Path::new("photo.webp")));
        assert!(!is_media_file(Path::new("notes.txt")));
        assert!(!is_media_file(Path::new("noext")));
    }

    #[test]
    fn resume_position_persists_and_ignores_start_and_end_margins() {
        let dir = temp_dir("resume");
        let db = dir.join("media.db");
        let store = MediaStore::open(&db).expect("open store");

        store
            .upsert_recent(&recent("a.mkv", 120.0, 600.0, 10))
            .unwrap();
        assert_eq!(store.get_resume_position("a.mkv"), Some(120.0));

        // Near start (<= 3s) or near end (>= dur - 5s) resets resume.
        store.update_position("a.mkv", 2.0, 600.0).unwrap();
        assert_eq!(store.get_resume_position("a.mkv"), None);

        store.update_position("a.mkv", 596.0, 600.0).unwrap();
        assert_eq!(store.get_resume_position("a.mkv"), None);

        // Short clips (<= 10s) never resume.
        store
            .upsert_recent(&recent("short.mp4", 4.0, 8.0, 20))
            .unwrap();
        assert_eq!(store.get_resume_position("short.mp4"), None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn recents_pin_ordering_and_remove_persist_across_reopen() {
        let dir = temp_dir("recents");
        let db = dir.join("media.db");
        {
            let store = MediaStore::open(&db).expect("open");
            store
                .upsert_recent(&recent("old.mkv", 10.0, 100.0, 1))
                .unwrap();
            store
                .upsert_recent(&recent("new.mkv", 10.0, 100.0, 50))
                .unwrap();
            assert!(store.toggle_pin_recent("old.mkv").unwrap());
        }

        let reopened = MediaStore::open(&db).expect("reopen");
        let list = reopened.list_recents().unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].path, "old.mkv");
        assert!(list[0].pinned);

        reopened.remove_recent("new.mkv").unwrap();
        assert_eq!(reopened.list_recents().unwrap().len(), 1);
        reopened.clear_recents().unwrap();
        assert!(reopened.list_recents().unwrap().is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn natural_episode_detection_orders_ep2_before_ep10() {
        let dir = temp_dir("episodes");
        for name in ["Ep 1.mkv", "Ep 2.mkv", "Ep 10.mkv", "notes.txt"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let entries = scan_folder_media(&dir.to_string_lossy());
        let titles: Vec<&str> = entries.iter().map(|e| e.title.as_str()).collect();
        assert_eq!(titles, vec!["Ep 1", "Ep 2", "Ep 10"]);

        let ep2 = dir.join("Ep 2.mkv").to_string_lossy().to_string();
        assert_eq!(
            detect_next_episode(&ep2).as_deref(),
            Some(dir.join("Ep 10.mkv").to_string_lossy().as_ref())
        );
        assert_eq!(
            detect_prev_episode(&ep2).as_deref(),
            Some(dir.join("Ep 1.mkv").to_string_lossy().as_ref())
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
