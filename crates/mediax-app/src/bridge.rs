//! Local loopback HTTP bridge for the MediaX MV3 browser extension.
//!
//! Security model:
//! - Binds strictly to `127.0.0.1:41923` (never `0.0.0.0`).
//! - Persists a random 32-hex-char token in `<data_dir>/bridge_token.txt`.
//! - Every `POST /api/download` requires `X-MediaX-Token` (constant-time check)
//!   and a validated `http://` or `https://` URL.
//! - Uses pure `std::net::TcpListener` on a background thread (zero new crates).

use mediax_core::core::metadata::{unsupported_url_hint, validate_url};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const DEFAULT_BRIDGE_PORT: u16 = 41923;
const MAX_REQUEST_BYTES: usize = 16 * 1024;
const TOKEN_FILE_NAME: &str = "bridge_token.txt";

/// Load an existing bridge token from `<data_dir>/bridge_token.txt`, or create
/// and persist a new 32-hex-char random token.
pub fn load_or_create_token(data_dir: &Path) -> String {
    let path = data_dir.join(TOKEN_FILE_NAME);
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let trimmed = existing.trim();
        if trimmed.len() >= 32 && trimmed.chars().all(|c| c.is_ascii_hexdigit()) {
            return trimmed.to_string();
        }
    }
    let token = generate_token();
    let _ = std::fs::create_dir_all(data_dir);
    let _ = std::fs::write(&path, &token);
    token
}

fn generate_token() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};

    let mut hasher = Sha256::new();
    for i in 0..8u64 {
        let rs = RandomState::new();
        let mut h = rs.build_hasher();
        h.write_u64(i);
        hasher.update(h.finish().to_le_bytes());
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    hasher.update(now.to_le_bytes());
    hasher.update(std::process::id().to_le_bytes());
    let digest = hasher.finalize();
    digest.iter().take(16).map(|b| format!("{b:02x}")).collect()
}

/// Constant-time string comparison to avoid token timing leaks.
pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Debug, PartialEq, Eq)]
struct ParsedRequest {
    method: String,
    path: String,
    headers: HashMap<String, String>,
    body: String,
}

fn parse_http_request(raw: &str) -> Option<ParsedRequest> {
    let (head, body) = match raw.find("\r\n\r\n") {
        Some(idx) => (&raw[..idx], &raw[idx + 4..]),
        None => {
            let idx = raw.find("\n\n")?;
            (&raw[..idx], &raw[idx + 2..])
        }
    };
    let mut lines = head.lines();
    let first = lines.next()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.to_uppercase();
    let path = parts.next()?.to_string();
    let mut headers = HashMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    Some(ParsedRequest {
        method,
        path,
        headers,
        body: body.to_string(),
    })
}

fn cors_origin_header(req: &ParsedRequest) -> Option<String> {
    let origin = req.headers.get("origin")?;
    if origin.starts_with("chrome-extension://") || origin.starts_with("moz-extension://") {
        Some(origin.clone())
    } else {
        None
    }
}

