//! The download runner: executes one yt-dlp process end-to-end.
//!
//! Emits structured [`ProgressEvent`]s through a tokio channel, supports
//! cancellation via a [`tokio::sync::Notify`] token and never blocks the
//! caller (async, designed to be spawned on a tokio worker).

use crate::core::progress::{classify_line, parse_progress_line};
use crate::engines::ytdlp::YtDlp;
use crate::error::{MediaxError, Result};
use crate::models::{DownloadRequest, DownloadState, ProgressEvent};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::mpsc;

/// Outcome of one finished download attempt.
#[derive(Debug)]
pub enum DownloadOutcome {
    Completed { output_path: Option<String> },
    Failed { message: String },
}

/// Spawn yt-dlp for `request`, streaming progress into `tx`.
///
/// `cancel` terminates the process (pause / cancel). The function returns
/// `Failed { message: "cancelled" }` in that case; the caller decides how
/// to interpret it against the queue state.
pub async fn run_download(
    engine: &YtDlp,
    request: &DownloadRequest,
    tx: mpsc::Sender<ProgressEvent>,
    cancel: std::sync::Arc<tokio::sync::Notify>,
) -> Result<DownloadOutcome> {
    let args = YtDlp::build_download_args(request);
    tracing::info!(url = %request.url, "starting download");

    let mut cmd = Command::new(&engine.binary);
    cmd.args(&args)
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true);
    crate::platform::hide_console_tokio(&mut cmd);
    let mut child: Child = cmd.spawn()?;

    let stdout = child.stdout.take().expect("stdout piped");
    let stderr = child.stderr.take().expect("stderr piped");

    // Drain stderr into an error buffer (yt-dlp reports errors here).
    let stderr_task = tokio::spawn(async move {
        let mut buf = String::new();
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if buf.len() < 16_000 {
                buf.push_str(&line);
                buf.push('\n');
            }
        }
        buf
    });

    // Reader task: JSON progress lines + yt-dlp phase lines.
    let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
    let read_tx = tx.clone();
    let read_task = tokio::spawn(async move {
        let mut last_filename = String::new();
        let mut final_path: Option<String> = None;
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(mut ev) = parse_progress_line(&line) {
                if ev.filename.is_empty() {
                    ev.filename = last_filename.clone();
                } else {
                    last_filename = ev.filename.clone();
                    // Remember the last non-temporary filename as likely
                    // output — but never intermediate streams like
                    // "name.f137.mp4" / "name.f140.m4a" (deleted after the
                    // merge; the [Merger] line provides the real file).
                    if !ev.filename.ends_with(".part") && !looks_intermediate(&ev.filename) {
                        final_path = Some(ev.filename.clone());
                    }
                }
                let _ = read_tx.send(ev).await;
            } else {
                let state = classify_line(&line);
                if state == DownloadState::Processing {
                    let _ = read_tx
                        .send(ProgressEvent {
                            state,
                            filename: last_filename.clone(),
                            message: Some(line.clone()),
                            ..Default::default()
                        })
                        .await;
                }
                // Destination lines also appear inside Processing lines
                // ([Merger] Merging formats into "x.mp4"), so scan every
                // non-JSON line for a final path.
                if let Some(path) = extract_destination(&line) {
                    final_path = Some(path);
                }
            }
        }
        // stdout EOF: the process ended on its own (or was killed).
        let _ = done_tx.send(());
        final_path
    });

    // Cancellation race: kill on notify; otherwise reap when done and keep
    // the exit status — a non-zero exit means the download FAILED, even
    // though the process ended on its own (yt-dlp prints errors on stderr
    // and exits 1; marking that "Completed" produced the silent 0 B bugs).
    let cancel_task = tokio::spawn(async move {
        tokio::select! {
            _ = cancel.notified() => {
                let _ = child.kill().await;
                let _ = child.wait().await;
                (false, None)
            }
            _ = done_rx => {
                let st = child.wait().await.ok();
                (true, st)
            }
        }
    });

    let final_path = read_task.await.unwrap_or(None);
    let (natural, exit_status) = cancel_task.await.unwrap_or((true, None));
    let stderr_buf = stderr_task.await.unwrap_or_default();

    if natural {
        let success = exit_status.map(|s| s.success()).unwrap_or(false);
        if !success {
            let tail: String = stderr_buf
                .lines()
                .filter(|l| !l.trim().is_empty())
                .rev()
                .take(3)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join(" | ");
            return Ok(DownloadOutcome::Failed {
                message: if tail.is_empty() {
                    format!(
                        "yt-dlp exited with code {}",
                        exit_status.map(|s| s.code().unwrap_or(-1)).unwrap_or(-1)
                    )
                } else {
                    format!("yt-dlp failed: {}", tail)
                },
            });
        }
        if let Some(p) = final_path.clone() {
            let _ = tx
                .send(ProgressEvent {
                    state: DownloadState::Completed,
                    percent: 100.0,
                    filename: p,
                    ..Default::default()
                })
                .await;
        }
        Ok(DownloadOutcome::Completed {
            output_path: final_path,
        })
    } else {
        Ok(DownloadOutcome::Failed {
            message: "cancelled".to_string(),
        })
    }
}

