use serde::{Deserialize, Serialize};
use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DlnaDevice {
    pub id: String,
    pub friendly_name: String,
    pub location: String,
    pub server: String,
}

pub fn validate_stream_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("URL or file path cannot be empty".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    let allowed_scheme = lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("smb://")
        || lower.starts_with("rtsp://")
        || lower.starts_with("rtp://")
        || lower.starts_with("udp://")
        || trimmed.starts_with(r"\\")
        || std::path::Path::new(trimmed).exists();

    if !allowed_scheme {
        return Err("Unsupported URL scheme or non-existent local/SMB path".into());
    }
    Ok(trimmed.to_string())
}

/// Sends an SSDP M-SEARCH UDP multicast probe (`239.255.255.250:1900`) to discover
/// local DLNA/UPnP MediaRenderer devices without blocking the UI thread.
pub fn discover_dlna_renderers(timeout_ms: u64) -> Vec<DlnaDevice> {
    let mut devices = Vec::new();
    let Ok(socket) = UdpSocket::bind("0.0.0.0:0") else {
        return devices;
    };
    let _ = socket.set_read_timeout(Some(Duration::from_millis(timeout_ms.clamp(250, 2500))));

    let probe = concat!(
        "M-SEARCH * HTTP/1.1\r\n",
        "HOST: 239.255.255.250:1900\r\n",
        "MAN: \"ssdp:discover\"\r\n",
        "MX: 1\r\n",
        "ST: urn:schemas-upnp-org:device:MediaRenderer:1\r\n\r\n"
    );
    let target: SocketAddr = match "239.255.255.250:1900".parse() {
        Ok(addr) => addr,
        Err(_) => return devices,
    };
    if socket.send_to(probe.as_bytes(), target).is_err() {
        return devices;
    }

    let mut buf = [0u8; 2048];
    let mut seen = std::collections::HashSet::new();
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_millis(timeout_ms.clamp(250, 2500)) {
        match socket.recv_from(&mut buf) {
            Ok((len, addr)) => {
                let text = String::from_utf8_lossy(&buf[..len]);
                let mut location = String::new();
                let mut server = String::new();
                let mut usn = String::new();
                for line in text.lines() {
                    let lower = line.to_ascii_lowercase();
                    if let Some(val) = lower.strip_prefix("location:").map(|_| &line[9..]) {
                        location = val.trim().to_string();
                    } else if let Some(val) = lower.strip_prefix("server:").map(|_| &line[7..]) {
                        server = val.trim().to_string();
                    } else if let Some(val) = lower.strip_prefix("usn:").map(|_| &line[4..]) {
                        usn = val.trim().to_string();
                    }
                }
                if !location.is_empty() && seen.insert(location.clone()) {
                    let host_label = addr.ip().to_string();
                    devices.push(DlnaDevice {
                        id: if usn.is_empty() {
                            location.clone()
                        } else {
                            usn
                        },
                        friendly_name: if server.is_empty() {
                            format!("DLNA Renderer ({host_label})")
                        } else {
                            format!(
                                "{} ({host_label})",
                                server.split('/').next().unwrap_or("Renderer")
                            )
                        },
                        location,
                        server,
                    });
                }
            }
            Err(_) => break,
        }
    }
    devices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_stream_url_accepts_supported_schemes_and_rejects_invalid() {
        assert_eq!(
            validate_stream_url("  https://example.com/live.m3u8  ").unwrap(),
            "https://example.com/live.m3u8"
        );
        assert!(validate_stream_url("http://192.168.1.5:8096/stream").is_ok());
        assert!(validate_stream_url("smb://nas/videos/demo.mkv").is_ok());
        assert!(validate_stream_url("rtsp://cam.local/live").is_ok());
        assert!(validate_stream_url("rtp://239.0.0.1:5004").is_ok());
        assert!(validate_stream_url("udp://@:1234").is_ok());
        assert!(validate_stream_url(r"\\server\share\movie.mp4").is_ok());

        assert!(validate_stream_url("   ").is_err());
        assert!(validate_stream_url("javascript:alert(1)").is_err());
        assert!(validate_stream_url("ftp://example.com/file.mp4").is_err());
    }
}