fn write_response(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &str,
    allow_origin: Option<&str>,
) {
    let cors = match allow_origin {
        Some(origin) => format!(
            "Access-Control-Allow-Origin: {origin}\r\nAccess-Control-Allow-Headers: Content-Type, X-MediaX-Token\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\n"
        ),
        None => String::new(),
    };
    let resp = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n{cors}\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BridgeDownloadRequest {
    pub url: String,
    pub mode: String,
    pub quality: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BridgeDecision {
    Options,
    Health,
    Show,
    Queue,
    Enqueue(BridgeDownloadRequest),
    Unauthorized,
    BadRequest(&'static str),
    NotFound,
}

fn evaluate_request(req: &ParsedRequest, expected_token: &str) -> BridgeDecision {
    let raw_path = req.path.split('?').next().unwrap_or(&req.path);
    let path = if raw_path.len() > 1 {
        raw_path.trim_end_matches('/')
    } else {
        raw_path
    };
    match (req.method.as_str(), path) {
        ("OPTIONS", _) => BridgeDecision::Options,
        ("GET", "/api/health") => BridgeDecision::Health,
        ("GET", "/api/queue") => {
            let provided = req
                .headers
                .get("x-mediax-token")
                .map(String::as_str)
                .unwrap_or("");
            if !constant_time_eq(provided, expected_token) {
                return BridgeDecision::Unauthorized;
            }
            BridgeDecision::Queue
        }
        ("POST", "/api/show") => {
            let provided = req
                .headers
                .get("x-mediax-token")
                .map(String::as_str)
                .unwrap_or("");
            if !constant_time_eq(provided, expected_token) {
                return BridgeDecision::Unauthorized;
            }
            BridgeDecision::Show
        }
        ("POST", "/api/download") => {
            let provided = req
                .headers
                .get("x-mediax-token")
                .map(String::as_str)
                .unwrap_or("");
            if !constant_time_eq(provided, expected_token) {
                return BridgeDecision::Unauthorized;
            }
            let Ok(value) = serde_json::from_str::<serde_json::Value>(&req.body) else {
                return BridgeDecision::BadRequest("Invalid JSON payload");
            };
            let Some(url) = value.get("url").and_then(|v| v.as_str()) else {
                return BridgeDecision::BadRequest("Missing url field");
            };
            let trimmed = url.trim();
            if validate_url(trimmed).is_err() {
                return BridgeDecision::BadRequest("Invalid or unsupported URL");
            }
            if let Some(hint) = unsupported_url_hint(trimmed) {
                return BridgeDecision::BadRequest(hint);
            }
            let mode = match value
                .get("mode")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .as_deref()
            {
                Some("audio") | Some("music") => "audio".to_string(),
                Some("image") => "image".to_string(),
                _ => "video".to_string(),
            };
            let quality = value
                .get("quality")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| {
                    if mode == "audio" {
                        "mp3".to_string()
                    } else {
                        "best".to_string()
                    }
                });
            BridgeDecision::Enqueue(BridgeDownloadRequest {
                url: trimmed.to_string(),
                mode,
                quality,
            })
        }
        _ => BridgeDecision::NotFound,
    }
}

fn read_request(stream: &mut TcpStream) -> Option<ParsedRequest> {
    let mut buf = vec![0u8; MAX_REQUEST_BYTES];
    let mut total = 0usize;
    loop {
        match stream.read(&mut buf[total..]) {
            Ok(0) => break,
            Ok(n) => {
                total += n;
                let so_far = String::from_utf8_lossy(&buf[..total]);
                if let Some(hdr_end) = so_far.find("\r\n\r\n").or_else(|| so_far.find("\n\n")) {
                    let sep = if so_far[hdr_end..].starts_with("\r\n\r\n") {
                        4
                    } else {
                        2
                    };
                    let head = &so_far[..hdr_end];
                    let content_len = head
                        .lines()
                        .find_map(|l| {
                            let (k, v) = l.split_once(':')?;
                            if k.trim().eq_ignore_ascii_case("content-length") {
                                v.trim().parse::<usize>().ok()
                            } else {
                                None
                            }
                        })
                        .unwrap_or(0);
                    let body_len = total.saturating_sub(hdr_end + sep);
                    if body_len >= content_len {
                        break;
                    }
                }
                if total >= MAX_REQUEST_BYTES {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    if total == 0 {
        return None;
    }
    let raw = String::from_utf8_lossy(&buf[..total]);
    parse_http_request(&raw)
}

/// Ask an already-running local MediaX instance to show/focus its window.
/// Returns `true` when an existing instance acknowledged with `200 OK`.
pub fn try_focus_existing_instance(port: u16, token: &str) -> bool {
    let addr: std::net::SocketAddr = match format!("127.0.0.1:{port}").parse() {
        Ok(a) => a,
        Err(_) => return false,
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(300)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
    let req = format!(
        "POST /api/show HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-MediaX-Token: {token}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut resp = [0u8; 64];
    let n = stream.read(&mut resp).unwrap_or(0);
    String::from_utf8_lossy(&resp[..n]).starts_with("HTTP/1.1 200")
}

/// Start the loopback bridge on `127.0.0.1:<port>`. Returns `true` if bound.
pub fn spawn_bridge<F, S, Q>(
    port: u16,
    token: String,
    on_download: F,
    on_show: S,
    on_queue: Q,
) -> bool
where
    F: Fn(BridgeDownloadRequest) + Send + Sync + 'static,
    S: Fn() + Send + Sync + 'static,
    Q: Fn() -> String + Send + Sync + 'static,
{
    let addr = format!("127.0.0.1:{port}");
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(e) => {
            tracing::warn!("Browser extension bridge failed to bind {addr}: {e}");
            return false;
        }
    };
    let on_download = Arc::new(on_download);
    let on_show = Arc::new(on_show);
    let on_queue = Arc::new(on_queue);
    std::thread::Builder::new()
        .name("mediax-bridge".into())
        .spawn(move || {
            tracing::info!("Browser extension bridge listening on http://{addr}");
            for stream in listener.incoming().flatten() {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
                let mut stream = stream;
                let Some(req) = read_request(&mut stream) else {
                    continue;
                };
                let origin = cors_origin_header(&req);
                match evaluate_request(&req, &token) {
                    BridgeDecision::Options => {
                        write_response(
                            &mut stream,
                            "204 No Content",
                            "text/plain",
                            "",
                            origin.as_deref(),
                        );
                    }
                    BridgeDecision::Health => {
                        write_response(
                            &mut stream,
                            "200 OK",
                            "application/json",
                            r#"{"status":"ok","app":"MediaX"}"#,
                            origin.as_deref(),
                        );
                    }
                    BridgeDecision::Show => {
                        on_show();
                        write_response(
                            &mut stream,
                            "200 OK",
                            "application/json",
                            r#"{"ok":true}"#,
                            origin.as_deref(),
                        );
                    }
                    BridgeDecision::Queue => {
                        let body = on_queue();
                        write_response(
                            &mut stream,
                            "200 OK",
                            "application/json",
                            &body,
                            origin.as_deref(),
                        );
                    }
                    BridgeDecision::Enqueue(dl) => {
                        on_download(dl);
                        write_response(
                            &mut stream,
                            "200 OK",
                            "application/json",
                            r#"{"ok":true}"#,
                            origin.as_deref(),
                        );
                    }
                    BridgeDecision::Unauthorized => {
                        write_response(
                            &mut stream,
                            "401 Unauthorized",
                            "application/json",
                            r#"{"error":"Invalid or missing X-MediaX-Token"}"#,
                            origin.as_deref(),
                        );
                    }
                    BridgeDecision::BadRequest(msg) => {
                        let body = format!(r#"{{"error":"{msg}"}}"#);
                        write_response(
                            &mut stream,
                            "400 Bad Request",
                            "application/json",
                            &body,
                            origin.as_deref(),
                        );
                    }
                    BridgeDecision::NotFound => {
                        write_response(
                            &mut stream,
                            "404 Not Found",
                            "application/json",
                            r#"{"error":"Not found"}"#,
                            origin.as_deref(),
                        );
                    }
                }
            }
        })
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constant_time_eq_works() {
        assert!(constant_time_eq("abc123", "abc123"));
        assert!(!constant_time_eq("abc123", "abc124"));
        assert!(!constant_time_eq("abc123", "abc12"));
    }

    #[test]
    fn token_generation_and_persistence() {
        let dir = std::env::temp_dir().join(format!("mediax-bridge-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let t1 = load_or_create_token(&dir);
        assert_eq!(t1.len(), 32);
        assert!(t1.chars().all(|c| c.is_ascii_hexdigit()));
        let t2 = load_or_create_token(&dir);
        assert_eq!(t1, t2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_bad_token_and_non_http_url() {
        let token = "a".repeat(32);
        let raw_bad_tok = "POST /api/download HTTP/1.1\r\nHost: 127.0.0.1:41923\r\nX-MediaX-Token: wrong\r\n\r\n{\"url\":\"https://example.com/a.mp4\"}";
        let req = parse_http_request(raw_bad_tok).unwrap();
        assert_eq!(evaluate_request(&req, &token), BridgeDecision::Unauthorized);

        let raw_bad_url = format!(
            "POST /api/download HTTP/1.1\r\nHost: 127.0.0.1:41923\r\nX-MediaX-Token: {token}\r\n\r\n{{\"url\":\"file:///etc/passwd\"}}"
        );
        let req = parse_http_request(&raw_bad_url).unwrap();
        assert_eq!(
            evaluate_request(&req, &token),
            BridgeDecision::BadRequest("Invalid or unsupported URL")
        );

        let raw_ok = format!(
            "POST /api/download HTTP/1.1\r\nHost: 127.0.0.1:41923\r\nX-MediaX-Token: {token}\r\n\r\n{{\"url\":\"https://example.com/video.mp4\",\"mode\":\"audio\",\"quality\":\"flac\"}}"
        );
        let req = parse_http_request(&raw_ok).unwrap();
        assert_eq!(
            evaluate_request(&req, &token),
            BridgeDecision::Enqueue(BridgeDownloadRequest {
                url: "https://example.com/video.mp4".to_string(),
                mode: "audio".to_string(),
                quality: "flac".to_string(),
            })
        );
    }
}