/// Detect yt-dlp intermediate stream files (`name.f137.mp4`, `name.f140.m4a`):
/// a `.f<digits>.` segment right before the extension. These are deleted
/// after the merge and must never be recorded as the final output.
pub fn looks_intermediate(path: &str) -> bool {
    let name = std::path::Path::new(path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string());
    // strip the extension
    let stem = match name.rfind('.') {
        Some(i) => &name[..i],
        None => return false,
    };
    // find ".f" + digits at the end of the stem
    match stem.rfind(".f") {
        Some(i) => stem[i + 2..].chars().all(|c| c.is_ascii_digit()) && i + 2 < stem.len(),
        None => false,
    }
}

/// Extract the final output path from yt-dlp status lines. Handles:
/// - `[download] Destination: <path>` (and `[ExtractAudio]`/`[VideoConvertor]` variants)
/// - `[Merger] Merging formats into "<path>"` — the true final file of a
///   merged video+audio download (the intermediate `.fNNN` streams are
///   deleted after the merge, so they must never be recorded).
fn extract_destination(line: &str) -> Option<String> {
    let l = line.trim();
    if let Some(rest) = l.strip_prefix("[Merger] Merging formats into ") {
        let p = rest.trim().trim_matches('"');
        if !p.is_empty() {
            return Some(p.to_string());
        }
    }
    if let Some(idx) = l.find("Destination: ") {
        let p = l[idx + "Destination: ".len()..].trim().trim_matches('"');
        if !p.is_empty() {
            return Some(p.to_string());
        }
    }
    None
}

/// Registry of running download processes, keyed by queue id.
#[derive(Debug, Default)]
pub struct ProcessManager {
    children: std::collections::HashMap<u64, Child>,
}

impl ProcessManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, id: u64, child: Child) {
        self.children.insert(id, child);
    }

    /// Terminate a running download (cancel). Returns true if it existed.
    pub async fn cancel(&mut self, id: u64) -> bool {
        if let Some(mut child) = self.children.remove(&id) {
            let _ = child.kill().await;
            tracing::info!(id, "download process killed");
            true
        } else {
            false
        }
    }

    /// Whether any process is registered for `id`.
    pub fn is_running(&self, id: u64) -> bool {
        self.children.contains_key(&id)
    }

    pub fn running_ids(&self) -> Vec<u64> {
        self.children.keys().copied().collect()
    }
}

impl Drop for ProcessManager {
    fn drop(&mut self) {
        // kill_on_drop(true) is set on every spawn, so children are
        // terminated when the manager (and the process) exits.
        for (id, _) in self.children.drain() {
            tracing::debug!(id, "dropping download child (kill_on_drop)");
        }
    }
}

/// Locate a yt-dlp binary, convenience wrapper used by the app.
pub fn detect_engine(dirs: &[std::path::PathBuf]) -> Result<YtDlp> {
    YtDlp::detect(dirs).map_err(|_| MediaxError::EngineNotFound("yt-dlp".into()))
}

/// Split `total_bytes` into inclusive `(start, end)` HTTP Range chunks.
/// Clamps connections to `1..=16` and guarantees full contiguous coverage.
pub fn plan_byte_ranges(total_bytes: u64, connections: u32) -> Vec<(u64, u64)> {
    if total_bytes == 0 {
        return Vec::new();
    }
    let n = (connections.clamp(1, 16) as u64).min(total_bytes);
    let base = total_bytes / n;
    let rem = total_bytes % n;
    let mut ranges = Vec::with_capacity(n as usize);
    let mut start = 0u64;
    for i in 0..n {
        let len = base + u64::from(i < rem);
        let end = start + len - 1;
        ranges.push((start, end));
        start = end + 1;
    }
    ranges
}

/// Parse HTTP response headers (following redirects: keeps the **last**
/// `Content-Length` / `Accept-Ranges` seen).
pub fn parse_content_length_and_ranges(headers: &str) -> (Option<u64>, bool) {
    let mut length: Option<u64> = None;
    let mut accepts_ranges = false;
    for line in headers.lines() {
        let l = line.trim();
        if l.is_empty() {
            continue;
        }
        let lower = l.to_ascii_lowercase();
        if lower.starts_with("http/") {
            // New redirect hop: reset previous hop's headers.
            length = None;
            accepts_ranges = false;
        } else if let Some(rest) = lower.strip_prefix("content-length:") {
            if let Ok(v) = rest.trim().parse::<u64>() {
                length = Some(v);
            }
        } else if let Some(rest) = lower.strip_prefix("accept-ranges:") {
            accepts_ranges = rest.trim().contains("bytes");
        }
    }
    (length, accepts_ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destination_extraction() {
        assert_eq!(
            extract_destination("[download] Destination: videos/My Video.f303.mp4"),
            Some("videos/My Video.f303.mp4".to_string())
        );
        assert_eq!(extract_destination("[Merger] Merging"), None);
        assert_eq!(extract_destination("[download] Destination:"), None);
    }

    #[test]
    fn merger_line_gives_final_path() {
        assert_eq!(
            extract_destination("[Merger] Merging formats into \"SAJNA VE [abc123].mp4\""),
            Some("SAJNA VE [abc123].mp4".to_string())
        );
        assert_eq!(
            extract_destination("[ExtractAudio] Destination: song.mp3"),
            Some("song.mp3".to_string())
        );
    }

    #[test]
    fn intermediate_stream_names_detected() {
        assert!(looks_intermediate("C:\\dl\\Video [id].f137.mp4"));
        assert!(looks_intermediate("/dl/Audio [id].f140.m4a"));
        assert!(looks_intermediate("clip.f303.webm"));
        assert!(!looks_intermediate("C:\\dl\\Video [id].mp4"));
        assert!(!looks_intermediate("Movie.f2023.1080p.mp4")); // digits not at stem end
        assert!(!looks_intermediate("song.opus"));
    }

    #[test]
    fn plans_contiguous_byte_ranges() {
        let r = plan_byte_ranges(10, 4);
        assert_eq!(r, vec![(0, 2), (3, 5), (6, 7), (8, 9)]);
        assert_eq!(plan_byte_ranges(0, 8), Vec::<(u64, u64)>::new());
        assert_eq!(plan_byte_ranges(100, 32).len(), 16);
        assert_eq!(plan_byte_ranges(3, 8), vec![(0, 0), (1, 1), (2, 2)]);
    }

    #[test]
    fn parses_redirected_range_headers() {
        let hdrs = "\
HTTP/2 302\r\ncontent-length: 0\r\n\r\n\
HTTP/2 200\r\nAccept-Ranges: bytes\r\nContent-Length: 72246886\r\n";
        let (len, ok) = parse_content_length_and_ranges(hdrs);
        assert_eq!(len, Some(72_246_886));
        assert!(ok);
    }

    #[test]
    fn process_manager_registry() {
        let pm = ProcessManager::new();
        assert!(!pm.is_running(1));
        assert!(pm.running_ids().is_empty());
    }
}
