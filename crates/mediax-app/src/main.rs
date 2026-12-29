//! MediaX — desktop application entry point.
//!
//! Owns the Slint UI and drives `mediax-core` (yt-dlp / FFmpeg engines,
//! queue, SQLite persistence) from a Tokio runtime. The UI thread is never
//! blocked: all engine work runs in Tokio tasks and hops back to the UI
//! thread with `slint::invoke_from_event_loop`.

// Hide the console window for release builds on Windows: the app is a GUI
// application and launching it must not spawn a terminal alongside the UI.
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use mediax_core::core::downloader::{run_download, DownloadOutcome};
use mediax_core::core::format_selector as fs;
use mediax_core::core::metadata::{looks_like_playlist, validate_url};
use mediax_core::core::organizer::{self, FolderContext, MediaCategory};
use mediax_core::core::playlist::{dedupe_entries, PlaylistPlan};
use mediax_core::core::queue::{DownloadQueue, Priority};
use mediax_core::core::scheduler;
use mediax_core::engines::ffmpeg::{
    Container, ConversionJob, FfAudioCodec, Ffmpeg, QualityPreset, VideoCodec,
};
use mediax_core::engines::ffprobe;
use mediax_core::engines::ytdlp::YtDlp;
use mediax_core::models::{
    AppSettings, AudioCodec, DownloadKind, DownloadRequest, DownloadState, PlaylistInfo, VideoInfo,
};
use mediax_core::services::diagnostics;
use mediax_core::services::update as dep_update;
use mediax_core::storage::database::{Database, HistoryOrder};
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel, Weak};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::io::BufReader;

slint::include_modules!();

mod bridge;

mod notifier;
mod player;

const APP_VERSION: &str = env!("MEDIAX_VERSION");
const MAX_TERM_LOGS: usize = 500;

#[derive(Debug, Clone)]
struct AppLogEntry {
    time: String,
    level: String,
    source: String,
    message: String,
}

fn format_log_time() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

fn push_log(ctx: &Arc<Ctx>, level: &str, source: &str, message: &str) {
    let msg = message.trim().to_string();
    if msg.is_empty() {
        return;
    }
    let entry = AppLogEntry {
        time: format_log_time(),
        level: level.to_string(),
        source: source.to_string(),
        message: msg,
    };
    {
        let mut logs = ctx.logs.lock().unwrap();
        if logs.len() >= MAX_TERM_LOGS {
            logs.pop_front();
        }
        logs.push_back(entry);
    }
    let ctx2 = ctx.clone();
    ui_set(ctx.ui.clone(), move |ui| {
        sync_terminal_model(ui, &ctx2);
    });
}

fn filtered_log_entries(ui: &AppWindow, ctx: &Ctx) -> Vec<AppLogEntry> {
    let filter = ui.get_term_filter_level().trim().to_uppercase();
    let q = ui.get_term_search_text().trim().to_lowercase();
    let logs = ctx.logs.lock().unwrap();
    logs.iter()
        .filter(|e| filter.is_empty() || e.level == filter)
        .filter(|e| {
            q.is_empty()
                || e.message.to_lowercase().contains(&q)
                || e.source.to_lowercase().contains(&q)
                || e.level.to_lowercase().contains(&q)
        })
        .cloned()
        .collect()
}

fn sync_terminal_model(ui: &AppWindow, ctx: &Ctx) {
    let (total, errors) = {
        let logs = ctx.logs.lock().unwrap();
        (
            logs.len() as i32,
            logs.iter().filter(|e| e.level == "ERROR").count() as i32,
        )
    };
    let rows: Vec<LogRowData> = filtered_log_entries(ui, ctx)
        .into_iter()
        .rev()
        .map(|e| LogRowData {
            time: e.time.into(),
            level: e.level.into(),
            source: e.source.into(),
            message: e.message.into(),
        })
        .collect();
    ui.set_term_total_count(total);
    ui.set_term_error_count(errors);
    ui.set_term_logs(ModelRc::new(VecModel::from(rows)));
}

fn format_logs_report(entries: &[AppLogEntry]) -> String {
    let mut out = format!(
        "MediaX Diagnostic Log Report\nVersion: {} ({} · {})\nPlatform: {} ({})\n\n",
        APP_VERSION,
        env!("MEDIAX_CHANNEL"),
        env!("MEDIAX_GIT_SHA"),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    for e in entries {
        out.push_str(&format!(
            "{} {:<5} [{}] {}\n",
            e.time, e.level, e.source, e.message
        ));
    }
    out
}

// ---------------------------------------------------------------------------
// Shared application state (Send + Sync; the UI handle is stored as Weak)
// ---------------------------------------------------------------------------

type ThumbRgba = (Vec<u8>, u32, u32);

struct Ctx {
    ui: Weak<AppWindow>,
    rt: tokio::runtime::Handle,
    db: Arc<Mutex<Database>>,
    settings: Arc<Mutex<AppSettings>>,
    queue: Arc<Mutex<DownloadQueue>>,
    cancels: Arc<Mutex<HashMap<u64, Arc<tokio::sync::Notify>>>>,
    ytdlp: Arc<Mutex<Option<YtDlp>>>,
    ffmpeg: Arc<Mutex<Option<Ffmpeg>>>,
    metadata: Arc<Mutex<Option<VideoInfo>>>,
    meta_cache: Arc<Mutex<HashMap<String, VideoInfo>>>,
    meta_abort: Arc<Mutex<Option<tokio::task::AbortHandle>>>,
    meta_timer_abort: Arc<Mutex<Option<tokio::task::AbortHandle>>>,
    speed_history: Arc<Mutex<std::collections::VecDeque<f64>>>,
    peak_speed: Arc<Mutex<f64>>,
    playlist: Arc<Mutex<Option<PlaylistInfo>>>,
    playlist_entries: Arc<Mutex<Vec<mediax_core::models::PlaylistEntry>>>,
    playlist_thumbs: Arc<Mutex<HashMap<usize, ThumbRgba>>>,
    playlist_plan: Arc<Mutex<PlaylistPlan>>,
    subs_selected: Arc<Mutex<std::collections::HashSet<String>>>,
    conv_cancel: Arc<tokio::sync::Notify>,
    extractors: Arc<Mutex<Vec<mediax_core::core::platform_detector::ExtractorEntry>>>,
    image_dir: Arc<Mutex<PathBuf>>,
    live_cancel: Arc<tokio::sync::Notify>,
    logs: Arc<Mutex<std::collections::VecDeque<AppLogEntry>>>,
    data_dir: PathBuf,
    thumb_dir: PathBuf,
}

impl Ctx {
    fn engine_dirs(&self) -> Vec<PathBuf> {
        vec![self.data_dir.join("bin")]
    }
}

// ---------------------------------------------------------------------------
// Model synchronization helpers — call on the UI thread only
// ---------------------------------------------------------------------------

fn toast(ui: &AppWindow, msg: &str) {
    ui.set_toast_message(msg.to_string().into());
    ui.set_toast_visible(true);
}

fn display_title_of(req: &DownloadRequest) -> String {
    if req.display_title.is_empty() {
        req.url.clone()
    } else {
        req.display_title.clone()
    }
}

/// Play a media file or stream URL directly: prefer `mpv` with JSON IPC when
/// installed, then VLC, otherwise the system default player.
fn play_file(path: &str) {
    let extra_dirs = APP_CTX
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|c| c.engine_dirs()))
        .unwrap_or_default();
    if try_launch_mpv(path, &extra_dirs) {
        return;
    }
    if let Some(vlc) = mediax_core::platform::find_vlc() {
        if std::process::Command::new(vlc).arg(path).spawn().is_ok() {
            return;
        }
    }
    let _ = open::that(path);
}

fn try_launch_mpv(target: &str, extra_dirs: &[PathBuf]) -> bool {
    let Some(mpv) = mediax_core::engines::mpv::find_mpv(extra_dirs) else {
        return false;
    };
    let ipc = mediax_core::engines::mpv::mpv_ipc_endpoint(std::process::id());
    let args = mediax_core::engines::mpv::mpv_launch_args(&ipc, target, false);
    std::process::Command::new(mpv).args(args).spawn().is_ok()
}

/// Strip filesystem-invalid characters for a user-provided output name.
fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
            _ => c,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

fn sync_queue_model(ui: &AppWindow, ctx: &Ctx) {
    let filter = ui.get_queue_filter().trim().to_string();
    let search = ui.get_queue_search().trim().to_lowercase();
    let (all_count, active_count, queued_count, completed_count, failed_count, total_bps, items) = {
        let q = ctx.queue.lock().unwrap();
        let mut all_c = 0i32;
        let mut active_c = 0i32;
        let mut queued_c = 0i32;
        let mut done_c = 0i32;
        let mut fail_c = 0i32;
        let mut bps = 0.0f64;
        let mut list = Vec::new();
        for it in q.items() {
            let state = it.state;
            all_c += 1;
            match state {
                DownloadState::Downloading
                | DownloadState::Extracting
                | DownloadState::Processing => {
                    active_c += 1;
                    if let Some(s) = it.progress.speed {
                        if s > 0.0 {
                            bps += s;
                        }
                    }
                }
                DownloadState::Queued | DownloadState::Paused => queued_c += 1,
                DownloadState::Completed => done_c += 1,
                DownloadState::Failed => fail_c += 1,
                DownloadState::Cancelled => {}
            }
            if !filter.is_empty() && !state.label().eq_ignore_ascii_case(&filter) {
                continue;
            }
            if !search.is_empty() {
                let title = display_title_of(&it.request).to_lowercase();
                let url = it.request.url.to_lowercase();
                if !title.contains(&search) && !url.contains(&search) {
                    continue;
                }
            }
            list.push(QueueItemData {
                id: it.id as i32,
                title: display_title_of(&it.request).into(),
                state: state.label().into(),
                percent: it.progress.percent as f32,
                speed: it.progress.speed_label().into(),
                eta: it.progress.eta_label().into(),
                size: it.progress.size_label().into(),
                error: if state == DownloadState::Completed || state == DownloadState::Cancelled {
                    "".into()
                } else {
                    it.error.clone().unwrap_or_default().into()
                },
                can_pause: matches!(
                    state,
                    DownloadState::Downloading | DownloadState::Extracting
                ),
                can_resume: state == DownloadState::Paused,
                can_cancel: !state.is_terminal() && state != DownloadState::Paused,
                can_retry: state == DownloadState::Failed,
            });
        }
        (all_c, active_c, queued_c, done_c, fail_c, bps, list)
    };
    ui.set_queue_count_all(all_count);
    ui.set_queue_count_active(active_count);
    ui.set_queue_count_queued(queued_count);
    ui.set_queue_count_completed(completed_count);
    ui.set_queue_count_failed(failed_count);
    ui.set_queue_items(ModelRc::new(VecModel::from(items)));

    // Update live speed sparkline & peak readout (zero allocations when idle).
    let peak = {
        let mut p = ctx.peak_speed.lock().unwrap();
        if total_bps > *p {
            *p = total_bps;
        }
        *p
    };
    let samples: Vec<f32> = {
        let mut hist = ctx.speed_history.lock().unwrap();
        if hist.len() >= 20 {
            hist.pop_front();
        }
        hist.push_back(total_bps);
        let denom = peak.max(1.0);
        hist.iter().map(|v| (*v / denom) as f32).collect()
    };
    ui.set_total_speed_label(if total_bps > 0.0 {
        format!(
            "{}/s",
            mediax_core::models::video::human_size(total_bps as u64)
        )
        .into()
    } else {
        "0 B/s".into()
    });
    ui.set_peak_speed_label(if peak > 0.0 {
        format!("{}/s", mediax_core::models::video::human_size(peak as u64)).into()
    } else {
        "—".into()
    });
    ui.set_speed_samples(ModelRc::new(VecModel::from(samples)));
    persist_pending_queue(ctx);
    refresh_stats(ui, ctx);
}

const PENDING_QUEUE_KEY: &str = "pending_queue";

fn persist_pending_queue(ctx: &Ctx) {
    let pending: Vec<DownloadRequest> = {
        let q = ctx.queue.lock().unwrap();
        q.items()
            .filter(|it| {
                !matches!(
                    it.state,
                    DownloadState::Completed | DownloadState::Cancelled
                )
            })
            .map(|it| it.request.clone())
            .collect()
    };
    if let Ok(json) = serde_json::to_string(&pending) {
        let _ = ctx.db.lock().unwrap().set_setting(PENDING_QUEUE_KEY, &json);
    }
}

fn restore_pending_queue(ctx: &Ctx) {
    let raw = ctx
        .db
        .lock()
        .unwrap()
        .get_setting(PENDING_QUEUE_KEY)
        .ok()
        .flatten();
    let Some(json) = raw else { return };
    let Ok(reqs) = serde_json::from_str::<Vec<DownloadRequest>>(&json) else {
        return;
    };
    if reqs.is_empty() {
        return;
    }
    let mut q = ctx.queue.lock().unwrap();
    for mut req in reqs {
        if !Path::new(&req.output_template).is_absolute() {
            let base = ctx.settings.lock().unwrap().download_dir.clone();
            let dir = if base.trim().is_empty() {
                mediax_core::platform::default_download_dir().unwrap_or_else(|_| PathBuf::from("."))
            } else {
                PathBuf::from(base)
            };
            let tpl = if req.output_template.trim().is_empty() {
                "%(title)s [%(id)s].%(ext)s".to_string()
            } else {
                req.output_template.clone()
            };
            req.output_template = dir.join(tpl).to_string_lossy().to_string();
        }
        if !req.url.trim().is_empty() {
            let id = q.push(req, Priority::Normal);
            // Restore safely as Paused so nothing auto-starts without consent.
            q.pause(id);
        }
    }
}

fn refresh_stats(ui: &AppWindow, ctx: &Ctx) {
    let (active, failed) = {
        let q = ctx.queue.lock().unwrap();
        (q.active_count(), q.failed_ids().len())
    };
    let history = ctx
        .db
        .lock()
        .unwrap()
        .list_history("", None, HistoryOrder::DateDesc, 10_000)
        .unwrap_or_default();
    let total = history.iter().filter(|h| h.status == "completed").count();
    let size: u64 = history.iter().map(|h| h.size_bytes).sum();
    ui.set_stat_active(format!("{}", active).into());
    ui.set_stat_failed(format!("{}", failed).into());
    ui.set_stat_total(format!("{}", total).into());
    ui.set_stat_size(mediax_core::models::video::human_size(size).into());
}

fn sync_history_model(ui: &AppWindow, ctx: &Ctx) {
    let query = ui.get_history_search().to_string();
    let kind = ui.get_history_filter().to_string();
    let kind_opt = if kind.is_empty() {
        None
    } else {
        Some(kind.as_str())
    };
    let dl_dir = ctx.settings.lock().unwrap().download_dir.clone();
    let rows: Vec<HistoryRowData> = ctx
        .db
        .lock()
        .unwrap()
        .list_history(&query, kind_opt, HistoryOrder::DateDesc, 500)
        .unwrap_or_default()
        .into_iter()
        .map(|h| {
            // A resolved file (recorded path, or same name in the download
            // folder) counts as present — repairs old "file moved" rows.
            let file_missing = mediax_core::core::history::resolve_file(&h, &dl_dir).is_none();
            HistoryRowData {
                id: h.id as i32,
                title: h.title.into(),
                kind: h.kind.into(),
                size: mediax_core::models::video::human_size(h.size_bytes).into(),
                date: mediax_core::core::history::friendly_date(&h.downloaded_at).into(),
                url: h.url.into(),
                file_missing,
            }
        })
        .collect();
    ui.set_history_rows(ModelRc::new(VecModel::from(rows)));
}

fn scan_library_recursive(
    root: &Path,
    dir: &Path,
    depth: usize,
    exts: &[&str],
    rows: &mut Vec<LibraryRowData>,
) {
    if depth > 5 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            scan_library_recursive(root, &p, depth + 1, exts, rows);
            continue;
        }
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .map(|x| x.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !exts.contains(&ext.as_str()) {
            continue;
        }
        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
        let rel_name = p
            .strip_prefix(root)
            .ok()
            .map(|r| r.to_string_lossy().to_string())
            .unwrap_or_else(|| {
                p.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default()
            });
        rows.push(LibraryRowData {
            path: p.to_string_lossy().to_string().into(),
            name: rel_name.into(),
            size: mediax_core::models::video::human_size(size).into(),
            ext: ext.into(),
        });
    }
}

fn sync_library_model(ui: &AppWindow, ctx: &Ctx) {
    let dir = {
        let s = ctx.settings.lock().unwrap();
        if s.download_dir.is_empty() {
            mediax_core::platform::default_download_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default()
        } else {
            s.download_dir.clone()
        }
    };
    ui.set_library_dir(dir.clone().into());
    const EXTS: [&str; 12] = [
        "mp4", "mkv", "webm", "mp3", "m4a", "aac", "wav", "flac", "opus", "ogg", "mov", "avi",
    ];
    let mut rows: Vec<LibraryRowData> = Vec::new();
    let root = Path::new(&dir);
    scan_library_recursive(root, root, 0, &EXTS, &mut rows);
    rows.sort_by_key(|r| r.name.to_string());
    ui.set_library_files(ModelRc::new(VecModel::from(rows)));
}

fn entry_thumb_url(e: &mediax_core::models::PlaylistEntry) -> Option<String> {
    e.thumbnail
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            let id = e.id.trim();
            if id.len() == 11 {
                Some(format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", id))
            } else {
                None
            }
        })
}

fn entry_watch_url(e: &mediax_core::models::PlaylistEntry) -> Option<String> {
    e.url.clone().filter(|s| !s.trim().is_empty()).or_else(|| {
        let id = e.id.trim();
        if id.len() == 11 {
            Some(format!("https://www.youtube.com/watch?v={}", id))
        } else {
            None
        }
    })
}

fn sync_playlist_model(ui: &AppWindow, ctx: &Ctx) {
    let entries = ctx.playlist_entries.lock().unwrap();
    let thumbs = ctx.playlist_thumbs.lock().unwrap();
    let plan = ctx.playlist_plan.lock().unwrap();
    let rows: Vec<PlaylistRowData> = entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let (thumbnail, has_thumb) = match thumbs.get(&i) {
                Some((px, w, h)) => {
                    let buf = slint::SharedPixelBuffer::clone_from_slice(px, *w, *h);
                    (slint::Image::from_rgba8(buf), true)
                }
                None => (slint::Image::default(), false),
            };
            PlaylistRowData {
                position: (i + 1) as i32,
                title: e.title.clone().into(),
                duration: e
                    .duration
                    .map(|d| mediax_core::models::video::format_duration(d as u64))
                    .unwrap_or_else(|| "--:--".into())
                    .into(),
                selected: plan.selected.contains(&(i + 1)),
                url: entry_watch_url(e).unwrap_or_default().into(),
                thumbnail,
                has_thumb,
            }
        })
        .collect();
    ui.set_pl_entries(ModelRc::new(VecModel::from(rows)));
    ui.set_pl_total(plan.total as i32);
    ui.set_pl_selected_count(plan.selected.len() as i32);
}

fn sync_formats(ui: &AppWindow, ctx: &Ctx) {
    let meta = ctx.metadata.lock().unwrap();
    let Some(info) = meta.as_ref() else { return };

    ui.set_meta_title(info.title.clone().into());
    ui.set_meta_channel(info.channel_label().into());
    ui.set_meta_duration(info.duration_label().into());
    ui.set_meta_extractor(info.extractor_key.clone().unwrap_or_default().into());
    ui.set_meta_description(
        info.description
            .clone()
            .unwrap_or_default()
            .chars()
            .take(300)
            .collect::<String>()
            .into(),
    );

    // Identify the best video + audio rows so the UI can badge them.
    let best_v_id = info
        .video_formats()
        .iter()
        .max_by_key(|f| f.height.unwrap_or(0))
        .map(|f| f.format_id.clone())
        .unwrap_or_default();
    let best_a_id = info
        .audio_formats()
        .iter()
        .max_by(|x, y| {
            x.abr
                .unwrap_or(0.0)
                .partial_cmp(&y.abr.unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|f| f.format_id.clone())
        .unwrap_or_default();

    let vids: Vec<FormatRowData> = info
        .video_formats()
        .into_iter()
        .take(60)
        .map(|f| FormatRowData {
            format_id: f.format_id.clone().into(),
            label: f.quality_label().into(),
            ext: f.ext.clone().into(),
            vcodec: f.vcodec.clone().unwrap_or_default().into(),
            acodec: f.acodec.clone().unwrap_or_default().into(),
            fps: f
                .fps
                .map(|v| format!("{:.0}", v))
                .unwrap_or_default()
                .into(),
            size: f.size_label().into(),
            note: {
                let mut parts: Vec<String> = Vec::new();
                if f.format_id == best_v_id {
                    parts.push("★ BEST".to_string());
                }
                if let Some(d) = f.dynamic_range.as_deref() {
                    if d != "SDR" {
                        parts.push(format!("HDR: {}", d));
                    }
                }
                parts.join(" · ")
            }
            .into(),
        })
        .collect();
    let auds: Vec<FormatRowData> = info
        .audio_formats()
        .into_iter()
        .take(40)
        .map(|f| FormatRowData {
            format_id: f.format_id.clone().into(),
            label: f.quality_label().into(),
            ext: f.ext.clone().into(),
            vcodec: String::new().into(),
            acodec: f.acodec.clone().unwrap_or_default().into(),
            fps: String::new().into(),
            size: f.size_label().into(),
            note: if f.format_id == best_a_id {
                "★ BEST".to_string()
            } else {
                String::new()
            }
            .into(),
        })
        .collect();

    let selected = ctx.subs_selected.lock().unwrap().clone();
    let mut seen = std::collections::HashSet::new();
    let subs: Vec<SubtitleRowData> = info
        .subtitle_tracks()
        .into_iter()
        .filter(|t| seen.insert((t.language.clone(), t.automatic)))
        .map(|t| SubtitleRowData {
            language: t.language.clone().into(),
            ext: t.ext.into(),
            kind: if t.automatic {
                "auto".into()
            } else {
                "manual".into()
            },
            selected: selected.contains(&t.language),
        })
        .collect();

    let mut res: Vec<SharedString> = vec!["Best available".into()];
    for h in fs::available_resolutions(info) {
        res.push(fs::resolution_label(h).into());
    }
    ui.set_resolutions(ModelRc::new(VecModel::from(res)));
    ui.set_video_formats(ModelRc::new(VecModel::from(vids)));
    ui.set_audio_formats(ModelRc::new(VecModel::from(auds)));
    ui.set_subtitles(ModelRc::new(VecModel::from(subs)));
    ui.set_has_metadata(true);
    ui.set_audio_source_note(
        "The best source audio stream is used. Lossy targets (MP3/M4A/AAC) require FFmpeg re-encoding; WAV/FLAC keep full quality."
            .into(),
    );

    // Best-quality recommendation + final merge container info, shown as
    // highlight chips on the New Download page and Format Explorer.
    let best_v = info
        .video_formats()
        .iter()
        .max_by_key(|f| f.height.unwrap_or(0))
        .cloned();
    let best_a = info
        .audio_formats()
        .iter()
        .max_by(|x, y| {
            x.abr
                .unwrap_or(0.0)
                .partial_cmp(&y.abr.unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .cloned();
    let best_video_text = match &best_v {
        Some(f) => format!(
            "BEST video: {} {} · {} · {}",
            f.quality_label(),
            f.ext,
            f.fps.map(|v| format!("{:.0} fps", v)).unwrap_or_default(),
            f.size_label()
        ),
        None => "BEST video: —".into(),
    };
    let best_audio_text = match &best_a {
        Some(f) => format!(
            "BEST audio: {} {} · {}",
            f.quality_label(),
            f.ext,
            f.size_label()
        ),
        None => "BEST audio: —".into(),
    };
    ui.set_best_video_info(best_video_text.into());
    ui.set_best_audio_info(best_audio_text.into());
    ui.set_merge_info(match &best_v {
        Some(f) if f.ext == "webm" => {
            "Merge target: WebM (VP9/AV1 + Opus) — best quality; choose an MP4 format for maximum device compatibility."
                .into()
        }
        Some(f) if f.ext == "mp4" => {
            "Merge target: MP4 (H.264) — plays everywhere: phones, TVs, players."
                .into()
        }
        _ => "Merge target: final container follows the selected video format.".into(),
    });

    // Duplicate-download warning from history.
    let url = info.webpage_url.clone().unwrap_or_else(|| info.id.clone());
    let dup = ctx.db.lock().unwrap().find_duplicate(&url).ok().flatten();
    match dup {
        Some(d) => {
            ui.set_has_dup(true);
            ui.set_dup_info(
                format!(
                    "Already downloaded {} — {} ({}). Downloading again creates a second copy.",
                    mediax_core::core::history::friendly_date(&d.downloaded_at),
                    d.kind,
                    mediax_core::models::video::human_size(d.size_bytes)
                )
                .into(),
            );
        }
        None => {
            ui.set_has_dup(false);
            ui.set_dup_info("".into());
        }
    }
}

// ---------------------------------------------------------------------------
// Request construction
// ---------------------------------------------------------------------------

fn organized_dir_for(
    ctx: &Ctx,
    url: &str,
    extractor: Option<&str>,
    channel: Option<&str>,
    playlist_title: Option<&str>,
    category: MediaCategory,
) -> PathBuf {
    let s = ctx.settings.lock().unwrap().clone();
    let base = if s.download_dir.is_empty() {
        mediax_core::platform::default_download_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        PathBuf::from(&s.download_dir)
    };
    let dir = organizer::resolve_output_dir(
        &base,
        &s,
        &FolderContext {
            url,
            extractor,
            channel,
            playlist_title,
            category: Some(category),
        },
    );
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn organized_template_for(
    ctx: &Ctx,
    url: &str,
    extractor: Option<&str>,
    channel: Option<&str>,
    playlist_title: Option<&str>,
    category: MediaCategory,
    custom_name: Option<&str>,
) -> String {
    let s = ctx.settings.lock().unwrap().clone();
    let dir = organized_dir_for(ctx, url, extractor, channel, playlist_title, category);
    if let Some(name) = custom_name.map(str::trim).filter(|x| !x.is_empty()) {
        return dir
            .join(format!("{}.%(ext)s", sanitize_filename(name)))
            .to_string_lossy()
            .to_string();
    }
    if Path::new(&s.output_template).is_absolute() {
        s.output_template
    } else {
        dir.join(&s.output_template).to_string_lossy().to_string()
    }
}

fn sync_folder_preview_from_ui(ui: &AppWindow) {
    let tmp = AppSettings {
        download_dir: ui.get_download_dir().to_string(),
        organize_by_platform: ui.get_organize_by_platform(),
        organize_by_type: ui.get_organize_by_type(),
        organize_by_playlist: ui.get_organize_by_playlist(),
        organize_by_channel: ui.get_organize_by_channel(),
        organize_by_date: ui.get_organize_by_date(),
        ..Default::default()
    };
    ui.set_folder_preview(organizer::preview_tree(&tmp.download_dir, &tmp).into());
}

fn base_request(ctx: &Ctx, url: &str, title: &str) -> DownloadRequest {
    let s = ctx.settings.lock().unwrap().clone();
    let dl_dir = if s.download_dir.trim().is_empty() {
        mediax_core::platform::default_download_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        PathBuf::from(&s.download_dir)
    };
    let mut req = DownloadRequest {
        url: url.to_string(),
        display_title: title.to_string(),
        // Prefix the user template with the download directory, otherwise
        // yt-dlp writes into the process working directory (the install
        // folder) and the library/history can never find the file again.
        // An absolute template is used as-is.
        output_template: if Path::new(&s.output_template).is_absolute() {
            s.output_template.clone()
        } else {
            let tpl = if s.output_template.trim().is_empty() {
                "%(title)s [%(id)s].%(ext)s"
            } else {
                s.output_template.as_str()
            };
            dl_dir.join(tpl).to_string_lossy().to_string()
        },
        ..Default::default()
    };
    req.rate_limit = if s.rate_limit.is_empty() {
        None
    } else {
        Some(s.rate_limit.clone())
    };
    req.concurrent_fragments = Some(s.fragment_concurrency);
    req.retries = Some(s.auto_retries);
    req.fragment_retries = Some(s.auto_retries);
    req.socket_timeout = Some(30);
    // YouTube (`googlevideo.com`) frequently rejects external `aria2c` with
    // exit code 22 (HTTP 403/range mismatch). Keep `aria2c` strictly opt-in
    // and skip it for YouTube URLs so yt-dlp's native downloader stays reliable.
    if let Some(deno_path) = dep_update::detect_deno(&ctx.engine_dirs()) {
        req.extra_args.push("--js-runtimes".into());
        req.extra_args
            .push(format!("deno:{}", deno_path.to_string_lossy()));
        req.extra_args.push("--remote-components".into());
        req.extra_args.push("ejs:github".into());
    }
    let lower_url = url.to_ascii_lowercase();
    let is_youtube = lower_url.contains("youtube.com") || lower_url.contains("youtu.be");
    if s.use_aria2
        && !is_youtube
        && mediax_core::engines::ytdlp::detect_aria2(&ctx.engine_dirs()).is_some()
    {
        req.extra_args
            .extend(mediax_core::engines::ytdlp::build_aria2_args(
                s.http_connections,
            ));
    }
    if s.use_download_archive {
        req.extra_args.push("--download-archive".into());
        req.extra_args
            .push(ctx.data_dir.join("archive").to_string_lossy().to_string());
    }
    if !s.schedule_time.is_empty() {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        if let Ok(ts) = scheduler::scheduled_time_to_unix_ms(&s.schedule_time, now) {
            req.extra_args.push(scheduler::start_after_marker(ts));
        }
    }
    req
}

fn push_request(ctx: &Ctx, req: DownloadRequest, priority: Priority, msg: &str) {
    // Prevent duplicate concurrent/queued/paused jobs for the exact same URL
    // so two yt-dlp processes never collide on the same `.part` file (WinError 32).
    if ctx
        .queue
        .lock()
        .unwrap()
        .has_pending_or_active_url(&req.url)
    {
        ui_set(ctx.ui.clone(), |ui| {
            let ctx = ui_ctx(ui);
            sync_queue_model(ui, &ctx);
            toast(
                ui,
                "Already in Download Queue (active or paused) — wait or resume it.",
            );
        });
        return;
    }
    let dup = ctx
        .db
        .lock()
        .unwrap()
        .find_duplicate(&req.url)
        .ok()
        .flatten();
    let completed_before = dup.map(|d| d.status == "completed").unwrap_or(false);
    let msg = msg.to_string();
    ctx.queue.lock().unwrap().push(req, priority);
    ui_set(ctx.ui.clone(), move |ui| {
        let ctx = ui_ctx(ui);
        sync_queue_model(ui, &ctx);
        if completed_before {
            toast(
                ui,
                &format!("{} — note: this URL is already in your history.", msg),
            );
        } else {
            toast(ui, &msg);
        }
    });
}

/// The Ctx is stored as a thread-local clone map keyed by nothing: the
/// simplest safe pattern is one global Arc<Ctx> set once in main.
static APP_CTX: Mutex<Option<Arc<Ctx>>> = Mutex::new(None);

fn ui_ctx(_ui: &AppWindow) -> Arc<Ctx> {
    APP_CTX.lock().unwrap().as_ref().expect("app ctx").clone()
}

fn ui_set<F>(ui: Weak<AppWindow>, f: F)
where
    F: FnOnce(&AppWindow) + Send + 'static,
{
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = ui.upgrade() {
            f(&ui);
        }
    });
}

// ---------------------------------------------------------------------------
// main
// ---------------------------------------------------------------------------

fn main() {
    let data_dir = mediax_core::platform::ensure_app_dirs()
        .map(|(d, _, _)| d)
        .unwrap_or_else(|_| std::env::temp_dir().join("MediaX"));

    // Single-instance guard: if MediaX is already running (e.g. minimized to
    // the system tray), bring its window back instead of opening a second copy
    // and duplicate tray icon.
    let bridge_token = bridge::load_or_create_token(&data_dir);
    if std::env::var_os("MEDIAX_START_PAGE").is_none()
        && bridge::try_focus_existing_instance(bridge::DEFAULT_BRIDGE_PORT, &bridge_token)
    {
        return;
    }

    // File + stdout logging.
    let logs = data_dir.join("logs");
    let file_appender = tracing_appender::rolling::daily(&logs, "app.log");
    let (writer, guard) = tracing_appender::non_blocking(file_appender);
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_writer(writer)
        .with_ansi(false)
        .init();
    std::mem::forget(guard);

    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("tokio runtime");

    let db = Arc::new(Mutex::new(
        Database::open(&data_dir.join("mediax.sqlite")).expect("open database"),
    ));
    let mut settings = mediax_core::core::settings::load(&db.lock().unwrap());
    if settings.download_dir.is_empty() {
        settings.download_dir = mediax_core::platform::default_download_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
    }
    if settings.cleanup_temp {
        let removed = mediax_core::storage::filesystem::cleanup_temp_files(&PathBuf::from(
            &settings.download_dir,
        ));
        tracing::info!(removed, "startup temp cleanup");
    }

    let ui = AppWindow::new().expect("build UI");
    ui.global::<Theme>().set_dark(settings.dark_theme);
    ui.set_diag_platform(std::env::consts::OS.into());
    ui.set_diag_version(APP_VERSION.into());
    ui.set_diag_data_dir(data_dir.to_string_lossy().to_string().into());
    ui.set_diag_log_dir(logs.to_string_lossy().to_string().into());
    ui.set_diag_channel(env!("MEDIAX_CHANNEL").into());
    ui.set_diag_commit(env!("MEDIAX_GIT_SHA").into());
    // Default to including prereleases while running on alpha/beta/rc builds.
    ui.set_app_include_prerelease(env!("MEDIAX_CHANNEL") != "stable");
    // Preferred playback backend shown in Diagnostics.
    let initial_engine_dirs = vec![data_dir.join("bin")];
    ui.set_diag_player(
        if let Some(mpv) = mediax_core::engines::mpv::find_mpv(&initial_engine_dirs) {
            format!("MPV ({})", mpv.display())
        } else if let Some(vlc) = mediax_core::platform::find_vlc() {
            format!("VLC ({})", vlc.display())
        } else {
            "system default player".to_string()
        }
        .into(),
    );

    let ctx = Arc::new(Ctx {
        ui: ui.as_weak(),
        rt: rt.handle().clone(),
        db,
        settings: Arc::new(Mutex::new(settings.clone())),
        queue: Arc::new(Mutex::new(DownloadQueue::new(
            settings.max_concurrent as usize,
        ))),
        cancels: Arc::new(Mutex::new(HashMap::new())),
        ytdlp: Arc::new(Mutex::new(None)),
        ffmpeg: Arc::new(Mutex::new(None)),
        metadata: Arc::new(Mutex::new(None)),
        meta_cache: Arc::new(Mutex::new(HashMap::new())),
        meta_abort: Arc::new(Mutex::new(None)),
        meta_timer_abort: Arc::new(Mutex::new(None)),
        speed_history: Arc::new(Mutex::new(std::collections::VecDeque::from([0.0; 20]))),
        peak_speed: Arc::new(Mutex::new(0.0)),
        playlist: Arc::new(Mutex::new(None)),
        playlist_entries: Arc::new(Mutex::new(Vec::new())),
        playlist_thumbs: Arc::new(Mutex::new(HashMap::new())),
        playlist_plan: Arc::new(Mutex::new(PlaylistPlan::default())),
        subs_selected: Arc::new(Mutex::new(std::collections::HashSet::new())),
        conv_cancel: Arc::new(tokio::sync::Notify::new()),
        extractors: Arc::new(Mutex::new(Vec::new())),
        image_dir: Arc::new(Mutex::new(
            PathBuf::from(&settings.download_dir).join("Images"),
        )),
        live_cancel: Arc::new(tokio::sync::Notify::new()),
        logs: Arc::new(Mutex::new(std::collections::VecDeque::new())),
        thumb_dir: data_dir.join("thumbs"),
        data_dir,
    });
    push_log(
        &ctx,
        "INFO",
        "app",
        &format!(
            "MediaX v{} ({} · {}) started on {} ({})",
            APP_VERSION,
            env!("MEDIAX_CHANNEL"),
            env!("MEDIAX_GIT_SHA"),
            std::env::consts::OS,
            std::env::consts::ARCH
        ),
    );
    ui.set_image_dir(
        PathBuf::from(&settings.download_dir)
            .join("Images")
            .to_string_lossy()
            .to_string()
            .into(),
    );
    *APP_CTX.lock().unwrap() = Some(ctx.clone());

    wire_callbacks(&ui, &ctx);

    // Initial UI data from settings.
    apply_settings_to_ui(&ui, &settings);
    sync_queue_model(&ui, &ctx);
    sync_history_model(&ui, &ctx);
    sync_library_model(&ui, &ctx);
    refresh_stats(&ui, &ctx);
    trigger_dep_check(&ctx, true);

    // Background pollers.
    clipboard_poller(ctx.clone());
    speed_ticker(ctx.clone());
    toast_timer(ui.as_weak());
    // Restore unfinished queue items safely as Paused from SQLite.
    restore_pending_queue(&ctx);
    start_queue_runner(&ctx);

    // Local loopback browser-extension bridge (127.0.0.1:41923 + token).
    ui.set_bridge_token(bridge_token.clone().into());
    {
        let ctx_bridge = ctx.clone();
        let ui_show = ctx.ui.clone();
        let ctx_queue = ctx.clone();
        bridge::spawn_bridge(
            bridge::DEFAULT_BRIDGE_PORT,
            bridge_token,
            move |dl| {
                let ctx = ctx_bridge.clone();
                if dl.mode == "image" {
                    let url = dl.url.clone();
                    let ctx_img = ctx.clone();
                    ctx.rt.spawn(async move {
                        let out = organized_dir_for(
                            &ctx_img,
                            &url,
                            None,
                            None,
                            None,
                            MediaCategory::Images,
                        );
                        let saved = tokio::task::spawn_blocking(move || {
                            if mediax_core::core::image_downloader::validate_image_url(&url).is_ok()
                            {
                                let _ = std::fs::create_dir_all(&out);
                                let mut cmd = std::process::Command::new("curl");
                                cmd.args([
                                    "-sSL",
                                    "--fail",
                                    "--max-time",
                                    "25",
                                    "--max-filesize",
                                    &mediax_core::core::image_downloader::MAX_IMAGE_BYTES
                                        .to_string(),
                                    &url,
                                ]);
                                mediax_core::platform::hide_console_std(&mut cmd);
                                if let Ok(output) = cmd.output() {
                                    if output.status.success() {
                                        if let Some(fmt) =
                                            mediax_core::core::image_downloader::detect_image_format(
                                                &output.stdout,
                                            )
                                        {
                                            let dest =
                                                mediax_core::core::image_downloader::unique_output_path(
                                                    &out,
                                                    "browser-image",
                                                    fmt.ext(),
                                                );
                                            if std::fs::write(&dest, &output.stdout).is_ok() {
                                                return Ok(dest);
                                            }
                                        }
                                    }
                                }
                            }
                            Err("Could not save direct image from URL.".to_string())
                        })
                        .await;
                        ui_set(ctx_img.ui.clone(), move |ui| match saved {
                            Ok(Ok(path)) => toast(ui, &format!("Saved image: {}", path.display())),
                            Ok(Err(e)) => toast(ui, &e),
                            Err(e) => toast(ui, &format!("Image task failed: {e}")),
                        });
                    });
                    return;
                }
                ui_set(ctx.ui.clone(), move |ui| {
                    let c = ui_ctx(ui);
                    let mut req = base_request(&c, &dl.url, &dl.url);
                    if dl.mode == "audio" {
                        req.kind = DownloadKind::Audio;
                        req.audio_codec = Some(match dl.quality.as_str() {
                            "m4a" | "aac" => AudioCodec::M4a,
                            "flac" => AudioCodec::Flac,
                            "wav" => AudioCodec::Wav,
                            _ => AudioCodec::Mp3,
                        });
                        req.output_template = organized_template_for(
                            &c,
                            &dl.url,
                            None,
                            None,
                            None,
                            MediaCategory::Audio,
                            None,
                        );
                    } else {
                        req.kind = DownloadKind::Video;
                        let height = dl.quality.parse::<u32>().ok();
                        req.format_selector = fs::best_video_audio(height);
                        req.output_template = organized_template_for(
                            &c,
                            &dl.url,
                            None,
                            None,
                            None,
                            MediaCategory::Video,
                            None,
                        );
                    }
                    req.embed_thumbnail = ui.get_embed_thumb();
                    req.embed_metadata = ui.get_embed_meta();
                    req.sponsorblock_remove = ui.get_sponsorblock();
                    push_request(&c, req, Priority::Normal, "Queued from browser extension");
                    toast(
                        ui,
                        &format!("Queued {} ({}) from browser.", dl.mode, dl.quality),
                    );
                });
            },
            move || {
                ui_set(ui_show.clone(), |ui| {
                    let _ = ui.window().show();
                });
            },
            move || {
                let q = ctx_queue.queue.lock().unwrap();
                let mut total_bps = 0.0f64;
                let items: Vec<serde_json::Value> = q
                    .items()
                    .take(6)
                    .map(|it| {
                        if matches!(
                            it.state,
                            DownloadState::Downloading | DownloadState::Extracting
                        ) {
                            if let Some(s) = it.progress.speed {
                                if s > 0.0 {
                                    total_bps += s;
                                }
                            }
                        }
                        serde_json::json!({
                            "id": it.id,
                            "title": display_title_of(&it.request),
                            "state": it.state.label(),
                            "progress": it.progress.percent,
                            "speed": it.progress.speed_label(),
                            "eta": it.progress.eta_label(),
                            "size": it.progress.size_label(),
                        })
                    })
                    .collect();
                let speed_label = if total_bps > 0.0 {
                    format!(
                        "{}/s",
                        mediax_core::models::video::human_size(total_bps as u64)
                    )
                } else {
                    "0 B/s".to_string()
                };
                serde_json::json!({
                    "items": items,
                    "total_speed_bps": total_bps,
                    "total_speed_label": speed_label,
                })
                .to_string()
            },
        );
    }

    // Optional initial page for automated screenshot capture (CI only).
    if let Ok(raw) = std::env::var("MEDIAX_START_PAGE") {
        if let Ok(page) = raw.trim().parse::<i32>() {
            ui.set_current_page(page);
        }
    }

    // System tray + close-to-tray (uses Slint's built-in SystemTrayIcon).
    let force_quit = Arc::new(AtomicBool::new(false));
    let _tray = setup_system_tray(&ui, &ctx, force_quit.clone());
    let tray_ready = _tray.is_some();
    {
        let ctx_close = ctx.clone();
        let force_quit_close = force_quit.clone();
        let weak_close = ui.as_weak();
        ui.window().on_close_requested(move || {
            if force_quit_close.load(Ordering::SeqCst) {
                return slint::CloseRequestResponse::HideWindow;
            }
            let min_to_tray = ctx_close.settings.lock().unwrap().minimize_to_tray;
            let active_or_queued = ctx_close
                .queue
                .lock()
                .unwrap()
                .items()
                .filter(|it| {
                    matches!(
                        it.state,
                        DownloadState::Downloading
                            | DownloadState::Extracting
                            | DownloadState::Queued
                    )
                })
                .count();
            if tray_ready && min_to_tray && active_or_queued > 0 {
                if let Some(u) = weak_close.upgrade() {
                    let _ = u.window().hide();
                }
                return slint::CloseRequestResponse::KeepWindowShown;
            }
            slint::CloseRequestResponse::HideWindow
        });
    }

    ui.run().expect("Slint event loop");
}

fn pause_all_downloads(ctx: &Arc<Ctx>) -> usize {
    let ids: Vec<u64> = {
        let mut q = ctx.queue.lock().unwrap();
        let targets: Vec<u64> = q
            .items()
            .filter(|it| {
                matches!(
                    it.state,
                    DownloadState::Downloading | DownloadState::Extracting | DownloadState::Queued
                )
            })
            .map(|it| it.id)
            .collect();
        for &id in &targets {
            q.pause(id);
        }
        targets
    };
    let cancels = ctx.cancels.lock().unwrap();
    for id in &ids {
        if let Some(n) = cancels.get(id) {
            n.notify_one();
        }
    }
    ids.len()
}

fn resume_all_downloads(ctx: &Arc<Ctx>) -> usize {
    let mut q = ctx.queue.lock().unwrap();
    let ids: Vec<u64> = q
        .items()
        .filter(|it| it.state == DownloadState::Paused)
        .map(|it| it.id)
        .collect();
    for &id in &ids {
        q.resume(id);
    }
    ids.len()
}

fn setup_system_tray(
    ui: &AppWindow,
    ctx: &Arc<Ctx>,
    force_quit: Arc<AtomicBool>,
) -> Option<MediaXTray> {
    let tray = match MediaXTray::new() {
        Ok(t) => t,
        Err(e) => {
            tracing::debug!("System tray unavailable: {e}");
            return None;
        }
    };
    {
        let weak = ui.as_weak();
        tray.on_show_window(move || {
            if let Some(u) = weak.upgrade() {
                let _ = u.window().show();
            }
        });
    }
    {
        let ctx_p = ctx.clone();
        tray.on_pause_all(move || {
            let count = pause_all_downloads(&ctx_p);
            let ctx = ctx_p.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let c = ui_ctx(ui);
                sync_queue_model(ui, &c);
                toast(ui, &format!("Paused {} download(s).", count));
            });
        });
    }
    {
        let ctx_r = ctx.clone();
        tray.on_resume_all(move || {
            let count = resume_all_downloads(&ctx_r);
            let ctx = ctx_r.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let c = ui_ctx(ui);
                sync_queue_model(ui, &c);
                toast(ui, &format!("Resumed {} download(s).", count));
            });
        });
    }
    {
        tray.on_quit_app(move || {
            force_quit.store(true, Ordering::SeqCst);
            let _ = slint::quit_event_loop();
        });
    }
    Some(tray)
}

fn apply_settings_to_ui(ui: &AppWindow, s: &AppSettings) {
    ui.set_download_dir(s.download_dir.clone().into());
    ui.set_max_concurrent(s.max_concurrent as i32);
    ui.set_fragment_concurrency(s.fragment_concurrency as i32);
    ui.set_auto_retries(s.auto_retries as i32);
    ui.set_rate_limit(s.rate_limit.clone().into());
    ui.set_schedule_time(s.schedule_time.clone().into());
    ui.set_use_archive(s.use_download_archive);
    ui.set_notifications(s.notifications);
    ui.set_output_template(s.output_template.clone().into());
    ui.set_subtitle_langs(s.subtitle_languages.clone().into());
    ui.set_prefer_srt(s.prefer_srt);
    ui.set_cleanup_temp(s.cleanup_temp);
    ui.set_organize_by_platform(s.organize_by_platform);
    ui.set_organize_by_type(s.organize_by_type);
    ui.set_organize_by_playlist(s.organize_by_playlist);
    ui.set_organize_by_channel(s.organize_by_channel);
    ui.set_organize_by_date(s.organize_by_date);
    ui.set_http_connections(s.http_connections.clamp(1, 16) as i32);
    ui.set_use_aria2(s.use_aria2);
    ui.set_minimize_to_tray(s.minimize_to_tray);
    ui.global::<Theme>().set_reduced_motion(s.reduced_motion);
    sync_folder_preview_from_ui(ui);
    ui.set_socket_timeout(30);
}

fn persist_settings_from_ui(ui: &AppWindow, ctx: &Arc<Ctx>, show_toast: bool) {
    let mut s = ctx.settings.lock().unwrap().clone();
    s.download_dir = ui.get_download_dir().to_string();
    s.max_concurrent = ui.get_max_concurrent().max(1) as u32;
    s.fragment_concurrency = ui.get_fragment_concurrency().max(1) as u32;
    s.auto_retries = ui.get_auto_retries().max(0) as u32;
    s.rate_limit = ui.get_rate_limit().to_string();
    s.schedule_time = ui.get_schedule_time().to_string();
    s.use_download_archive = ui.get_use_archive();
    s.dark_theme = ui.global::<Theme>().get_dark();
    s.notifications = ui.get_notifications();
    s.output_template = ui.get_output_template().to_string();
    s.subtitle_languages = ui.get_subtitle_langs().to_string();
    s.prefer_srt = ui.get_prefer_srt();
    s.cleanup_temp = ui.get_cleanup_temp();
    s.organize_by_platform = ui.get_organize_by_platform();
    s.organize_by_type = ui.get_organize_by_type();
    s.organize_by_playlist = ui.get_organize_by_playlist();
    s.organize_by_channel = ui.get_organize_by_channel();
    s.organize_by_date = ui.get_organize_by_date();
    s.http_connections = ui.get_http_connections().clamp(1, 16) as u32;
    s.use_aria2 = ui.get_use_aria2();
    s.minimize_to_tray = ui.get_minimize_to_tray();
    s.reduced_motion = ui.global::<Theme>().get_reduced_motion();
    sync_folder_preview_from_ui(ui);
    if !s.schedule_time.is_empty()
        && scheduler::scheduled_time_to_unix_ms(&s.schedule_time, 0).is_err()
    {
        if show_toast {
            toast(ui, "Schedule time must be HH:MM (e.g. 09:30). Not saved.");
        }
        return;
    }
    *ctx.settings.lock().unwrap() = s.clone();
    mediax_core::core::settings::save(&ctx.db.lock().unwrap(), &s).ok();
    ctx.queue
        .lock()
        .unwrap()
        .set_max_concurrent(s.max_concurrent as usize);
    let c = ui_ctx(ui);
    sync_queue_model(ui, &c);
    if show_toast {
        toast(ui, "Settings saved.");
    }
}

fn speed_ticker(ctx: Arc<Ctx>) {
    ctx.rt.clone().spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            let (total_bps, needs_decay) = {
                let q = ctx.queue.lock().unwrap();
                let mut bps = 0.0f64;
                for it in q.items() {
                    if matches!(
                        it.state,
                        DownloadState::Downloading
                            | DownloadState::Extracting
                            | DownloadState::Processing
                    ) {
                        if let Some(s) = it.progress.speed {
                            if s > 0.0 {
                                bps += s;
                            }
                        }
                    }
                }
                let non_zero_hist = ctx.speed_history.lock().unwrap().iter().any(|&v| v > 0.0);
                (bps, non_zero_hist)
            };
            // 0% CPU work when completely idle and sparkline has already decayed to zero.
            if total_bps <= 0.0 && !needs_decay {
                continue;
            }
            let peak = {
                let mut p = ctx.peak_speed.lock().unwrap();
                if total_bps > *p {
                    *p = total_bps;
                }
                *p
            };
            let samples: Vec<f32> = {
                let mut hist = ctx.speed_history.lock().unwrap();
                if hist.len() >= 20 {
                    hist.pop_front();
                }
                hist.push_back(total_bps);
                let denom = peak.max(1.0);
                hist.iter().map(|v| (*v / denom) as f32).collect()
            };
            let speed_lbl = if total_bps > 0.0 {
                format!(
                    "{}/s",
                    mediax_core::models::video::human_size(total_bps as u64)
                )
            } else {
                "0 B/s".to_string()
            };
            let peak_lbl = if peak > 0.0 {
                format!("{}/s", mediax_core::models::video::human_size(peak as u64))
            } else {
                "—".to_string()
            };
            ui_set(ctx.ui.clone(), move |ui| {
                ui.set_total_speed_label(speed_lbl.into());
                ui.set_peak_speed_label(peak_lbl.into());
                ui.set_speed_samples(ModelRc::new(VecModel::from(samples)));
            });
        }
    });
}

fn toast_timer(ui: Weak<AppWindow>) {
    let weak = ui.clone();
    let t = slint::Timer::default();
    t.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(300),
        move || {
            if let Some(u) = weak.upgrade() {
                if u.get_toast_visible() && !u.get_toast_message().is_empty() {
                    // Hide after ~4s by stamping visibility false when the
                    // message has been shown long enough (simplified tick).
                    TOAST_TICKS.fetch_add(1, Ordering::SeqCst);
                    if TOAST_TICKS.load(Ordering::SeqCst) > 13 {
                        u.set_toast_visible(false);
                        TOAST_TICKS.store(0, Ordering::SeqCst);
                    }
                }
            }
        },
    );
    std::mem::forget(t);
}

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
static TOAST_TICKS: AtomicU32 = AtomicU32::new(0);

fn clipboard_poller(ctx: Arc<Ctx>) {
    std::thread::spawn(move || {
        let mut last = String::new();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            #[cfg(feature = "desktop")]
            {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    if let Ok(text) = cb.get_text() {
                        let t = text.trim().to_string();
                        if t != last {
                            let valid = validate_url(&t).is_ok();
                            last = t.clone();
                            ui_set(ctx.ui.clone(), move |ui| {
                                if valid {
                                    ui.set_clipboard_url(t.clone().into());
                                } else {
                                    ui.set_clipboard_url("".into());
                                }
                            });
                        }
                    }
                }
            }
        }
    });
}

fn trigger_dep_check(ctx: &Arc<Ctx>, auto_setup: bool) {
    ui_set(ctx.ui.clone(), |ui| ui.set_deps_busy(true));
    let ctx = ctx.clone();
    let rt = ctx.rt.clone();
    rt.spawn(async move {
        let report = diagnostics::check_dependencies(&ctx.engine_dirs(), APP_VERSION).await;
        let mut ytdlp = None;
        let mut ffmpeg = None;
        for d in &report.dependencies {
            match (d.name.as_str(), d.available) {
                ("yt-dlp", true) => {
                    ytdlp = Some(YtDlp {
                        binary: PathBuf::from(&d.path),
                    })
                }
                ("ffmpeg", true) => {
                    ffmpeg = Some(Ffmpeg {
                        binary: PathBuf::from(&d.path),
                    })
                }
                _ => {}
            }
        }
        *ctx.ytdlp.lock().unwrap() = ytdlp;
        *ctx.ffmpeg.lock().unwrap() = ffmpeg;
        // VLC is an optional playback engine: never let a missing VLC mark the
        // required download engines (yt-dlp + FFmpeg) as unavailable.
        let ready = report
            .dependencies
            .iter()
            .filter(|d| d.name == "yt-dlp" || d.name == "ffmpeg")
            .all(|d| d.available);
        if !ready && auto_setup {
            // Missing engines on startup: install them in-app instead of
            // bouncing the user to Diagnostics.
            maybe_auto_setup(&ctx);
        }
        let mut rows: Vec<DepRowData> = report
            .dependencies
            .iter()
            .map(|d| DepRowData {
                name: d.name.clone().into(),
                available: d.available,
                version: d.version.clone().into(),
                path: d.path.clone().into(),
                message: d.message.clone().into(),
            })
            .collect();
        let extra = ctx.engine_dirs();
        let deno_path = dep_update::detect_deno(&extra);
        rows.push(DepRowData {
            name: "deno".into(),
            available: deno_path.is_some(),
            version: if deno_path.is_some() {
                "installed".into()
            } else {
                "".into()
            },
            path: deno_path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default()
                .into(),
            message: if deno_path.is_some() {
                "YouTube JS solver".into()
            } else {
                "click Install/Update".into()
            },
        });
        let aria2_path = mediax_core::engines::ytdlp::detect_aria2(&extra);
        rows.push(DepRowData {
            name: "aria2c".into(),
            available: aria2_path.is_some(),
            version: if aria2_path.is_some() {
                "installed".into()
            } else {
                "".into()
            },
            path: aria2_path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default()
                .into(),
            message: if aria2_path.is_some() {
                "optional (off by default)".into()
            } else {
                "optional".into()
            },
        });
        ui_set(ctx.ui.clone(), move |ui| {
            ui.set_dep_rows(ModelRc::new(VecModel::from(rows)));
            ui.set_engines_ready(ready);
            if !auto_setup || ready {
                ui.set_deps_busy(false);
            }
            if !ready && !auto_setup {
                toast(
                    ui,
                    "Some engines are missing — open Diagnostics to install or repair.",
                );
            }
        });
    });
}

// ---------------------------------------------------------------------------
// Queue runner + workers
// ---------------------------------------------------------------------------

fn start_queue_runner(ctx: &Arc<Ctx>) {
    let ctx = ctx.clone();
    let rt = ctx.rt.clone();
    rt.spawn(async move {
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            let next = ctx.queue.lock().unwrap().next_ready();
            if let Some(id) = next {
                spawn_worker(&ctx, id);
            }
        }
    });
}

fn direct_file_category(url: &str) -> MediaCategory {
    let base = url.split(['?', '#']).next().unwrap_or(url).to_lowercase();
    if [
        ".zip", ".7z", ".rar", ".tar.gz", ".tgz", ".tar.xz", ".gz", ".bz2",
    ]
    .iter()
    .any(|ext| base.ends_with(ext))
    {
        MediaCategory::Compressed
    } else if [".pdf", ".doc", ".docx", ".xlsx", ".pptx"]
        .iter()
        .any(|ext| base.ends_with(ext))
    {
        MediaCategory::Documents
    } else {
        MediaCategory::Programs
    }
}

async fn probe_http_ranges(url: &str) -> (Option<u64>, bool) {
    let mut cmd = tokio::process::Command::new("curl");
    cmd.args(["-sIL", "--max-time", "10", url])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .kill_on_drop(true);
    mediax_core::platform::hide_console_tokio(&mut cmd);
    let Ok(out) = cmd.output().await else {
        return (None, false);
    };
    if !out.status.success() {
        return (None, false);
    }
    let headers = String::from_utf8_lossy(&out.stdout);
    mediax_core::core::downloader::parse_content_length_and_ranges(&headers)
}

async fn run_direct_file_download(
    request: &DownloadRequest,
    connections: u32,
    tx: tokio::sync::mpsc::Sender<mediax_core::models::ProgressEvent>,
    cancel: Arc<tokio::sync::Notify>,
) -> mediax_core::error::Result<DownloadOutcome> {
    if let Err(e) = mediax_core::core::image_downloader::validate_image_url(&request.url) {
        return Ok(DownloadOutcome::Failed {
            message: format!("Blocked / invalid URL: {}", e),
        });
    }
    let dest = PathBuf::from(&request.output_template);
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let conns = connections.clamp(1, 16);
    let (total_opt, accepts_ranges) = probe_http_ranges(&request.url).await;
    const MIN_PARALLEL_BYTES: u64 = 4 * 1024 * 1024;

    if accepts_ranges && conns >= 2 {
        if let Some(total_bytes) = total_opt.filter(|&sz| sz >= MIN_PARALLEL_BYTES) {
            let ranges = mediax_core::core::downloader::plan_byte_ranges(total_bytes, conns);
            let part_paths: Vec<PathBuf> = (0..ranges.len())
                .map(|i| PathBuf::from(format!("{}.mxpart.{}", dest.display(), i)))
                .collect();

            let _ = tx
                .send(mediax_core::models::ProgressEvent {
                    state: DownloadState::Downloading,
                    total_bytes: Some(total_bytes),
                    filename: dest.to_string_lossy().to_string(),
                    message: Some(format!("Turbo download ({} connections)...", ranges.len())),
                    ..Default::default()
                })
                .await;

            let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
            let tx_prog = tx.clone();
            let parts_prog = part_paths.clone();
            let dest_prog = dest.to_string_lossy().to_string();
            let stop_prog = stop_flag.clone();
            let prog_task = tokio::spawn(async move {
                let start_time = std::time::Instant::now();
                loop {
                    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                    if stop_prog.load(std::sync::atomic::Ordering::Relaxed) {
                        break;
                    }
                    let done: u64 = parts_prog
                        .iter()
                        .map(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))
                        .sum();
                    let elapsed = start_time.elapsed().as_secs_f64().max(0.1);
                    let speed = done as f64 / elapsed;
                    let pct = ((done as f64 / total_bytes as f64) * 100.0).clamp(0.0, 99.9);
                    let eta = if speed > 1.0 && total_bytes > done {
                        Some(((total_bytes - done) as f64 / speed) as u64)
                    } else {
                        None
                    };
                    let _ = tx_prog
                        .send(mediax_core::models::ProgressEvent {
                            state: DownloadState::Downloading,
                            percent: pct,
                            downloaded_bytes: done,
                            total_bytes: Some(total_bytes),
                            speed: Some(speed),
                            eta,
                            filename: dest_prog.clone(),
                            ..Default::default()
                        })
                        .await;
                }
            });

            let mut handles = Vec::with_capacity(ranges.len());
            for (i, (r_start, r_end)) in ranges.into_iter().enumerate() {
                let url = request.url.clone();
                let ppath = part_paths[i].clone();
                let c_tok = cancel.clone();
                handles.push(tokio::spawn(async move {
                    let range_arg = format!("{}-{}", r_start, r_end);
                    let mut cmd = tokio::process::Command::new("curl");
                    cmd.args([
                        "-fSL",
                        "--retry",
                        "2",
                        "--connect-timeout",
                        "15",
                        "-r",
                        &range_arg,
                        "-o",
                    ]);
                    cmd.arg(&ppath);
                    cmd.arg(&url);
                    cmd.stdin(std::process::Stdio::null())
                        .stdout(std::process::Stdio::null())
                        .stderr(std::process::Stdio::null())
                        .kill_on_drop(true);
                    mediax_core::platform::hide_console_tokio(&mut cmd);
                    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
                    tokio::select! {
                        _ = c_tok.notified() => {
                            let _ = child.kill().await;
                            let _ = child.wait().await;
                            Err("cancelled".to_string())
                        }
                        st = child.wait() => match st {
                            Ok(s) if s.success() => Ok(()),
                            Ok(s) => Err(format!("chunk {} exit {}", i, s.code().unwrap_or(-1))),
                            Err(e) => Err(e.to_string()),
                        }
                    }
                }));
            }

            let mut all_ok = true;
            let mut err_msg = String::new();
            for h in handles {
                match h.await {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => {
                        all_ok = false;
                        if err_msg.is_empty() {
                            err_msg = e;
                        }
                    }
                    Err(e) => {
                        all_ok = false;
                        if err_msg.is_empty() {
                            err_msg = e.to_string();
                        }
                    }
                }
            }
            stop_flag.store(true, std::sync::atomic::Ordering::Relaxed);
            let _ = prog_task.await;

            if all_ok {
                let dest_merge = dest.clone();
                let parts_merge = part_paths.clone();
                let merge_res = tokio::task::spawn_blocking(move || -> std::io::Result<u64> {
                    let mut out = std::fs::File::create(&dest_merge)?;
                    let mut total = 0u64;
                    for p in &parts_merge {
                        let mut f = std::fs::File::open(p)?;
                        total += std::io::copy(&mut f, &mut out)?;
                    }
                    for p in &parts_merge {
                        let _ = std::fs::remove_file(p);
                    }
                    Ok(total)
                })
                .await;
                if let Ok(Ok(sz)) = merge_res {
                    let path = dest.to_string_lossy().to_string();
                    let _ = tx
                        .send(mediax_core::models::ProgressEvent {
                            state: DownloadState::Completed,
                            percent: 100.0,
                            downloaded_bytes: sz,
                            total_bytes: Some(sz),
                            filename: path.clone(),
                            ..Default::default()
                        })
                        .await;
                    return Ok(DownloadOutcome::Completed {
                        output_path: Some(path),
                    });
                }
            }
            for p in &part_paths {
                let _ = std::fs::remove_file(p);
            }
            if err_msg == "cancelled" {
                return Ok(DownloadOutcome::Failed {
                    message: "cancelled".into(),
                });
            }
            // Fall through to single-stream resumable curl if parallel failed.
        }
    }

    let _ = tx
        .send(mediax_core::models::ProgressEvent {
            state: DownloadState::Downloading,
            filename: dest.to_string_lossy().to_string(),
            message: Some("Direct HTTP download (resumable)...".into()),
            ..Default::default()
        })
        .await;

    let mut cmd = tokio::process::Command::new("curl");
    cmd.args([
        "-fSL",
        "-C",
        "-",
        "--retry",
        "3",
        "--connect-timeout",
        "15",
        "-o",
    ]);
    cmd.arg(&dest);
    cmd.arg(&request.url);
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    mediax_core::platform::hide_console_tokio(&mut cmd);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            return Ok(DownloadOutcome::Failed {
                message: format!("Failed to start curl: {}", e),
            });
        }
    };
    tokio::select! {
        _ = cancel.notified() => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Ok(DownloadOutcome::Failed { message: "cancelled".into() })
        }
        status = child.wait() => {
            match status {
                Ok(s) if s.success() => {
                    let sz = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
                    let path = dest.to_string_lossy().to_string();
                    let _ = tx.send(mediax_core::models::ProgressEvent {
                        state: DownloadState::Completed,
                        percent: 100.0,
                        downloaded_bytes: sz,
                        total_bytes: if sz > 0 { Some(sz) } else { None },
                        filename: path.clone(),
                        ..Default::default()
                    }).await;
                    Ok(DownloadOutcome::Completed { output_path: Some(path) })
                }
                Ok(s) => Ok(DownloadOutcome::Failed {
                    message: format!("Direct download failed (curl exit {})", s.code().unwrap_or(-1)),
                }),
                Err(e) => Ok(DownloadOutcome::Failed {
                    message: format!("Direct download error: {}", e),
                }),
            }
        }
    }
}

fn spawn_worker(ctx: &Arc<Ctx>, id: u64) {
    let (request, engine) = {
        let q = ctx.queue.lock().unwrap();
        (
            q.item(id).map(|i| i.request.clone()),
            ctx.ytdlp.lock().unwrap().clone(),
        )
    };
    let Some(request) = request else { return };
    let is_direct = mediax_core::core::platform_detector::looks_like_direct_file(&request.url);
    if !is_direct && engine.is_none() {
        ctx.queue
            .lock()
            .unwrap()
            .fail(id, "yt-dlp is not installed — check Diagnostics");
        ui_set(ctx.ui.clone(), move |ui| {
            let ctx = ui_ctx(ui);
            sync_queue_model(ui, &ctx);
        });
        return;
    }

    ctx.queue.lock().unwrap().set_state(
        id,
        if is_direct {
            DownloadState::Downloading
        } else {
            DownloadState::Extracting
        },
    );
    ui_set(ctx.ui.clone(), move |ui| {
        let ctx = ui_ctx(ui);
        sync_queue_model(ui, &ctx);
    });

    let ctx = ctx.clone();
    let rt = ctx.rt.clone();
    rt.spawn(async move {
        let (tx, mut rx) = tokio::sync::mpsc::channel::<mediax_core::models::ProgressEvent>(256);
        let cancel: Arc<tokio::sync::Notify> = Arc::new(tokio::sync::Notify::new());
        ctx.cancels.lock().unwrap().insert(id, cancel.clone());

        let req_ref = request.clone();
        let http_conns = ctx.settings.lock().unwrap().http_connections;
        let task = {
            let rt = ctx.rt.clone();
            if is_direct {
                rt.spawn(
                    async move { run_direct_file_download(&req_ref, http_conns, tx, cancel).await },
                )
            } else {
                let engine_ref = engine.expect("checked above");
                rt.spawn(async move { run_download(&engine_ref, &req_ref, tx, cancel).await })
            }
        };

        while let Some(ev) = rx.recv().await {
            ctx.queue.lock().unwrap().update_progress(id, &ev);
            let state = ctx
                .queue
                .lock()
                .unwrap()
                .item(id)
                .map(|i| i.state)
                .unwrap_or_default();
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_queue_model(ui, &ctx);
            });
            if matches!(state, DownloadState::Paused | DownloadState::Cancelled) {
                break;
            }
        }

        let outcome = task.await.ok().and_then(|r| r.ok());
        ctx.cancels.lock().unwrap().remove(&id);
        let final_state = ctx
            .queue
            .lock()
            .unwrap()
            .item(id)
            .map(|i| i.state)
            .unwrap_or_default();

        match outcome {
            Some(DownloadOutcome::Completed { output_path })
                if final_state != DownloadState::Cancelled =>
            {
                let raw = output_path.unwrap_or_default();
                // Resolve the real file. yt-dlp-reported paths can differ
                // from what later filesystem lookups see (separator style,
                // verbatim prefixes, sanitised titles), so try, in order:
                // canonicalized raw -> raw -> download_dir + basename.
                let dl_dir = ctx.settings.lock().unwrap().download_dir.clone();
                let mut path = std::fs::canonicalize(&raw)
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|_| raw.clone());
                let mut size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                if size == 0 && !raw.is_empty() {
                    if let Some(name) = Path::new(&raw).file_name() {
                        let cand = Path::new(&dl_dir).join(name);
                        if let Ok(st) = std::fs::metadata(&cand) {
                            size = st.len();
                            path = cand.to_string_lossy().to_string();
                        }
                    }
                }
                // Never wipe live counters with zeros: if the file could not
                // be stat'ed, keep the last real progress bytes.
                if size == 0 {
                    size = ctx
                        .queue
                        .lock()
                        .unwrap()
                        .item(id)
                        .map(|i| {
                            i.progress
                                .downloaded_bytes
                                .max(i.progress.total_bytes.unwrap_or(0))
                        })
                        .unwrap_or(0);
                } else {
                    ctx.queue.lock().unwrap().set_final_size(id, size);
                }
                let kind = if request.kind == DownloadKind::Audio {
                    "audio"
                } else {
                    "video"
                };
                let title = display_title_of(&request);
                let _ = ctx.db.lock().unwrap().add_history(
                    &request.url,
                    &title,
                    &path,
                    kind,
                    size,
                    "completed",
                    None,
                );
                ctx.queue.lock().unwrap().complete(id, &path);
                push_log(
                    &ctx,
                    "INFO",
                    "queue",
                    &format!("Completed: {} -> {}", title, path),
                );
                ui_set(ctx.ui.clone(), move |ui| {
                    let ctx = ui_ctx(ui);
                    sync_queue_model(ui, &ctx);
                    sync_history_model(ui, &ctx);
                    sync_library_model(ui, &ctx);
                    if ui.get_notifications() {
                        toast(ui, &format!("Finished: {}", title));
                        // System-level notification: visible even when the
                        // app is minimised or in the background.
                        notifier::notify(
                            "Download finished",
                            &format!("{} is ready in your library.", title),
                        );
                    }
                });
            }
            Some(DownloadOutcome::Failed { message }) => {
                if final_state == DownloadState::Paused || final_state == DownloadState::Cancelled {
                    // User-interrupted: keep .part file for resume; state already set.
                } else {
                    let is_final = {
                        let mut q = ctx.queue.lock().unwrap();
                        q.fail(id, &message);
                        q.is_failed(id)
                    };
                    if is_final {
                        push_log(
                            &ctx,
                            "ERROR",
                            "queue",
                            &format!("Failed (job #{}): {}", id, message),
                        );
                    } else {
                        push_log(
                            &ctx,
                            "WARN",
                            "queue",
                            &format!("Retrying (job #{}): {}", id, message),
                        );
                    }
                    ui_set(ctx.ui.clone(), move |ui| {
                        let ctx = ui_ctx(ui);
                        sync_queue_model(ui, &ctx);
                        if is_final {
                            toast(ui, &format!("Download failed: {}", message));
                            if ui.get_notifications() {
                                notifier::notify("Download failed", &message);
                            }
                        } else {
                            toast(ui, "Temporary error — retrying download...");
                        }
                    });
                }
            }
            None => {
                ctx.queue
                    .lock()
                    .unwrap()
                    .set_state(id, DownloadState::Cancelled);
            }
            // Completed while the user had already cancelled/paused: drop it.
            Some(DownloadOutcome::Completed { .. }) => {}
        }
        ui_set(ctx.ui.clone(), move |ui| {
            let ctx = ui_ctx(ui);
            sync_queue_model(ui, &ctx);
        });
    });
}

// ---------------------------------------------------------------------------
// Callback wiring
// ---------------------------------------------------------------------------

fn wire_callbacks(ui: &AppWindow, ctx: &Arc<Ctx>) {
    let ctx = ctx.clone();
    let weak_ui = ui.as_weak();

    // ---- metadata fetch ----------------------------------------------------
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_cancel_fetch(move || {
            if let Some(h) = ctx.meta_abort.lock().unwrap().take() {
                h.abort();
            }
            if let Some(h) = ctx.meta_timer_abort.lock().unwrap().take() {
                h.abort();
            }
            if let Some(ui) = w.upgrade() {
                ui.set_busy(false);
                ui.set_fetch_elapsed("".into());
                toast(&ui, "Metadata fetch cancelled.");
            }
        });
    }

    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_open_thumb_in_image(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let thumb_url = ctx
                .metadata
                .lock()
                .unwrap()
                .as_ref()
                .and_then(|m| m.thumbnail.clone())
                .unwrap_or_default();
            if thumb_url.is_empty() {
                toast(&ui, "No thumbnail URL available for this link.");
                return;
            }
            ui.set_image_url(thumb_url.into());
            ui.set_current_page(3);
            toast(&ui, "Opened thumbnail URL in Image Downloader.");
        });
    }

    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_quick_audio_download(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let Some(info) = ctx.metadata.lock().unwrap().clone() else {
                return;
            };
            let url = info.webpage_url.clone().unwrap_or_else(|| info.id.clone());
            let mut req = base_request(&ctx, &url, &info.title);
            req.kind = DownloadKind::Audio;
            req.format_selector = "bestaudio/best".into();
            req.audio_codec = Some(AudioCodec::Mp3);
            req.audio_bitrate = Some(192);
            let save_as = ui.get_save_as().to_string();
            req.output_template = organized_template_for(
                &ctx,
                &url,
                info.extractor_key.as_deref(),
                info.uploader.as_deref(),
                None,
                MediaCategory::Audio,
                Some(&save_as),
            );
            req.embed_thumbnail = ui.get_embed_thumb();
            req.embed_metadata = ui.get_embed_meta();
            push_request(
                &ctx,
                req,
                Priority::Normal,
                "Queued quick MP3 audio download",
            );
        });
    }

    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_fetch_metadata(move |url| {
            let ui = w.upgrade().expect("ui handle dropped");
            let url = url.trim().to_string();
            if let Err(e) = validate_url(&url) {
                toast(&ui, &e.to_string());
                return;
            }
            if let Some(hint) = mediax_core::core::metadata::unsupported_url_hint(&url) {
                toast(&ui, hint);
                return;
            }
            // Route direct file URLs (GitHub .zip/.exe/.apk/.pdf/.tar.gz etc.)
            // straight to the safe resumable HTTP downloader instead of yt-dlp.
            if mediax_core::core::platform_detector::looks_like_direct_file(&url) {
                let filename = mediax_core::core::platform_detector::filename_from_url(&url);
                let cat = direct_file_category(&url);
                let dir = organized_dir_for(&ctx, &url, None, None, None, cat);
                let dest = dir.join(&filename);
                let mut req = base_request(&ctx, &url, &filename);
                req.output_template = dest.to_string_lossy().to_string();
                push_request(
                    &ctx,
                    req,
                    Priority::Normal,
                    &format!("Queued direct download: {}", filename),
                );
                ui.set_current_page(6);
                return;
            }
            // Cancel any previous in-flight fetch cleanly.
            if let Some(h) = ctx.meta_abort.lock().unwrap().take() {
                h.abort();
            }
            if let Some(h) = ctx.meta_timer_abort.lock().unwrap().take() {
                h.abort();
            }

            // Instant cache hit: show metadata immediately without spawning yt-dlp.
            if let Some(cached) = ctx.meta_cache.lock().unwrap().get(&url).cloned() {
                let cached_thumb = cached.thumbnail.clone();
                let url_key = url.clone();
                *ctx.metadata.lock().unwrap() = Some(cached);
                ui.set_busy(false);
                ui.set_fetch_elapsed("".into());
                sync_formats(&ui, &ctx);
                toast(&ui, "Loaded from cache instantly.");
                let ctx_t = ctx.clone();
                ctx.rt.spawn(async move {
                    let thumb_path = fast_fetch_thumbnail(&ctx_t, &url_key, cached_thumb.as_deref()).await;
                    let thumb_px = thumb_path.as_deref().and_then(load_thumbnail_rgba);
                    ui_set(ctx_t.ui.clone(), move |ui| {
                        if let Some((px, w, h)) = thumb_px {
                            let buf = slint::SharedPixelBuffer::clone_from_slice(&px, w, h);
                            ui.set_thumbnail(slint::Image::from_rgba8(buf));
                            ui.set_has_thumb(true);
                        }
                    });
                });
                return;
            }

            ui.set_busy(true);
            ui.set_has_metadata(false);
            ui.set_has_thumb(false);
            ui.set_fetch_elapsed("0s".into());

            // Lightweight elapsed-seconds ticker while yt-dlp runs.
            let ui_timer = ctx.ui.clone();
            let timer_handle = ctx.rt.spawn(async move {
                let mut secs = 0u64;
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                    secs += 1;
                    let label = format!("{}s", secs);
                    ui_set(ui_timer.clone(), move |ui| {
                        if ui.get_busy() {
                            ui.set_fetch_elapsed(label.into());
                        }
                    });
                }
            });
            *ctx.meta_timer_abort.lock().unwrap() = Some(timer_handle.abort_handle());

            let ctx_job = ctx.clone();
            let rt = ctx.rt.clone();
            let fetch_handle = rt.spawn(async move {
                let Some(engine) = ctx_job.ytdlp.lock().unwrap().clone() else {
                    if let Some(h) = ctx_job.meta_timer_abort.lock().unwrap().take() {
                        h.abort();
                    }
                    ui_set(ctx_job.ui.clone(), |ui| {
                        ui.set_busy(false);
                        ui.set_fetch_elapsed("".into());
                        toast(ui, "yt-dlp is not installed. Open Diagnostics to install it.");
                    });
                    return;
                };
                match engine.metadata(&url, 90).await {
                    Ok(info) => {
                        if let Some(h) = ctx_job.meta_timer_abort.lock().unwrap().take() {
                            h.abort();
                        }
                        let thumb_url = info.thumbnail.clone();
                        // Cache in memory for instant repeat lookups.
                        {
                            let mut cache = ctx_job.meta_cache.lock().unwrap();
                            if cache.len() >= 40 {
                                cache.clear();
                            }
                            cache.insert(url.clone(), info.clone());
                        }
                        *ctx_job.metadata.lock().unwrap() = Some(info);

                        // Phase 1: show metadata + formats + download buttons IMMEDIATELY.
                        let is_pl = looks_like_playlist(&url);
                        ui_set(ctx_job.ui.clone(), move |ui| {
                            let ctx = ui_ctx(ui);
                            sync_formats(ui, &ctx);
                            ui.set_busy(false);
                            ui.set_fetch_elapsed("".into());
                            if is_pl {
                                toast(ui, "This looks like a playlist — use the Playlists page for batch selection.");
                            }
                        });

                        // Phase 2: fetch thumbnail fast via direct HTTP (~150ms) in background.
                        let thumb_path = fast_fetch_thumbnail(&ctx_job, &url, thumb_url.as_deref()).await;
                        let thumb_px = thumb_path.as_deref().and_then(load_thumbnail_rgba);
                        let has_thumb = thumb_px.is_some();
                        ui_set(ctx_job.ui.clone(), move |ui| {
                            if let Some((px, w, h)) = thumb_px {
                                let buf = slint::SharedPixelBuffer::clone_from_slice(&px, w, h);
                                ui.set_thumbnail(slint::Image::from_rgba8(buf));
                            }
                            ui.set_has_thumb(has_thumb);
                        });
                    }
                    Err(e) => {
                        if let Some(h) = ctx_job.meta_timer_abort.lock().unwrap().take() {
                            h.abort();
                        }
                        ui_set(ctx_job.ui.clone(), move |ui| {
                            ui.set_busy(false);
                            ui.set_fetch_elapsed("".into());
                            toast(ui, &format!("Metadata failed: {}", e));
                        });
                    }
                }
            });
            *ctx.meta_abort.lock().unwrap() = Some(fetch_handle.abort_handle());
        });
    }

    // ---- automatic download by resolution -----------------------------------
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_start_auto_download(move |res_idx| {
            let ui = w.upgrade().expect("ui handle dropped");
            let Some(info) = ctx.metadata.lock().unwrap().clone() else {
                return;
            };
            let url = info.webpage_url.clone().unwrap_or_else(|| info.id.clone());
            let selector = if res_idx <= 0 {
                fs::best_video_audio(None)
            } else {
                let heights = fs::available_resolutions(&info);
                let h = heights.get(res_idx as usize - 1).copied().unwrap_or(1080);
                fs::best_video_audio(Some(h))
            };
            let s = ctx.settings.lock().unwrap().clone();
            let mut req = base_request(&ctx, &url, &info.title);
            req.kind = DownloadKind::Video;
            req.format_selector = selector;
            // Optional user rename + smart folder organization.
            let save_as = ui.get_save_as().to_string();
            req.output_template = organized_template_for(
                &ctx,
                &url,
                info.extractor_key.as_deref(),
                info.uploader.as_deref(),
                None,
                MediaCategory::Video,
                Some(&save_as),
            );
            req.subtitle_languages = s
                .subtitle_languages
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            req.subtitle_format = if s.prefer_srt {
                Some("srt".into())
            } else {
                None
            };
            req.embed_subtitles = ui.get_embed_subs();
            req.embed_thumbnail = ui.get_embed_thumb();
            req.embed_metadata = ui.get_embed_meta();
            let cs = ui.get_clip_start().trim().to_string();
            let ce = ui.get_clip_end().trim().to_string();
            req.clip_start = if cs.is_empty() { None } else { Some(cs) };
            req.clip_end = if ce.is_empty() { None } else { Some(ce) };
            req.sponsorblock_remove = ui.get_sponsorblock();
            req.split_chapters = ui.get_split_chapters();
            push_request(&ctx, req, Priority::Normal, "Queued video download");
        });
    }

    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_queue_batch_urls(move |raw| {
            let ui = w.upgrade().expect("ui handle dropped");
            let normalized = raw.replace([',', ' '], "\n");
            let parsed = mediax_core::core::batch::parse_batch_urls(&normalized);
            if parsed.valid.is_empty() {
                toast(&ui, "No valid http(s) URLs found in batch input.");
                return;
            }
            let count = parsed.valid.len();
            for url in parsed.valid {
                if let Some(hint) = mediax_core::core::metadata::unsupported_url_hint(&url) {
                    toast(&ui, hint);
                    continue;
                }
                let mut req = base_request(&ctx, &url, &url);
                req.kind = DownloadKind::Video;
                req.format_selector = fs::best_video_audio(None);
                req.output_template = organized_template_for(
                    &ctx,
                    &url,
                    None,
                    None,
                    None,
                    MediaCategory::Video,
                    None,
                );
                req.embed_thumbnail = ui.get_embed_thumb();
                req.embed_metadata = ui.get_embed_meta();
                req.sponsorblock_remove = ui.get_sponsorblock();
                push_request(&ctx, req, Priority::Normal, "Queued from batch import");
            }
            ui.set_batch_text("".into());
            toast(
                &ui,
                &format!(
                    "Queued {} URLs ({} dupes, {} invalid skipped).",
                    count,
                    parsed.duplicates,
                    parsed.invalid.len()
                ),
            );
        });
    }

    // ---- manual format merge --------------------------------------------------
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_start_manual_merge(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let Some(info) = ctx.metadata.lock().unwrap().clone() else {
                return;
            };
            let v = ui.get_picked_video_id().to_string();
            let a = ui.get_picked_audio_id().to_string();
            if v.is_empty() {
                toast(&ui, "Pick a video format in the list first.");
                return;
            }
            let url = info.webpage_url.clone().unwrap_or_else(|| info.id.clone());
            let mut req = base_request(&ctx, &url, &info.title);
            req.kind = DownloadKind::Video;
            req.format_selector = fs::manual_merge(&v, if a.is_empty() { None } else { Some(&a) });
            let save_as = ui.get_save_as().to_string();
            req.output_template = organized_template_for(
                &ctx,
                &url,
                info.extractor_key.as_deref(),
                info.uploader.as_deref(),
                None,
                MediaCategory::Video,
                Some(&save_as),
            );
            req.embed_subtitles = ui.get_embed_subs();
            req.embed_thumbnail = ui.get_embed_thumb();
            req.embed_metadata = ui.get_embed_meta();
            push_request(
                &ctx,
                req,
                Priority::Normal,
                "Queued merge: video + audio via FFmpeg",
            );
        });
    }

    // ---- audio download ---------------------------------------------------------
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_start_audio_download(move |codec_idx, bitrate| {
            let ui = w.upgrade().expect("ui handle dropped");
            let Some(info) = ctx.metadata.lock().unwrap().clone() else {
                return;
            };
            let codec = match codec_idx {
                0 => AudioCodec::Original,
                1 => AudioCodec::Mp3,
                2 => AudioCodec::M4a,
                3 => AudioCodec::Aac,
                4 => AudioCodec::Wav,
                _ => AudioCodec::Flac,
            };
            let url = info.webpage_url.clone().unwrap_or_else(|| info.id.clone());
            let mut req = base_request(&ctx, &url, &info.title);
            req.kind = DownloadKind::Audio;
            req.format_selector = fs::best_audio_only();
            req.audio_codec = Some(codec);
            req.audio_bitrate = Some(bitrate.max(32) as u32);
            req.embed_metadata = true;
            req.embed_thumbnail = codec != AudioCodec::Wav;
            let save_as = ui.get_save_as().to_string();
            req.output_template = organized_template_for(
                &ctx,
                &url,
                info.extractor_key.as_deref(),
                info.uploader.as_deref(),
                None,
                MediaCategory::Audio,
                Some(&save_as),
            );
            req.embed_subtitles = ui.get_embed_subs();
            req.embed_thumbnail = ui.get_embed_thumb();
            req.embed_metadata = ui.get_embed_meta();
            push_request(
                &ctx,
                req,
                Priority::Normal,
                &format!("Queued audio download ({})", codec.label()),
            );
        });
    }

    // ---- subtitle selection / download ------------------------------------------
    {
        let ctx = ctx.clone();
        ui.on_toggle_sub(move |i| {
            let Some(info) = ctx.metadata.lock().unwrap().clone() else {
                return;
            };
            let mut seen = std::collections::HashSet::new();
            let langs: Vec<String> = info
                .subtitle_tracks()
                .into_iter()
                .filter(|t| seen.insert((t.language.clone(), t.automatic)))
                .map(|t| t.language)
                .collect();
            if let Some(lang) = langs.get(i as usize) {
                let mut sel = ctx.subs_selected.lock().unwrap();
                if !sel.remove(lang) {
                    sel.insert(lang.clone());
                }
            }
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_formats(ui, &ctx);
            });
        });
    }
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_download_subtitles_only(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let Some(engine) = ctx.ytdlp.lock().unwrap().clone() else {
                return;
            };
            let langs: Vec<String> = ctx.subs_selected.lock().unwrap().iter().cloned().collect();
            if langs.is_empty() {
                toast(&ui, "Select at least one subtitle language first.");
                return;
            }
            let Some(info) = ctx.metadata.lock().unwrap().clone() else {
                return;
            };
            let _url = info.webpage_url.clone().unwrap_or_else(|| info.id.clone());
            let s = ctx.settings.lock().unwrap().clone();
            let ctx2 = ctx.clone();
            let dir = organized_dir_for(
                &ctx,
                &_url,
                info.extractor_key.as_deref(),
                info.uploader.as_deref(),
                None,
                MediaCategory::Subtitles,
            );
            let out_tmpl = dir.join(&s.output_template).to_string_lossy().to_string();
            let rt = ctx.rt.clone();
            rt.spawn(async move {
                let ctx = ctx2.clone();
                let args: Vec<String> = vec![
                    "--no-playlist".into(),
                    "--skip-download".into(),
                    "--write-subs".into(),
                    "--write-auto-subs".into(),
                    "--sub-langs".into(),
                    langs.join(","),
                    "--convert-subs".into(),
                    if s.prefer_srt {
                        "srt".into()
                    } else {
                        "vtt".into()
                    },
                    "-o".into(),
                    out_tmpl,
                ];
                match engine.run_text(&args).await {
                    Ok(_) => ui_set(ctx.ui.clone(), |ui| {
                        toast(ui, "Subtitles saved to your download folder.")
                    }),
                    Err(e) => ui_set(ctx.ui.clone(), move |ui| {
                        toast(ui, &format!("Subtitle download failed: {}", e));
                    }),
                }
            });
        });
    }

    // ---- playlists ---------------------------------------------------------------
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_fetch_playlist(move |url| {
            let ui = w.upgrade().expect("ui handle dropped");
            let url = url.to_string();
            if let Err(e) = validate_url(&url) {
                toast(&ui, &e.to_string());
                return;
            }
            if let Some(hint) = mediax_core::core::metadata::unsupported_url_hint(&url) {
                toast(&ui, hint);
                return;
            }
            // Route direct file URLs (GitHub .zip/.exe/.apk/.pdf/.tar.gz etc.)
            // straight to the safe resumable HTTP downloader instead of yt-dlp.
            if mediax_core::core::platform_detector::looks_like_direct_file(&url) {
                let filename = mediax_core::core::platform_detector::filename_from_url(&url);
                let cat = direct_file_category(&url);
                let dir = organized_dir_for(&ctx, &url, None, None, None, cat);
                let dest = dir.join(&filename);
                let mut req = base_request(&ctx, &url, &filename);
                req.output_template = dest.to_string_lossy().to_string();
                push_request(
                    &ctx,
                    req,
                    Priority::Normal,
                    &format!("Queued direct download: {}", filename),
                );
                ui.set_current_page(6);
                return;
            }
            ui.set_pl_busy(true);
            let ctx = ctx.clone();
            let rt = ctx.rt.clone();
            rt.spawn(async move {
                let Some(engine) = ctx.ytdlp.lock().unwrap().clone() else {
                    ui_set(ctx.ui.clone(), |ui| {
                        ui.set_pl_busy(false);
                        toast(ui, "yt-dlp is not installed.");
                    });
                    return;
                };
                match engine.playlist(&url, 120).await {
                    Ok(pl) => {
                        let (entries, removed) = dedupe_entries(pl.entries.clone());
                        let total = entries.len();
                        let thumb_url = pl
                            .entries
                            .iter()
                            .find_map(|e| e.thumbnail.clone().filter(|s| !s.trim().is_empty()))
                            .or_else(|| {
                                pl.entries.iter().find_map(|e| {
                                    let id = e.id.trim();
                                    if id.len() == 11 {
                                        Some(format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", id))
                                    } else {
                                        None
                                    }
                                })
                            });
                        let thumb_path = match thumb_url {
                            Some(turl) if !turl.is_empty() => {
                                let dir = ctx.data_dir.join("thumbs");
                                let _ = std::fs::create_dir_all(&dir);
                                let dest = dir.join(format!("pl_{}.jpg", hash_name(&turl)));
                                match dep_update::download_file(&turl, &dest).await {
                                    Ok(_) => Some(dest),
                                    Err(_) => None,
                                }
                            }
                            _ => None,
                        };
                        let thumb_px = thumb_path.as_deref().and_then(load_thumbnail_rgba);
                        let has_thumb = thumb_px.is_some();
                        *ctx.playlist_entries.lock().unwrap() = entries.clone();
                        ctx.playlist_thumbs.lock().unwrap().clear();
                        *ctx.playlist.lock().unwrap() = Some(pl.clone());
                        *ctx.playlist_plan.lock().unwrap() =
                            mediax_core::core::playlist::PlaylistPlan::new(total);
                        let ctx_thumbs = ctx.clone();
                        let rt_thumbs = ctx.rt.clone();
                        rt_thumbs.spawn(async move {
                            let dir = ctx_thumbs.data_dir.join("thumbs");
                            let _ = std::fs::create_dir_all(&dir);
                            for (idx, e) in entries.iter().enumerate().take(25) {
                                let Some(turl) = entry_thumb_url(e) else {
                                    continue;
                                };
                                let dest = dir.join(format!("pe_{}.jpg", hash_name(&turl)));
                                if !dest.is_file() {
                                    let _ = dep_update::download_file(&turl, &dest).await;
                                }
                                if let Some(px) = load_thumbnail_rgba(&dest) {
                                    ctx_thumbs.playlist_thumbs.lock().unwrap().insert(idx, px);
                                    if idx % 3 == 2 || idx + 1 == entries.len().min(25) {
                                        ui_set(ctx_thumbs.ui.clone(), |ui| {
                                            let c = ui_ctx(ui);
                                            sync_playlist_model(ui, &c);
                                        });
                                    }
                                }
                            }
                        });
                        ui_set(ctx.ui.clone(), move |ui| {
                            if let Some((px, w, h)) = thumb_px {
                                let buf = slint::SharedPixelBuffer::clone_from_slice(&px, w, h);
                                ui.set_pl_thumbnail(slint::Image::from_rgba8(buf));
                            }
                            ui.set_pl_has_thumb(has_thumb);
                            ui.set_pl_title(pl.title.clone().into());
                            ui.set_pl_channel(pl.uploader.clone().unwrap_or_default().into());
                            ui.set_pl_total(total as i32);
                            ui.set_has_playlist(true);
                            ui.set_pl_busy(false);
                            let ctx = ui_ctx(ui);
                            sync_playlist_model(ui, &ctx);
                            if total == 0 {
                                toast(
                                    ui,
                                    "No playlist entries found — use New Download for single videos.",
                                );
                            } else if removed > 0 {
                                toast(ui, &format!("Removed {} duplicate entries.", removed));
                            }
                        });
                    }
                    Err(e) => ui_set(ctx.ui.clone(), move |ui| {
                        ui.set_pl_busy(false);
                        toast(ui, &format!("Playlist fetch failed: {}", e));
                    }),
                }
            });
        });
    }
    {
        let ctx2 = ctx.clone();
        ui.on_toggle_playlist_entry(move |i| {
            ctx2.playlist_plan.lock().unwrap().toggle(i as usize + 1);
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_playlist_model(ui, &ctx);
            });
        });
        let ctx2 = ctx.clone();
        ui.on_inspect_playlist_entry(move |i| {
            let url = ctx2
                .playlist_entries
                .lock()
                .unwrap()
                .get(i as usize)
                .and_then(entry_watch_url);
            let Some(url) = url else {
                ui_set(ctx2.ui.clone(), |ui| {
                    toast(ui, "No playable URL available for this playlist entry.");
                });
                return;
            };
            let ctx_fetch = ctx2.clone();
            ui_set(ctx2.ui.clone(), move |ui| {
                ui.set_new_url_text(url.clone().into());
                ui.set_current_page(1);
                ui.invoke_fetch_metadata(url.into());
                let _ = &ctx_fetch;
            });
        });
        let ctx2 = ctx.clone();
        ui.on_save_playlist_cover(move || {
            let (title, thumb_url, pl_url, pl_channel) = {
                let pl = ctx2.playlist.lock().unwrap();
                let entries = ctx2.playlist_entries.lock().unwrap();
                let title = pl
                    .as_ref()
                    .map(|p| p.title.clone())
                    .unwrap_or_else(|| "playlist-cover".into());
                let pl_url = pl
                    .as_ref()
                    .and_then(|p| p.webpage_url.clone())
                    .unwrap_or_default();
                let pl_channel = pl.as_ref().and_then(|p| p.uploader.clone());
                let turl = entries.iter().find_map(entry_thumb_url);
                (title, turl, pl_url, pl_channel)
            };
            let Some(turl) = thumb_url else {
                ui_set(ctx2.ui.clone(), |ui| toast(ui, "No cover thumbnail found."));
                return;
            };
            let dir = organized_dir_for(
                &ctx2,
                &pl_url,
                None,
                pl_channel.as_deref(),
                Some(&title),
                MediaCategory::Thumbnails,
            );
            let rt = ctx2.rt.clone();
            let ui_w = ctx2.ui.clone();
            rt.spawn(async move {
                let _ = std::fs::create_dir_all(&dir);
                let dest =
                    mediax_core::core::image_downloader::unique_output_path(&dir, &title, "jpg");
                match dep_update::download_file(&turl, &dest).await {
                    Ok(_) => ui_set(ui_w, move |ui| {
                        toast(ui, &format!("Saved cover: {}", dest.display()));
                    }),
                    Err(e) => ui_set(ui_w, move |ui| {
                        toast(ui, &format!("Cover save failed: {}", e));
                    }),
                }
            });
        });
        let ctx2 = ctx.clone();
        ui.on_save_video_thumbnail(move || {
            let (title, thumb_url, v_url, v_ext, v_ch) = {
                let meta = ctx2.metadata.lock().unwrap();
                match meta.as_ref() {
                    Some(info) => (
                        info.title.clone(),
                        info.thumbnail.clone(),
                        info.webpage_url.clone().unwrap_or_else(|| info.id.clone()),
                        info.extractor_key.clone(),
                        info.uploader.clone(),
                    ),
                    None => (String::new(), None, String::new(), None, None),
                }
            };
            let Some(turl) = thumb_url.filter(|s| !s.trim().is_empty()) else {
                ui_set(ctx2.ui.clone(), |ui| {
                    toast(ui, "No thumbnail available for this video.");
                });
                return;
            };
            let dir = organized_dir_for(
                &ctx2,
                &v_url,
                v_ext.as_deref(),
                v_ch.as_deref(),
                None,
                MediaCategory::Thumbnails,
            );
            let rt = ctx2.rt.clone();
            let ui_w = ctx2.ui.clone();
            rt.spawn(async move {
                let _ = std::fs::create_dir_all(&dir);
                let dest =
                    mediax_core::core::image_downloader::unique_output_path(&dir, &title, "jpg");
                match dep_update::download_file(&turl, &dest).await {
                    Ok(_) => ui_set(ui_w, move |ui| {
                        toast(ui, &format!("Saved thumbnail: {}", dest.display()));
                    }),
                    Err(e) => ui_set(ui_w, move |ui| {
                        toast(ui, &format!("Thumbnail save failed: {}", e));
                    }),
                }
            });
        });
        let ctx2 = ctx.clone();
        ui.on_select_all_playlist(move |all| {
            {
                let mut plan = ctx2.playlist_plan.lock().unwrap();
                if all {
                    plan.select_all();
                } else {
                    plan.deselect_all();
                }
            }
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_playlist_model(ui, &ctx);
            });
        });
    }
    {
        let ctx2 = ctx.clone();
        ui.on_download_selected_playlist(move || {
            let selected = ctx2.playlist_plan.lock().unwrap().selected_indices();
            if selected.is_empty() {
                ui_set(ctx2.ui.clone(), |ui| {
                    toast(ui, "Select at least one playlist entry first.")
                });
                return;
            }
            enqueue_playlist_entries(&ctx2, &selected);
        });
        let ctx2 = ctx.clone();
        ui.on_download_full_playlist(move || {
            let total = ctx2.playlist_entries.lock().unwrap().len();
            let all: Vec<usize> = (0..total).collect();
            enqueue_playlist_entries(&ctx2, &all);
        });
    }

    // ---- queue controls ------------------------------------------------------------
    {
        let ctx2 = ctx.clone();
        ui.on_queue_cancel(move |id| {
            let id = id as u64;
            ctx2.queue.lock().unwrap().cancel(id);
            if let Some(n) = ctx2.cancels.lock().unwrap().get(&id) {
                n.notify_one();
            }
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_queue_model(ui, &ctx);
            });
        });
        let ctx2 = ctx.clone();
        ui.on_queue_pause(move |id| {
            let id = id as u64;
            if ctx2.queue.lock().unwrap().pause(id) {
                if let Some(n) = ctx2.cancels.lock().unwrap().get(&id) {
                    n.notify_one();
                }
            }
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_queue_model(ui, &ctx);
            });
        });
        let ctx2 = ctx.clone();
        ui.on_queue_resume(move |id| {
            ctx2.queue.lock().unwrap().resume(id as u64);
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_queue_model(ui, &ctx);
            });
        });
        let ctx2 = ctx.clone();
        ui.on_queue_retry(move |id| {
            ctx2.queue.lock().unwrap().retry(id as u64);
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_queue_model(ui, &ctx);
            });
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_queue_filter_changed(move |f, q| {
            if let Some(ui) = w.upgrade() {
                ui.set_queue_filter(f);
                ui.set_queue_search(q);
                sync_queue_model(&ui, &ctx2);
            }
        });
        let ctx2 = ctx.clone();
        ui.on_queue_pause_all(move || {
            let count = pause_all_downloads(&ctx2);
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let c = ui_ctx(ui);
                sync_queue_model(ui, &c);
                toast(ui, &format!("Paused {} download(s).", count));
            });
        });
        let ctx2 = ctx.clone();
        ui.on_queue_resume_all(move || {
            let count = resume_all_downloads(&ctx2);
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let c = ui_ctx(ui);
                sync_queue_model(ui, &c);
                toast(ui, &format!("Resumed {} download(s).", count));
            });
        });
        let ctx2 = ctx.clone();
        ui.on_queue_clear_finished(move || {
            let active = {
                let mut q = ctx2.queue.lock().unwrap();
                q.clear_finished();
                q.items()
                    .filter(|it| {
                        matches!(
                            it.state,
                            DownloadState::Downloading
                                | DownloadState::Extracting
                                | DownloadState::Processing
                        )
                    })
                    .count()
            };
            if active == 0 {
                *ctx2.peak_speed.lock().unwrap() = 0.0;
                *ctx2.speed_history.lock().unwrap() = std::collections::VecDeque::from([0.0; 20]);
            }
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_queue_model(ui, &ctx);
            });
        });
        let ctx2 = ctx.clone();
        ui.on_queue_retry_all_failed(move || {
            let retried = {
                let mut q = ctx2.queue.lock().unwrap();
                let ids = q.failed_ids();
                let mut n = 0usize;
                for id in ids {
                    if q.retry(id) {
                        n += 1;
                    }
                }
                n
            };
            if retried > 0 {
                push_log(
                    &ctx2,
                    "INFO",
                    "queue",
                    &format!("Retried {} failed download(s).", retried),
                );
            }
            let ctx = ctx2.clone();
            ui_set(ctx.ui.clone(), move |ui| {
                let ctx = ui_ctx(ui);
                sync_queue_model(ui, &ctx);
                if retried > 0 {
                    toast(ui, &format!("Retried {} failed download(s).", retried));
                } else {
                    toast(ui, "No failed downloads to retry.");
                }
            });
        });
        let ctx2 = ctx.clone();
        ui.on_queue_open_folder(move |id| {
            let path = ctx2
                .queue
                .lock()
                .unwrap()
                .item(id as u64)
                .and_then(|i| i.output_path.clone());
            if let Some(p) = path {
                let target = PathBuf::from(&p);
                let dir = if target.is_dir() {
                    target
                } else {
                    target
                        .parent()
                        .map(|d| d.to_path_buf())
                        .unwrap_or_else(|| PathBuf::from("."))
                };
                if dir.exists() {
                    let _ = open::that(&dir);
                } else {
                    ui_set(ctx2.ui.clone(), |ui| {
                        toast(ui, "Folder no longer exists on disk.");
                    });
                }
            }
        });
        let ctx2 = ctx.clone();
        ui.on_queue_open_output(move |id| {
            let path = ctx2
                .queue
                .lock()
                .unwrap()
                .item(id as u64)
                .and_then(|i| i.output_path.clone());
            match path {
                Some(p) if PathBuf::from(&p).exists() => play_file(&p),
                Some(p) => {
                    let parent = PathBuf::from(&p).parent().map(|d| d.to_path_buf());
                    if let Some(dir) = parent.filter(|d| d.exists()) {
                        let _ = open::that(&dir);
                        ui_set(ctx2.ui.clone(), |ui| {
                            toast(ui, "File not found at saved path — opened folder.")
                        });
                    } else {
                        ui_set(ctx2.ui.clone(), |ui| {
                            toast(ui, "That file no longer exists.")
                        });
                    }
                }
                None => ui_set(ctx2.ui.clone(), |ui| {
                    toast(ui, "That file no longer exists.")
                }),
            }
        });
    }

    // ---- FFmpeg converter ------------------------------------------------------------
    {
        let w = weak_ui.clone();
        let ctx2 = ctx.clone();
        ui.on_pick_conv_input(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let ctx = ctx2.clone();
            if let Some(p) = rfd::FileDialog::new()
                .add_filter(
                    "Media",
                    &[
                        "mp4", "mkv", "webm", "mov", "avi", "mp3", "m4a", "wav", "flac",
                    ],
                )
                .pick_file()
            {
                ui.set_conv_input(p.to_string_lossy().to_string().into());
                ui.set_conv_progress(0.0);
                // Pre-inspect with FFprobe right away.
                let ctx = ctx.clone();
                let path = p.clone();
                let rt = ctx.rt.clone();
                rt.spawn(async move {
                    let Some(ffmpeg) = ctx.ffmpeg.lock().unwrap().clone() else {
                        return;
                    };
                    let probe_bin = ffmpeg
                        .binary
                        .parent()
                        .unwrap_or_else(|| Path::new("."))
                        .join(if cfg!(windows) {
                            "ffprobe.exe"
                        } else {
                            "ffprobe"
                        });
                    match ffprobe::probe(&probe_bin, &path).await {
                        Ok(info) => {
                            let desc = format!(
                                "FFprobe: {} stream(s) — {}; duration {}",
                                info.streams.len(),
                                info.video_streams()
                                    .first()
                                    .map(|v| v.video_label())
                                    .unwrap_or_else(|| "audio only".into()),
                                info.duration_secs()
                                    .map(|d| format!("{:.1}s", d))
                                    .unwrap_or_else(|| "?".into())
                            );
                            ui_set(ctx.ui.clone(), move |ui| ui.set_conv_info(desc.into()));
                        }
                        Err(e) => ui_set(ctx.ui.clone(), move |ui| {
                            ui.set_conv_info(format!("FFprobe failed: {}", e).into())
                        }),
                    }
                });
            }
        });
        let w = weak_ui.clone();
        ui.on_pick_conv_output(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            if let Some(p) = rfd::FileDialog::new().pick_file() {
                ui.set_conv_output(p.to_string_lossy().to_string().into());
            }
        });
        let w = weak_ui.clone();
        let ctx2 = ctx.clone();
        ui.on_cancel_conversion(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            ctx2.conv_cancel.notify_one();
            ui.set_conv_running(false);
            toast(&ui, "Processing cancelled.");
        });
        let w = weak_ui.clone();
        let ctx2 = ctx.clone();
        ui.on_run_conversion(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let Some(ffmpeg) = ctx2.ffmpeg.lock().unwrap().clone() else {
                toast(&ui, "FFmpeg is not installed. Open Diagnostics.");
                return;
            };
            let input = ui.get_conv_input().to_string();
            if input.is_empty() {
                toast(&ui, "Choose an input file first.");
                return;
            }
            let inp = PathBuf::from(&input);
            if !inp.exists() {
                toast(&ui, "Input file does not exist.");
                return;
            }
            let mode = ui.get_conv_mode_index();
            let vcodec_idx = ui.get_conv_vcodec_index();
            let acodec_idx = ui.get_conv_acodec_index();
            let container_idx = ui.get_conv_container_index();
            let height_idx = ui.get_conv_height_index();
            let fps_idx = ui.get_conv_fps_index();
            let abr = ui.get_conv_audio_bitrate();
            let remove_audio = ui.get_conv_remove_audio();
            let out = ui.get_conv_output().to_string();

            let stem = inp
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let ext = if container_idx == 0 { "mp4" } else { "mkv" };
            let output = if out.is_empty() {
                inp.with_file_name(format!("{}_converted.{}", stem, ext))
            } else {
                PathBuf::from(out)
            };
            if let Err(e) = mediax_core::storage::filesystem::ensure_output_free(&output) {
                toast(&ui, &e.to_string());
                return;
            }
            ui.set_conv_running(true);
            ui.set_conv_progress(0.0);

            let ctx = ctx2.clone();
            let ffmpeg2 = ffmpeg.clone();
            let rt = ctx.rt.clone();
            rt.spawn(async move {
                let probe_bin = ffmpeg2
                    .binary
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .join(if cfg!(windows) {
                        "ffprobe.exe"
                    } else {
                        "ffprobe"
                    });
                let info = ffprobe::probe(&probe_bin, &inp).await;
                let Ok(info) = info else {
                    ui_set(ctx.ui.clone(), move |ui| {
                        ui.set_conv_running(false);
                        toast(
                            ui,
                            "FFprobe could not inspect this file — refusing to process it blindly.",
                        );
                    });
                    return;
                };
                let total_dur = info.duration_secs().unwrap_or(0.0);

                let args = if mode == 0 {
                    Ffmpeg::build_remux_args(
                        &inp,
                        &output,
                        if container_idx == 0 {
                            Container::Mp4
                        } else {
                            Container::Mkv
                        },
                    )
                } else {
                    let vcodec = match vcodec_idx {
                        0 => VideoCodec::H264,
                        1 => VideoCodec::H265,
                        2 => VideoCodec::Vp9,
                        _ => VideoCodec::Copy,
                    };
                    let acodec = match acodec_idx {
                        0 => FfAudioCodec::Aac,
                        1 => FfAudioCodec::Mp3,
                        2 => FfAudioCodec::Flac,
                        3 => FfAudioCodec::Opus,
                        4 => FfAudioCodec::Pcm,
                        _ => FfAudioCodec::Copy,
                    };
                    let height = match height_idx {
                        0 => None,
                        1 => Some(2160),
                        2 => Some(1440),
                        3 => Some(1080),
                        4 => Some(720),
                        5 => Some(480),
                        _ => Some(360),
                    };
                    let fps = match fps_idx {
                        0 => None,
                        1 => Some(60.0),
                        2 => Some(30.0),
                        _ => Some(24.0),
                    };
                    Ffmpeg::build_conversion_args(&ConversionJob {
                        input: inp.to_string_lossy().to_string(),
                        output: output.to_string_lossy().to_string(),
                        video_codec: Some(vcodec),
                        audio_codec: if remove_audio { None } else { Some(acodec) },
                        quality: Some(QualityPreset::High),
                        audio_bitrate: Some(abr.max(32) as u32),
                        target_height: height,
                        target_fps: fps,
                        remove_audio,
                    })
                };

                let mut cmd = tokio::process::Command::new(&ffmpeg2.binary);
                cmd.args(&args)
                    .arg("-progress")
                    .arg("-")
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped())
                    .kill_on_drop(true);
                mediax_core::platform::hide_console_tokio(&mut cmd);
                match cmd.spawn() {
                    Ok(mut child) => {
                        // Cancel support: watcher kills the process when the
                        // notify token fires; stdout drives progress.
                        let stdout = child.stdout.take();
                        let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
                        let cancel = ctx.conv_cancel.clone();
                        let kill_task = tokio::spawn(async move {
                            tokio::select! {
                                _ = cancel.notified() => {
                                    let _ = child.kill().await;
                                    let _ = child.wait().await;
                                    false
                                }
                                _ = done_rx => {
                                    let _ = child.wait().await;
                                    true
                                }
                            }
                        });
                        if let Some(stdout) = stdout {
                            let uiw = ctx.ui.clone();
                            let rt = ctx.rt.clone();
                            rt.spawn(async move {
                                use tokio::io::AsyncBufReadExt;
                                let mut lines = BufReader::new(stdout).lines();
                                while let Ok(Some(line)) = lines.next_line().await {
                                    if let Some(rest) = line.strip_prefix("out_time_ms=") {
                                        if let Ok(us) = rest.trim().parse::<f64>() {
                                            if total_dur > 0.0 {
                                                let pct = ((us / 1_000_000.0) / total_dur * 100.0)
                                                    .clamp(0.0, 100.0);
                                                ui_set(uiw.clone(), move |ui| {
                                                    ui.set_conv_progress(pct as f32)
                                                });
                                            }
                                        }
                                    }
                                }
                                let _ = done_tx.send(());
                            });
                        } else {
                            let _ = done_tx.send(());
                        }
                        let ok = kill_task.await.unwrap_or(false);
                        ui_set(ctx.ui.clone(), move |ui| {
                            ui.set_conv_running(false);
                            if ok {
                                ui.set_conv_progress(100.0);
                                toast(ui, &format!("Processing complete: {}", output.display()));
                                if ui.get_notifications() {
                                    notifier::notify(
                                        "Processing complete",
                                        &format!("Saved to {}", output.display()),
                                    );
                                }
                                let ctx = ui_ctx(ui);
                                sync_library_model(ui, &ctx);
                            } else {
                                toast(
                                    ui,
                                    "Processing cancelled or failed — see the app log for details.",
                                );
                            }
                        });
                    }
                    Err(e) => ui_set(ctx.ui.clone(), move |ui| {
                        ui.set_conv_running(false);
                        toast(ui, &format!("Could not start FFmpeg: {}", e));
                    }),
                }
            });
        });
    }

    // ---- library / history -------------------------------------------------------------
    {
        let w = weak_ui.clone();
        ui.on_refresh_library(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let ctx = ui_ctx(&ui);
            sync_library_model(&ui, &ctx);
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_hash_library_file(move |i| {
            let ui = w.upgrade().expect("ui handle dropped");
            let path = ui
                .get_library_files()
                .row_data(i as usize)
                .map(|r| r.path.to_string());
            let Some(p) = path else {
                return;
            };
            toast(&ui, "Computing SHA-256...");
            let ui_w = ctx2.ui.clone();
            let rt = ctx2.rt.clone();
            rt.spawn(async move {
                let p_buf = PathBuf::from(&p);
                let res = tokio::task::spawn_blocking(move || {
                    mediax_core::core::checksum::compute_sha256(&p_buf)
                })
                .await;
                match res {
                    Ok(Ok(hash)) => ui_set(ui_w, move |ui| {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(hash.clone());
                        }
                        toast(
                            ui,
                            &format!("SHA-256 copied: {}...", &hash[..16.min(hash.len())]),
                        );
                    }),
                    _ => ui_set(ui_w, |ui| {
                        toast(ui, "Failed to compute SHA-256.");
                    }),
                }
            });
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_check_library_duplicates(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let mut paths = Vec::new();
            let model = ui.get_library_files();
            for idx in 0..model.row_count() {
                if let Some(row) = model.row_data(idx) {
                    paths.push(PathBuf::from(row.path.to_string()));
                }
            }
            if paths.len() < 2 {
                toast(&ui, "No duplicate files found.");
                return;
            }
            toast(&ui, "Scanning library for duplicates (SHA-256)...");
            let ui_w = ctx2.ui.clone();
            let rt = ctx2.rt.clone();
            rt.spawn(async move {
                let res = tokio::task::spawn_blocking(move || {
                    mediax_core::core::checksum::find_duplicates(&paths)
                })
                .await;
                match res {
                    Ok(groups) if groups.is_empty() => ui_set(ui_w, |ui| {
                        toast(ui, "No duplicate files found.");
                    }),
                    Ok(groups) => {
                        let extra: usize = groups.iter().map(|g| g.len().saturating_sub(1)).sum();
                        let gcount = groups.len();
                        ui_set(ui_w, move |ui| {
                            toast(
                                ui,
                                &format!(
                                    "Found {} duplicate group(s) ({} extra file(s); nothing deleted).",
                                    gcount, extra
                                ),
                            );
                        });
                    }
                    Err(_) => ui_set(ui_w, |ui| {
                        toast(ui, "Duplicate scan failed.");
                    }),
                }
            });
        });
        let w = weak_ui.clone();
        ui.on_open_library_file(move |i| {
            let ui = w.upgrade().expect("ui handle dropped");
            let path = ui
                .get_library_files()
                .row_data(i as usize)
                .map(|r| r.path.to_string());
            if let Some(p) = path {
                play_file(&p);
            }
        });
    }
    {
        let w = weak_ui.clone();
        ui.on_refresh_history(move |query, kind| {
            let ui = w.upgrade().expect("ui handle dropped");
            ui.set_history_filter(kind);
            ui.set_history_search(query);
            let ctx = ui_ctx(&ui);
            sync_history_model(&ui, &ctx);
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_delete_history_entry(move |id| {
            let ui = w.upgrade().expect("ui handle dropped");
            let _ = ctx2.db.lock().unwrap().delete_history(id as i64);
            let ctx = ui_ctx(&ui);
            sync_history_model(&ui, &ctx);
            refresh_stats(&ui, &ctx);
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_clear_history_all(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let n = ctx2.db.lock().unwrap().clear_history().unwrap_or(0);
            let ctx = ui_ctx(&ui);
            sync_history_model(&ui, &ctx);
            refresh_stats(&ui, &ctx);
            toast(
                &ui,
                &format!("Deleted {} history entries (files kept on disk).", n),
            );
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_play_history_entry(move |id| {
            let ui = w.upgrade().expect("ui handle dropped");
            if let Some(e) = find_history(&ctx2, id as i64) {
                let dl_dir = ctx2.settings.lock().unwrap().download_dir.clone();
                match mediax_core::core::history::resolve_file(&e, &dl_dir) {
                    Some(path) => {
                        push_log(&ctx2, "INFO", "player", &format!("Playing: {}", path));
                        play_file(&path);
                    }
                    None => toast(&ui, "The file has been moved or deleted."),
                }
            }
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_open_history_location(move |id| {
            let ui = w.upgrade().expect("ui handle dropped");
            let entry = find_history(&ctx2, id as i64);
            if let Some(e) = entry {
                let dl_dir = ctx2.settings.lock().unwrap().download_dir.clone();
                match mediax_core::core::history::resolve_file(&e, &dl_dir) {
                    Some(path) => match std::path::Path::new(&path)
                        .parent()
                        .map(|p| p.to_path_buf())
                    {
                        Some(folder) => {
                            let _ = open::that(folder);
                        }
                        None => toast(&ui, "The file has been moved or deleted."),
                    },
                    None => toast(&ui, "The file has been moved or deleted."),
                }
            }
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_copy_history_url(move |id| {
            let ui = w.upgrade().expect("ui handle dropped");
            if let Some(e) = find_history(&ctx2, id as i64) {
                #[cfg(feature = "desktop")]
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(e.url);
                    toast(&ui, "URL copied to clipboard.");
                }
            }
        });
        let ctx2 = ctx.clone();
        ui.on_re_download_history(move |id| {
            if let Some(e) = find_history(&ctx2, id as i64) {
                let mut req = base_request(&ctx2, &e.url, &e.title);
                req.kind = if e.kind == "audio" {
                    DownloadKind::Audio
                } else {
                    DownloadKind::Video
                };
                req.format_selector = fs::best_video_audio(None);
                push_request(&ctx2, req, Priority::Normal, "Re-queued from history");
            }
        });
    }

    // ---- settings ------------------------------------------------------------------------
    {
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_save_settings(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            persist_settings_from_ui(&ui, &ctx2, true);
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_auto_save_settings(move || {
            if let Some(ui) = w.upgrade() {
                persist_settings_from_ui(&ui, &ctx2, false);
            }
        });
        {
            let w = weak_ui.clone();
            ui.on_preview_folders(move || {
                if let Some(ui) = w.upgrade() {
                    sync_folder_preview_from_ui(&ui);
                }
            });
        }
        {
            let w = weak_ui.clone();
            ui.on_copy_bridge_token(move || {
                if let Some(ui) = w.upgrade() {
                    let token = ui.get_bridge_token().to_string();
                    #[cfg(feature = "desktop")]
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(token);
                        toast(&ui, "Browser bridge token copied.");
                        return;
                    }
                    toast(&ui, "Clipboard unavailable — copy token manually.");
                }
            });
        }
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_choose_download_dir(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let ctx = &ctx2;
            if let Some(p) = rfd::FileDialog::new().pick_folder() {
                let mut s = ctx.settings.lock().unwrap();
                s.download_dir = p.to_string_lossy().to_string();
                let dir = s.download_dir.clone();
                drop(s);
                mediax_core::core::settings::save(
                    &ctx.db.lock().unwrap(),
                    &ctx.settings.lock().unwrap(),
                )
                .ok();
                ui.set_download_dir(dir.into());
                let ctx = ui_ctx(&ui);
                sync_library_model(&ui, &ctx);
            }
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_apply_theme(move |dark| {
            let ui = w.upgrade().expect("ui handle dropped");
            let ctx = &ctx2;
            ui.global::<Theme>().set_dark(dark);
            ctx.settings.lock().unwrap().dark_theme = dark;
            mediax_core::core::settings::save(
                &ctx.db.lock().unwrap(),
                &ctx.settings.lock().unwrap(),
            )
            .ok();
        });
    }

    // ---- advanced --------------------------------------------------------------------------
    {
        let w = weak_ui.clone();
        ui.on_preview_command(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let mut req = DownloadRequest {
                format_selector: fs::best_video_audio(Some(1080)),
                output_template: ui.get_output_template().to_string(),
                ..Default::default()
            };
            if ui.get_use_archive() {
                req.extra_args.push("--download-archive".into());
                req.extra_args.push("<data-dir>/archive".into());
            }
            let rl = ui.get_rate_limit().to_string();
            req.rate_limit = if rl.is_empty() { None } else { Some(rl) };
            req.concurrent_fragments = Some(ui.get_fragment_concurrency().max(1) as u32);
            req.retries = Some(ui.get_auto_retries().max(0) as u32);
            req.socket_timeout = Some(ui.get_socket_timeout().max(5) as u64);
            let ex = ui.get_extractor_args().to_string();
            if !ex.is_empty() {
                req.extra_args.push("--extractor-args".into());
                req.extra_args.push(ex);
            }
            let custom = ui.get_custom_args().to_string();
            for part in custom.split_whitespace() {
                if validate_custom_arg(part) {
                    req.extra_args.push(part.to_string());
                }
            }
            if ui.get_write_desc() {
                req.extra_args.push("--write-description".into());
            }
            if ui.get_write_comments() {
                req.extra_args.push("--write-comments".into());
            }
            if ui.get_no_overwrite() {
                req.extra_args.push("--no-overwrites".into());
            }
            let preview = format!("yt-dlp {}", YtDlp::build_download_args(&req).join(" "));
            ui.set_command_preview(preview.into());
        });
    }

    // ---- diagnostics -------------------------------------------------------------------------
    {
        let w = weak_ui.clone();
        ui.on_check_dependencies(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let ctx = ui_ctx(&ui);
            trigger_dep_check(&ctx, false);
        });
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_update_engines(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            if ui.get_deps_busy() {
                return;
            }
            ui.set_deps_busy(true);
            let ctx = ctx2.clone();
            let rt = ctx.rt.clone();
            rt.spawn(async move {
                let mut done: Vec<String> = Vec::new();
                let mut errs: Vec<String> = Vec::new();

                // 1. yt-dlp (official release + SHA-256)
                ui_set(ctx.ui.clone(), |ui| {
                    ui.set_setup_status("Updating 1/3: yt-dlp (SHA-256 verified)...".into());
                });
                match update_ytdlp(&ctx).await {
                    Ok(v) => done.push(format!("yt-dlp {}", v)),
                    Err(e) => errs.push(format!("yt-dlp: {}", e)),
                }

                // 2. FFmpeg + FFprobe pair (official GyanD build + SHA-256)
                ui_set(ctx.ui.clone(), |ui| {
                    ui.set_setup_status(
                        "Updating 2/3: FFmpeg + FFprobe (SHA-256 verified)...".into(),
                    );
                });
                match install_ffmpeg_engines(&ctx).await {
                    Ok(()) => done.push("FFmpeg/FFprobe".into()),
                    Err(e) => errs.push(format!("FFmpeg: {}", e)),
                }

                // 3. Deno JS runtime (official release for YouTube JS solver)
                ui_set(ctx.ui.clone(), |ui| {
                    ui.set_setup_status("Updating 3/3: Deno JS runtime (for YouTube)...".into());
                });
                let dir = ctx.data_dir.join("bin");
                let ui_p = ctx.ui.clone();
                let progress = move |msg: &str| {
                    let msg = msg.to_string();
                    let ui_p = ui_p.clone();
                    ui_set(ui_p, move |ui| ui.set_setup_status(msg.clone().into()));
                };
                match dep_update::install_deno(&dir, &progress).await {
                    Ok(_) => done.push("Deno".into()),
                    Err(e) => errs.push(format!("Deno: {}", e)),
                }

                let summary = if errs.is_empty() {
                    format!("Updated all engines: {}", done.join(", "))
                } else if done.is_empty() {
                    format!("Engine update failed: {}", errs.join(" | "))
                } else {
                    format!(
                        "Updated: {} (failed: {})",
                        done.join(", "),
                        errs.join(" | ")
                    )
                };

                ui_set(ctx.ui.clone(), move |ui| {
                    ui.set_setup_status("".into());
                    ui.set_deps_busy(false);
                    toast(ui, &summary);
                    let ctx = ui_ctx(ui);
                    trigger_dep_check(&ctx, false);
                });
            });
        });
        let ctx2 = ctx.clone();
        ui.on_open_logs(move || {
            let _ = open::that(ctx2.data_dir.join("logs"));
        });
        ui.on_open_link(move |url| {
            let url = url.as_str();
            // Only ever hand https links (project credits / licenses) to the OS.
            if url.starts_with("https://") {
                let _ = open::that(url);
            }
        });
        let w = weak_ui.clone();
        let ctx2 = ctx.clone();
        ui.on_check_app_update(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let include_pre = ui.get_app_include_prerelease();
            ui.set_app_update_busy(true);
            ui.set_app_update_status("Checking GitHub Releases...".into());
            ui.set_app_update_url("".into());
            let ui_weak = ctx2.ui.clone();
            ctx2.rt.spawn(async move {
                let res =
                    tokio::task::spawn_blocking(move || fetch_latest_app_release(include_pre))
                        .await;
                let msg = match res {
                    Ok(Ok(Some((tag, pre, html_url, notes)))) => {
                        let kind = if pre { "pre-release" } else { "stable" };
                        (
                            format!(
                                "Update available: {} ({}) — current: v{}",
                                tag,
                                kind,
                                env!("MEDIAX_VERSION")
                            ),
                            html_url,
                            notes,
                        )
                    }
                    Ok(Ok(None)) => (
                        format!(
                            "Up to date: v{} ({})",
                            env!("MEDIAX_VERSION"),
                            env!("MEDIAX_CHANNEL")
                        ),
                        String::new(),
                        String::new(),
                    ),
                    Ok(Err(e)) => (
                        format!("Update check failed: {}", e),
                        String::new(),
                        String::new(),
                    ),
                    Err(e) => (
                        format!("Update check failed: {}", e),
                        String::new(),
                        String::new(),
                    ),
                };
                ui_set(ui_weak, move |ui| {
                    ui.set_app_update_busy(false);
                    ui.set_app_update_status(msg.0.into());
                    ui.set_app_update_url(msg.1.into());
                    ui.set_app_update_notes(msg.2.into());
                });
            });
        });

        // Standalone local video/audio player via VLC (or system default player).
        let w = weak_ui.clone();
        ui.on_play_local_file(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            if let Some(p) = rfd::FileDialog::new()
                .add_filter(
                    "Media",
                    &[
                        "mp4", "mkv", "webm", "mov", "avi", "m4v", "mp3", "m4a", "flac", "wav",
                        "ogg", "opus",
                    ],
                )
                .pick_file()
            {
                play_file(&p.to_string_lossy());
                toast(&ui, "Opening file in media player...");
            }
        });

        // Silent background update check on startup (shows banner only if newer exists).
        let ui_weak = ctx.ui.clone();
        let include_pre = env!("MEDIAX_CHANNEL") != "stable";
        ctx.rt.spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(4)).await;
            if let Ok(Ok(Some((tag, pre, html_url, notes)))) =
                tokio::task::spawn_blocking(move || fetch_latest_app_release(include_pre)).await
            {
                let kind = if pre { "pre-release" } else { "stable" };
                ui_set(ui_weak, move |ui| {
                    ui.set_app_update_status(
                        format!(
                            "Update available: {} ({}) — current: v{}",
                            tag,
                            kind,
                            env!("MEDIAX_VERSION")
                        )
                        .into(),
                    );
                    ui.set_app_update_url(html_url.into());
                    ui.set_app_update_notes(notes.into());
                });
            }
        });
    }

    // ---- in-app player -----------------------------------------------------------------------
    {
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_watch_video(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let Some(info) = ctx2.metadata.lock().unwrap().clone() else {
                toast(&ui, "Fetch metadata first, then press Watch.");
                return;
            };
            let page_url = player::playable_url(
                &info.id,
                info.webpage_url.as_deref().unwrap_or(""),
                info.extractor_key.as_deref().unwrap_or(""),
            );
            let source_url = info
                .webpage_url
                .clone()
                .filter(|u| !u.is_empty())
                .unwrap_or_else(|| page_url.clone());
            if page_url.is_empty() && source_url.is_empty() {
                toast(&ui, "No playable URL for this item.");
                return;
            }
            let title = info.title.clone();
            let engine = ctx2.ytdlp.lock().unwrap().clone();
            let ctx3 = ctx2.clone();
            ui.set_busy(false);
            toast(&ui, "Preparing preview...");
            ctx2.rt.spawn(async move {
                // Prefer a direct stream URL: a native HTML5 <video> plays
                // even where site embeds are restricted (YouTube 150/153)
                // and handles live HLS through hls.js.
                let stream_url = match &engine {
                    Some(e) => match e.stream_url(&source_url).await {
                        Ok(u) => Some(u),
                        Err(e) => {
                            tracing::warn!(error = %e, "stream URL resolve failed; using page preview");
                            None
                        }
                    },
                    None => None,
                };
                if let Some(ref direct) = stream_url {
                    if try_launch_mpv(direct, &ctx3.engine_dirs()) {
                        ui_set(ctx3.ui.clone(), |ui| {
                            toast(ui, "Opened stream in MPV (JSON IPC enabled).");
                        });
                        return;
                    }
                }
                let req = player::PlayRequest {
                    title,
                    page_url,
                    stream_url,
                };
                // Opening the embedded player blocks until the window event
                // loop starts (up to ~20 s on a cold WebView2 start), so keep
                // it off the async worker threads.
                let launched = tokio::task::spawn_blocking(move || player::open(req)).await;
                let launched = match launched {
                    Ok(result) => result,
                    Err(e) => Err(mediax_core::error::MediaxError::Other(format!(
                        "player task failed: {}",
                        e
                    ))),
                };
                match launched {
                    Ok(player::PlayerLaunch::Vlc) => {
                        ui_set(ctx3.ui.clone(), |ui| {
                            toast(ui, "Opening in VLC player with full controls.")
                        });
                    }
                    Ok(player::PlayerLaunch::Embedded) => {}
                    Ok(player::PlayerLaunch::Browser) => {
                        ui_set(ctx3.ui.clone(), |ui| {
                            toast(
                                ui,
                                "Opened watch page in your default browser.",
                            )
                        });
                    }
                    Err(e) => {
                        ui_set(ctx3.ui.clone(), move |ui| {
                            toast(ui, &format!("Preview failed: {}", e))
                        });
                    }
                }
            });
        });
    }

    // ---- explicit browser hand-off ------------------------------------------------------------
    {
        let ctx2 = ctx.clone();
        let w = weak_ui.clone();
        ui.on_open_in_browser(move || {
            let ui = w.upgrade().expect("ui handle dropped");
            let Some(info) = ctx2.metadata.lock().unwrap().clone() else {
                toast(&ui, "Fetch metadata first, then open the page.");
                return;
            };
            let page = info
                .webpage_url
                .clone()
                .filter(|u| !u.is_empty())
                .unwrap_or_else(|| {
                    player::playable_url(
                        &info.id,
                        info.webpage_url.as_deref().unwrap_or(""),
                        info.extractor_key.as_deref().unwrap_or(""),
                    )
                });
            if page.is_empty() {
                toast(&ui, "No page URL for this item.");
                return;
            }
            match open::that(&page) {
                Ok(_) => toast(&ui, "Opened in your default browser."),
                Err(e) => toast(&ui, &format!("Could not open browser: {}", e)),
            }
        });
    }

    // ---- clipboard use -----------------------------------------------------------------------
    let w = weak_ui.clone();
    ui.on_use_clipboard_url(move || {
        let ui = w.upgrade().expect("ui handle dropped");
        let url = ui.get_clipboard_url().to_string();
        ui.set_new_url_text(url.into());
        ui.set_current_page(1);
    });

    // ---- social media / platform detector & live yt-dlp extractor list -----
    {
        let w = weak_ui.clone();
        ui.on_social_inspect(move |raw_url| {
            let Some(ui) = w.upgrade() else { return };
            let url = raw_url.trim().to_string();
            if url.is_empty() {
                ui.set_social_platform("".into());
                ui.set_social_kind("".into());
                ui.set_social_note("".into());
                return;
            }
            let platform = mediax_core::core::platform_detector::detect_platform(&url);
            let kind = mediax_core::core::platform_detector::classify_url(&url);
            ui.set_social_platform(platform.label().into());
            ui.set_social_kind(kind.label().into());
            ui.set_social_note(platform.support_note().into());
        });
    }
    {
        let w = weak_ui.clone();
        ui.on_social_open_in_new(move |raw_url| {
            let Some(ui) = w.upgrade() else { return };
            let url = raw_url.trim().to_string();
            if !url.is_empty() {
                ui.set_new_url_text(url.into());
                ui.set_current_page(1);
            }
        });
    }
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_filter_extractors(move |query| {
            let Some(ui) = w.upgrade() else { return };
            let list = ctx.extractors.lock().unwrap();
            let q = query.trim().to_lowercase();
            let rows: Vec<ExtractorRowData> = list
                .iter()
                .filter(|e| q.is_empty() || e.name.to_lowercase().contains(&q))
                .take(400)
                .map(|e| ExtractorRowData {
                    name: e.name.clone().into(),
                    note: e.note.clone().into(),
                })
                .collect();
            ui.set_extractors(ModelRc::new(VecModel::from(rows)));
        });
    }
    {
        let ctx = ctx.clone();
        ui.on_load_extractors(move || {
            let ctx = ctx.clone();
            ui_set(ctx.ui.clone(), |ui| ui.set_extractors_busy(true));
            let rt = ctx.rt.clone();
            rt.spawn(async move {
                let ytdlp = ctx
                    .ytdlp
                    .lock()
                    .unwrap()
                    .clone()
                    .or_else(|| YtDlp::detect(&ctx.engine_dirs()).ok());
                let Some(ytdlp) = ytdlp else {
                    ui_set(ctx.ui.clone(), |ui| {
                        ui.set_extractors_busy(false);
                        toast(ui, "yt-dlp not found. Open Diagnostics to install/repair.");
                    });
                    return;
                };
                let args = vec!["--list-extractors".to_string()];
                match ytdlp.run_text(&args).await {
                    Ok(out) => {
                        let parsed =
                            mediax_core::core::platform_detector::parse_extractor_list(&out);
                        let total = parsed.len() as i32;
                        *ctx.extractors.lock().unwrap() = parsed.clone();
                        ui_set(ctx.ui.clone(), move |ui| {
                            let q = ui.get_extractor_search().trim().to_lowercase();
                            let rows: Vec<ExtractorRowData> = parsed
                                .iter()
                                .filter(|e| q.is_empty() || e.name.to_lowercase().contains(&q))
                                .take(400)
                                .map(|e| ExtractorRowData {
                                    name: e.name.clone().into(),
                                    note: e.note.clone().into(),
                                })
                                .collect();
                            ui.set_extractor_count(total);
                            ui.set_extractors(ModelRc::new(VecModel::from(rows)));
                            ui.set_extractors_busy(false);
                            toast(ui, &format!("Loaded {} yt-dlp extractors", total));
                        });
                    }
                    Err(e) => {
                        ui_set(ctx.ui.clone(), move |ui| {
                            ui.set_extractors_busy(false);
                            toast(ui, &format!("Failed to list extractors: {}", e));
                        });
                    }
                }
            });
        });
    }

    // ---- direct image URL downloader (SSRF + magic-byte verified) ----------
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_image_choose_dir(move || {
            let current = ctx.image_dir.lock().unwrap().clone();
            let picked = rfd::FileDialog::new().set_directory(current).pick_folder();
            if let Some(dir) = picked {
                let s = dir.to_string_lossy().to_string();
                *ctx.image_dir.lock().unwrap() = dir;
                if let Some(ui) = w.upgrade() {
                    ui.set_image_dir(s.into());
                }
            }
        });
    }
    {
        let ctx = ctx.clone();
        ui.on_download_image(move |raw_url, custom_name| {
            let ctx = ctx.clone();
            let url = raw_url.trim().to_string();
            let custom = custom_name.trim().to_string();
            if let Err(e) = mediax_core::core::image_downloader::validate_image_url(&url) {
                ui_set(ctx.ui.clone(), move |ui| {
                    ui.set_image_status(format!("Blocked / invalid URL: {}", e).into());
                });
                return;
            }
            ui_set(ctx.ui.clone(), |ui| {
                ui.set_image_busy(true);
                ui.set_image_status("Downloading and verifying image bytes...".into());
                ui.set_image_info("".into());
            });
            let rt = ctx.rt.clone();
            rt.spawn(async move {
                let dir = organized_dir_for(&ctx, &url, None, None, None, MediaCategory::Images);
                if let Err(e) = std::fs::create_dir_all(&dir) {
                    ui_set(ctx.ui.clone(), move |ui| {
                        ui.set_image_busy(false);
                        ui.set_image_status(format!("Cannot create output folder: {}", e).into());
                    });
                    return;
                }
                let tmp = dir.join(format!(".mediax-img-{}.tmp", std::process::id()));
                let mut cmd = tokio::process::Command::new("curl");
                cmd.args([
                    "-sSL",
                    "--fail",
                    "--max-filesize",
                    &mediax_core::core::image_downloader::MAX_IMAGE_BYTES.to_string(),
                    "--max-time",
                    "30",
                    "-o",
                    &tmp.to_string_lossy(),
                    "--",
                    &url,
                ])
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::piped());
                mediax_core::platform::hide_console_tokio(&mut cmd);
                let out = cmd.output().await;
                let ok = match out {
                    Ok(o) if o.status.success() => true,
                    Ok(o) => {
                        let msg = String::from_utf8_lossy(&o.stderr).trim().to_string();
                        let _ = std::fs::remove_file(&tmp);
                        ui_set(ctx.ui.clone(), move |ui| {
                            ui.set_image_busy(false);
                            ui.set_image_status(
                                format!(
                                    "Download failed: {}",
                                    if msg.is_empty() { "HTTP error or size limit exceeded" } else { &msg }
                                )
                                .into(),
                            );
                        });
                        false
                    }
                    Err(e) => {
                        let _ = std::fs::remove_file(&tmp);
                        ui_set(ctx.ui.clone(), move |ui| {
                            ui.set_image_busy(false);
                            ui.set_image_status(format!("curl failed: {}", e).into());
                        });
                        false
                    }
                };
                if !ok {
                    return;
                }
                let bytes = match std::fs::read(&tmp) {
                    Ok(b) => b,
                    Err(e) => {
                        let _ = std::fs::remove_file(&tmp);
                        ui_set(ctx.ui.clone(), move |ui| {
                            ui.set_image_busy(false);
                            ui.set_image_status(format!("Read error: {}", e).into());
                        });
                        return;
                    }
                };
                let _ = std::fs::remove_file(&tmp);
                if (bytes.len() as u64) > mediax_core::core::image_downloader::MAX_IMAGE_BYTES {
                    ui_set(ctx.ui.clone(), |ui| {
                        ui.set_image_busy(false);
                        ui.set_image_status("Rejected: image exceeds 50 MiB limit.".into());
                    });
                    return;
                }
                let Some(fmt) = mediax_core::core::image_downloader::detect_image_format(&bytes)
                else {
                    ui_set(ctx.ui.clone(), |ui| {
                        ui.set_image_busy(false);
                        ui.set_image_status(
                            "Rejected: response is not a supported image (JPEG, PNG, WebP, GIF, AVIF)."
                                .into(),
                        );
                    });
                    return;
                };
                let derived_stem = if !custom.is_empty() {
                    custom
                } else {
                    url.split(['?', '#'])
                        .next()
                        .unwrap_or(&url)
                        .rsplit('/')
                        .next()
                        .unwrap_or("image")
                        .split('.')
                        .next()
                        .unwrap_or("image")
                        .to_string()
                };
                let dest = mediax_core::core::image_downloader::unique_output_path(
                    &dir,
                    &derived_stem,
                    fmt.ext(),
                );
                if let Err(e) = std::fs::write(&dest, &bytes) {
                    ui_set(ctx.ui.clone(), move |ui| {
                        ui.set_image_busy(false);
                        ui.set_image_status(format!("Write failed: {}", e).into());
                    });
                    return;
                }
                let size_str = mediax_core::models::video::human_size(bytes.len() as u64);
                let info_str = format!("{} · {}", fmt.label(), size_str);
                let saved_str = dest.to_string_lossy().to_string();
                let preview_px = load_thumbnail_rgba(&dest);
                ui_set(ctx.ui.clone(), move |ui| {
                    if let Some((px, w, h)) = preview_px {
                        let buf = slint::SharedPixelBuffer::clone_from_slice(&px, w, h);
                        ui.set_image_preview(slint::Image::from_rgba8(buf));
                        ui.set_has_image_preview(true);
                    } else {
                        ui.set_has_image_preview(false);
                    }
                    ui.set_image_info(info_str.into());
                    ui.set_image_status(format!("Saved: {}", saved_str).into());
                    ui.set_image_busy(false);
                    toast(ui, "Image downloaded and verified");
                });
            });
        });
    }

    // ---- live streams detection & recording -------------------------------
    {
        let ctx = ctx.clone();
        ui.on_live_check(move |raw_url| {
            let ctx = ctx.clone();
            let url = raw_url.trim().to_string();
            if let Err(e) = validate_url(&url) {
                ui_set(ctx.ui.clone(), move |ui| {
                    ui.set_live_message(format!("Invalid URL: {}", e).into());
                });
                return;
            }
            if looks_like_playlist(&url) {
                ui_set(ctx.ui.clone(), |ui| {
                    ui.set_live_status("".into());
                    ui.set_live_message(
                        "This is a playlist URL — use Playlists page. Live Streams expects a single stream URL."
                            .into(),
                    );
                });
                return;
            }
            ui_set(ctx.ui.clone(), |ui| {
                ui.set_live_busy(true);
                ui.set_live_status("".into());
                ui.set_live_message("Checking live stream status via yt-dlp...".into());
            });
            let rt = ctx.rt.clone();
            rt.spawn(async move {
                let ytdlp = ctx
                    .ytdlp
                    .lock()
                    .unwrap()
                    .clone()
                    .or_else(|| YtDlp::detect(&ctx.engine_dirs()).ok());
                let Some(ytdlp) = ytdlp else {
                    ui_set(ctx.ui.clone(), |ui| {
                        ui.set_live_busy(false);
                        ui.set_live_message(
                            "yt-dlp not found. Open Diagnostics to install/repair.".into(),
                        );
                    });
                    return;
                };
                let args = vec![
                    "--dump-single-json".to_string(),
                    "--no-playlist".to_string(),
                    "--no-warnings".to_string(),
                    "--".to_string(),
                    url.clone(),
                ];
                match ytdlp.run_text(&args).await {
                    Ok(raw) => {
                        let parsed: serde_json::Value =
                            serde_json::from_str(&raw).unwrap_or_default();
                        let is_live = parsed.get("is_live").and_then(|v| v.as_bool());
                        let live_status = parsed.get("live_status").and_then(|v| v.as_str());
                        let status = mediax_core::core::live_stream::classify_live_status(
                            is_live,
                            live_status,
                        );
                        let title = parsed
                            .get("title")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let channel = parsed
                            .get("channel")
                            .or_else(|| parsed.get("uploader"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string();
                        let thumb_url = parsed
                            .get("thumbnail")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.trim().is_empty())
                            .map(|s| s.to_string())
                            .or_else(|| {
                                let id = parsed.get("id").and_then(|v| v.as_str()).unwrap_or("");
                                if id.len() == 11 {
                                    Some(format!("https://i.ytimg.com/vi/{}/hqdefault.jpg", id))
                                } else {
                                    None
                                }
                            })
                            .unwrap_or_default();
                        let thumb_px = if !thumb_url.is_empty() {
                            let _ = std::fs::create_dir_all(&ctx.thumb_dir);
                            let dest = ctx
                                .thumb_dir
                                .join(format!("live_{}.jpg", hash_name(&thumb_url)));
                            match dep_update::download_file(&thumb_url, &dest).await {
                                Ok(_) => load_thumbnail_rgba(&dest),
                                Err(_) => None,
                            }
                        } else {
                            None
                        };
                        let status_label = status.label().to_string();
                        let msg = format!(
                            "Status: {}. No fabricated % or ETA is shown for live recordings.",
                            status_label
                        );
                        ui_set(ctx.ui.clone(), move |ui| {
                            if let Some((px, w, h)) = thumb_px {
                                let buf = slint::SharedPixelBuffer::clone_from_slice(&px, w, h);
                                ui.set_live_thumb(slint::Image::from_rgba8(buf));
                                ui.set_live_has_thumb(true);
                            } else {
                                ui.set_live_has_thumb(false);
                            }
                            ui.set_live_status(status_label.into());
                            ui.set_live_title(title.into());
                            ui.set_live_channel(channel.into());
                            ui.set_live_message(msg.into());
                            ui.set_live_busy(false);
                        });
                    }
                    Err(e) => {
                        let first_line = e
                            .to_string()
                            .lines()
                            .find(|l| !l.trim().is_empty())
                            .unwrap_or("unknown error")
                            .trim()
                            .chars()
                            .take(160)
                            .collect::<String>();
                        ui_set(ctx.ui.clone(), move |ui| {
                            ui.set_live_busy(false);
                            ui.set_live_status("Unknown".into());
                            ui.set_live_message(format!("Status check failed: {}", first_line).into());
                        });
                    }
                }
            });
        });
    }
    {
        let ctx = ctx.clone();
        ui.on_live_start(move |raw_url, audio_only, qual_idx, container_idx| {
            let ctx = ctx.clone();
            let url = raw_url.trim().to_string();
            if let Err(e) = validate_url(&url) {
                ui_set(ctx.ui.clone(), move |ui| {
                    ui.set_live_message(format!("Invalid URL: {}", e).into());
                });
                return;
            }
            if looks_like_playlist(&url) {
                ui_set(ctx.ui.clone(), |ui| {
                    ui.set_live_message(
                        "This is a playlist URL — use Playlists page instead of Live Streams."
                            .into(),
                    );
                });
                return;
            }
            let max_height = match qual_idx {
                1 => Some(1080),
                2 => Some(720),
                3 => Some(480),
                _ => None,
            };
            let container = match container_idx {
                1 => "mkv",
                2 => "ts",
                _ => "mp4",
            };
            let dir = organized_dir_for(&ctx, &url, None, None, None, MediaCategory::Live);
            let out_tmpl = dir
                .join("%(title)s [live].%(ext)s")
                .to_string_lossy()
                .to_string();
            let cancel = ctx.live_cancel.clone();
            ui_set(ctx.ui.clone(), |ui| {
                ui.set_live_recording(true);
                ui.set_live_message(
                    "Recording started (MPEG-TS stream)... click Stop recording to end.".into(),
                );
            });
            let rt = ctx.rt.clone();
            rt.spawn(async move {
                let ytdlp = ctx
                    .ytdlp
                    .lock()
                    .unwrap()
                    .clone()
                    .or_else(|| YtDlp::detect(&ctx.engine_dirs()).ok());
                let Some(ytdlp) = ytdlp else {
                    ui_set(ctx.ui.clone(), |ui| {
                        ui.set_live_recording(false);
                        ui.set_live_message(
                            "yt-dlp not found. Open Diagnostics to install/repair.".into(),
                        );
                    });
                    return;
                };
                let args = mediax_core::core::live_stream::live_record_args(
                    &url, &out_tmpl, audio_only, max_height, container,
                );
                let mut cmd = tokio::process::Command::new(&ytdlp.binary);
                cmd.args(&args)
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::piped())
                    .kill_on_drop(true);
                mediax_core::platform::hide_console_tokio(&mut cmd);
                let mut child = match cmd.spawn() {
                    Ok(c) => c,
                    Err(e) => {
                        ui_set(ctx.ui.clone(), move |ui| {
                            ui.set_live_recording(false);
                            ui.set_live_message(format!("Failed to start recording: {}", e).into());
                        });
                        return;
                    }
                };
                tokio::select! {
                    status = child.wait() => {
                        let msg = match status {
                            Ok(s) if s.success() => "Recording finished cleanly.".to_string(),
                            Ok(s) => format!("Recording exited with status {}.", s),
                            Err(e) => format!("Recording error: {}", e),
                        };
                        ui_set(ctx.ui.clone(), move |ui| {
                            ui.set_live_recording(false);
                            ui.set_live_message(msg.into());
                            toast(ui, "Live recording stopped");
                        });
                    }
                    _ = cancel.notified() => {
                        let _ = child.kill().await;
                        ui_set(ctx.ui.clone(), |ui| {
                            ui.set_live_recording(false);
                            ui.set_live_message("Recording stopped by user.".into());
                            toast(ui, "Live recording stopped");
                        });
                    }
                }
            });
        });
    }
    {
        let ctx = ctx.clone();
        ui.on_live_stop(move || {
            ctx.live_cancel.notify_waiters();
            push_log(&ctx, "INFO", "live", "Stop requested by user.");
        });
    }

    // ---- terminal & logs (live errors, export & safe shell-free console) ---
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_term_set_filter(move |lvl| {
            let Some(ui) = w.upgrade() else { return };
            ui.set_term_filter_level(lvl);
            sync_terminal_model(&ui, &ctx);
        });
    }
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_term_refresh(move || {
            let Some(ui) = w.upgrade() else { return };
            sync_terminal_model(&ui, &ctx);
        });
    }
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_term_copy(move || {
            let Some(ui) = w.upgrade() else { return };
            let text = format_logs_report(&filtered_log_entries(&ui, &ctx));
            if let Ok(mut cb) = arboard::Clipboard::new() {
                if cb.set_text(text).is_ok() {
                    toast(&ui, "Logs copied to clipboard (ready to paste in issue).");
                }
            }
        });
    }
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_term_export(move || {
            let Some(ui) = w.upgrade() else { return };
            let text = format_logs_report(&filtered_log_entries(&ui, &ctx));
            let file_name = format!("mediax-logs-{}.txt", APP_VERSION);
            if let Some(dest) = rfd::FileDialog::new().set_file_name(&file_name).save_file() {
                match std::fs::write(&dest, text) {
                    Ok(_) => toast(&ui, &format!("Saved logs: {}", dest.display())),
                    Err(e) => toast(&ui, &format!("Export failed: {}", e)),
                }
            }
        });
    }
    {
        let ctx = ctx.clone();
        let w = weak_ui.clone();
        ui.on_term_clear(move || {
            ctx.logs.lock().unwrap().clear();
            if let Some(ui) = w.upgrade() {
                sync_terminal_model(&ui, &ctx);
                toast(&ui, "In-app log view cleared (disk app.log preserved).");
            }
        });
    }
    {
        let ctx = ctx.clone();
        ui.on_term_run_cmd(move |raw| {
            let ctx = ctx.clone();
            let line = raw.trim().to_string();
            if line.is_empty() {
                return;
            }
            // Reject shell chaining characters — console is strictly shell-free.
            if line.contains(';') || line.contains('|') || line.contains('`') || line.contains('$')
            {
                push_log(
                    &ctx,
                    "ERROR",
                    "console",
                    "Blocked: shell metacharacters (; | ` $) are not allowed in safe console.",
                );
                return;
            }
            let parts: Vec<String> = line.split_whitespace().map(|s| s.to_string()).collect();
            let Some(head) = parts.first().map(|s| s.to_lowercase()) else {
                return;
            };
            push_log(&ctx, "CMD", "console", &format!("> {}", line));
            if head == "mediax" {
                let info = format!(
                    "version={} channel={} commit={} os={} arch={} data_dir={} mpv={} vlc={}",
                    APP_VERSION,
                    env!("MEDIAX_CHANNEL"),
                    env!("MEDIAX_GIT_SHA"),
                    std::env::consts::OS,
                    std::env::consts::ARCH,
                    ctx.data_dir.display(),
                    mediax_core::engines::mpv::find_mpv(&ctx.engine_dirs())
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_else(|| "not found".into()),
                    mediax_core::platform::find_vlc()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_else(|| "not found".into())
                );
                push_log(&ctx, "INFO", "mediax", &info);
                return;
            }
            if !matches!(head.as_str(), "yt-dlp" | "ffmpeg" | "ffprobe") {
                push_log(
                    &ctx,
                    "WARN",
                    "console",
                    "Allowed commands: mediax info | yt-dlp <args> | ffmpeg <args> | ffprobe <args>",
                );
                return;
            }
            let args: Vec<String> = parts[1..].to_vec();
            ui_set(ctx.ui.clone(), |ui| ui.set_term_cmd_busy(true));
            let rt = ctx.rt.clone();
            rt.spawn(async move {
                let bin = match head.as_str() {
                    "yt-dlp" => ctx
                        .ytdlp
                        .lock()
                        .unwrap()
                        .clone()
                        .or_else(|| YtDlp::detect(&ctx.engine_dirs()).ok())
                        .map(|e| e.binary),
                    "ffmpeg" => ctx
                        .ffmpeg
                        .lock()
                        .unwrap()
                        .clone()
                        .or_else(|| Ffmpeg::detect(&ctx.engine_dirs()).ok())
                        .map(|e| e.binary),
                    _ => Ffmpeg::detect(&ctx.engine_dirs()).ok().and_then(|e| {
                        let p = e.binary.parent()?.join(if cfg!(windows) {
                            "ffprobe.exe"
                        } else {
                            "ffprobe"
                        });
                        if p.is_file() {
                            Some(p)
                        } else {
                            None
                        }
                    }),
                };
                let Some(bin) = bin else {
                    push_log(
                        &ctx,
                        "ERROR",
                        &head,
                        &format!("{} binary not found. Open Diagnostics.", head),
                    );
                    ui_set(ctx.ui.clone(), |ui| ui.set_term_cmd_busy(false));
                    return;
                };
                let mut cmd = tokio::process::Command::new(&bin);
                cmd.args(&args)
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped());
                mediax_core::platform::hide_console_tokio(&mut cmd);
                match cmd.output().await {
                    Ok(out) => {
                        let stdout = String::from_utf8_lossy(&out.stdout);
                        let stderr = String::from_utf8_lossy(&out.stderr);
                        for (count, l) in
                            stdout.lines().filter(|s| !s.trim().is_empty()).enumerate()
                        {
                            if count >= 80 {
                                push_log(
                                    &ctx,
                                    "INFO",
                                    &head,
                                    "... (truncated at 80 lines; use Export/app.log for full output)",
                                );
                                break;
                            }
                            push_log(&ctx, "INFO", &head, l);
                        }
                        for l in stderr.lines().filter(|s| !s.trim().is_empty()).take(40) {
                            let lvl = if out.status.success() { "WARN" } else { "ERROR" };
                            push_log(&ctx, lvl, &head, l);
                        }
                        if !out.status.success() {
                            push_log(
                                &ctx,
                                "ERROR",
                                &head,
                                &format!("Exited with status {}", out.status),
                            );
                        }
                    }
                    Err(e) => {
                        push_log(&ctx, "ERROR", &head, &format!("Spawn failed: {}", e));
                    }
                }
                ui_set(ctx.ui.clone(), |ui| ui.set_term_cmd_busy(false));
            });
        });
    }
}

fn find_history(ctx: &Arc<Ctx>, id: i64) -> Option<mediax_core::storage::database::HistoryEntry> {
    ctx.db
        .lock()
        .unwrap()
        .list_history("", None, HistoryOrder::DateDesc, 10_000)
        .ok()?
        .into_iter()
        .find(|r| r.id == id)
}

fn enqueue_playlist_entries(ctx: &Arc<Ctx>, indices: &[usize]) {
    let Some(pl) = ctx.playlist.lock().unwrap().clone() else {
        return;
    };
    let entries = ctx.playlist_entries.lock().unwrap().clone();
    if entries.is_empty() || indices.is_empty() {
        return;
    }
    let (mode_idx, qual_idx, vext_idx, aext_idx) = match ctx.ui.upgrade() {
        Some(ui) => (
            ui.get_pl_mode_index(),
            ui.get_pl_quality_index(),
            ui.get_pl_video_ext_index(),
            ui.get_pl_audio_ext_index(),
        ),
        None => (0, 0, 0, 0),
    };
    let pl_url = pl.webpage_url.clone().unwrap_or_default();
    let mut queued = 0usize;
    for &idx in indices {
        let Some(entry) = entries.get(idx) else {
            continue;
        };
        let entry_url = entry
            .webpage_url
            .clone()
            .or_else(|| entry.url.clone())
            .filter(|s| s.starts_with("http://") || s.starts_with("https://"))
            .unwrap_or_else(|| {
                let id = entry.id.trim();
                if id.len() == 11 {
                    format!("https://www.youtube.com/watch?v={}", id)
                } else {
                    String::new()
                }
            });
        if entry_url.is_empty() {
            continue;
        }
        let title = if entry.title.trim().is_empty() {
            format!("{} — item {}", pl.title, idx + 1)
        } else {
            format!("{}. {}", idx + 1, entry.title.trim())
        };
        let mut req = base_request(ctx, &entry_url, &title);
        req.output_template = organized_template_for(
            ctx,
            if pl_url.is_empty() {
                &entry_url
            } else {
                &pl_url
            },
            None,
            pl.uploader.as_deref(),
            Some(&pl.title),
            if mode_idx == 1 {
                MediaCategory::Audio
            } else {
                MediaCategory::Playlists
            },
            None,
        );
        req.embed_metadata = true;
        req.embed_thumbnail = true;
        if mode_idx == 1 {
            req.kind = DownloadKind::Audio;
            req.format_selector = "bestaudio/best".to_string();
            req.audio_codec = Some(match aext_idx {
                1 => AudioCodec::M4a,
                2 => AudioCodec::Flac,
                3 => AudioCodec::Original,
                _ => AudioCodec::Mp3,
            });
        } else {
            req.kind = DownloadKind::Video;
            let max_height = match qual_idx {
                1 => Some(1080),
                2 => Some(720),
                3 => Some(480),
                4 => Some(360),
                _ => None,
            };
            req.format_selector = fs::best_video_audio(max_height);
            let ext = match vext_idx {
                1 => "mkv",
                2 => "webm",
                _ => "mp4",
            };
            req.extra_args.push("--merge-output-format".to_string());
            req.extra_args.push(ext.to_string());
        }
        let _ = ctx.queue.lock().unwrap().push(req, Priority::Normal);
        queued += 1;
    }
    ui_set(ctx.ui.clone(), move |ui| {
        let c = ui_ctx(ui);
        sync_queue_model(ui, &c);
        ui.set_current_page(6);
        toast(ui, &format!("Queued {} video(s) in line.", queued));
    });
}

#[allow(dead_code)]
fn download_playlist(ctx: &Arc<Ctx>, items_arg: Option<String>, msg: &str) {
    let Some(pl) = ctx.playlist.lock().unwrap().clone() else {
        return;
    };
    let Some(url) = pl.webpage_url.clone() else {
        return;
    };
    if url.is_empty() {
        return;
    }
    let (mode_idx, qual_idx, vext_idx, aext_idx) = match ctx.ui.upgrade() {
        Some(ui) => (
            ui.get_pl_mode_index(),
            ui.get_pl_quality_index(),
            ui.get_pl_video_ext_index(),
            ui.get_pl_audio_ext_index(),
        ),
        None => (0, 0, 0, 0),
    };
    let mut req = base_request(ctx, &url, &pl.title);
    req.output_template = organized_template_for(
        ctx,
        &url,
        None,
        pl.uploader.as_deref(),
        Some(&pl.title),
        if mode_idx == 1 {
            MediaCategory::Audio
        } else {
            MediaCategory::Playlists
        },
        None,
    );
    req.embed_metadata = true;
    req.embed_thumbnail = true;
    if mode_idx == 1 {
        req.kind = DownloadKind::Audio;
        req.format_selector = "bestaudio/best".to_string();
        req.audio_codec = Some(match aext_idx {
            1 => AudioCodec::M4a,
            2 => AudioCodec::Flac,
            3 => AudioCodec::Original,
            _ => AudioCodec::Mp3,
        });
    } else {
        req.kind = DownloadKind::Video;
        let max_height = match qual_idx {
            1 => Some(1080),
            2 => Some(720),
            3 => Some(480),
            4 => Some(360),
            _ => None,
        };
        req.format_selector = fs::best_video_audio(max_height);
        let ext = match vext_idx {
            1 => "mkv",
            2 => "webm",
            _ => "mp4",
        };
        req.extra_args.push("--merge-output-format".to_string());
        req.extra_args.push(ext.to_string());
    }
    req.playlist_items = items_arg;
    push_request(ctx, req, Priority::Normal, msg);
}

fn validate_custom_arg(arg: &str) -> bool {
    if arg.starts_with('-') && arg.len() > 1 {
        arg.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '=' | '.' | '_' | ':'))
    } else {
        !arg.chars().any(|c| c.is_control())
    }
}

async fn fast_fetch_thumbnail(
    ctx: &Arc<Ctx>,
    page_url: &str,
    direct_thumb_url: Option<&str>,
) -> Option<PathBuf> {
    let _ = std::fs::create_dir_all(&ctx.thumb_dir);
    let thumb_base = ctx.thumb_dir.join(hash_name(page_url));
    if let Some(turl) = direct_thumb_url {
        let turl = turl.trim();
        if !turl.is_empty() {
            let dest = ctx.thumb_dir.join(format!("{}.jpg", hash_name(page_url)));
            if dest.is_file() {
                return Some(dest);
            }
            if dep_update::download_file(turl, &dest).await.is_ok() && dest.is_file() {
                return Some(dest);
            }
        }
    }
    let engine = ctx.ytdlp.lock().unwrap().clone()?;
    engine.thumbnail(page_url, &thumb_base).await.ok().flatten()
}

fn hash_name(url: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(url.as_bytes());
    format!("{:x}", h.finalize())[..16].to_string()
}

/// Decode a thumbnail file (jpg/png/webp) into raw RGBA pixels, downscaled
/// so a large cover never bloats the UI. Pixels are Send-safe; the Slint
/// image is built on the UI thread. Returns None when the file cannot be
/// read or decoded, which the UI shows as a "No preview available" tile.
fn load_thumbnail_rgba(path: &Path) -> Option<(Vec<u8>, u32, u32)> {
    let img = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?;
    let img = if img.width() > 480 {
        img.resize(480, 10_000, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let rgba = img.to_rgba8();
    let (w, h) = (rgba.width(), rgba.height());
    Some((rgba.into_raw(), w, h))
}

static AUTO_SETUP_STARTED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// One-shot first-run setup: when engines are missing on startup, download
/// yt-dlp and FFmpeg from their official channels right inside the app
/// instead of telling the user to visit Diagnostics manually.
fn maybe_auto_setup(ctx: &Arc<Ctx>) {
    if AUTO_SETUP_STARTED.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return;
    }
    let ctx = ctx.clone();
    let rt = ctx.rt.clone();
    rt.spawn(async move {
        let need_yt = ctx.ytdlp.lock().unwrap().is_none();
        let need_ff = ctx.ffmpeg.lock().unwrap().is_none();
        if !need_yt && !need_ff {
            // Nothing to install (e.g. binaries exist but version probe failed):
            // clear the busy flag so the Dashboard banner can surface the issue.
            ui_set(ctx.ui.clone(), |ui| ui.set_deps_busy(false));
            return;
        }
        ui_set(ctx.ui.clone(), |ui| {
            ui.set_deps_busy(true);
            ui.set_setup_status(
                "First-run setup: downloading the official yt-dlp / FFmpeg engines...".into(),
            );
        });
        if need_yt {
            ui_set(ctx.ui.clone(), |ui| {
                ui.set_setup_status(
                    "Setup 1/2: downloading yt-dlp (official release, SHA-256 verified)...".into(),
                );
            });
            if let Err(e) = update_ytdlp(&ctx).await {
                ui_set(ctx.ui.clone(), move |ui| {
                    toast(ui, &format!("yt-dlp install failed: {}", e));
                });
            }
        }
        if ctx.ffmpeg.lock().unwrap().is_none() {
            ui_set(ctx.ui.clone(), |ui| {
                ui.set_setup_status(
                    "Setup 2/3: downloading FFmpeg (~80 MB, one-time, checksum verified)...".into(),
                );
            });
            if let Err(e) = install_ffmpeg_engines(&ctx).await {
                ui_set(ctx.ui.clone(), move |ui| {
                    toast(ui, &format!("FFmpeg install failed: {}", e));
                });
            }
        }
        if dep_update::detect_deno(&ctx.engine_dirs()).is_none() {
            ui_set(ctx.ui.clone(), |ui| {
                ui.set_setup_status(
                    "Setup 3/3: downloading Deno JS runtime (YouTube challenge solver)...".into(),
                );
            });
            let dir = ctx.data_dir.join("bin");
            let ui_p = ctx.ui.clone();
            let progress = move |msg: &str| {
                let msg = msg.to_string();
                let ui_p = ui_p.clone();
                ui_set(ui_p, move |ui| ui.set_setup_status(msg.clone().into()));
            };
            if let Err(e) = dep_update::install_deno(&dir, &progress).await {
                tracing::warn!("Optional Deno install skipped: {e}");
            }
        }
        ui_set(ctx.ui.clone(), |ui| {
            ui.set_setup_status("".into());
            ui.set_deps_busy(false);
        });
        trigger_dep_check(&ctx, false);
        let ready = ctx.ytdlp.lock().unwrap().is_some() && ctx.ffmpeg.lock().unwrap().is_some();
        if ready {
            ui_set(ctx.ui.clone(), |ui| {
                toast(ui, "Engines ready — downloads are enabled.");
                if ui.get_notifications() {
                    notifier::notify(
                        "Engines ready",
                        "yt-dlp and FFmpeg are installed. Downloads are enabled.",
                    );
                }
            });
        }
    });
}

/// Download and promote the managed FFmpeg/FFprobe pair, then register the
/// engine in the shared context.
async fn install_ffmpeg_engines(ctx: &Arc<Ctx>) -> Result<(), String> {
    let dir = ctx.data_dir.join("bin");
    let ui = ctx.ui.clone();
    let progress = |msg: &str| {
        let msg = msg.to_string();
        let ui = ui.clone();
        ui_set(ui, move |ui| ui.set_setup_status(msg.clone().into()));
    };
    dep_update::install_ffmpeg(&dir, &progress)
        .await
        .map_err(|e| e.to_string())?;
    let ffmpeg_path = dir.join(if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    });
    *ctx.ffmpeg.lock().unwrap() = Some(Ffmpeg {
        binary: ffmpeg_path,
    });
    Ok(())
}

async fn update_ytdlp(ctx: &Arc<Ctx>) -> Result<String, String> {
    let release = dep_update::fetch_latest_ytdlp_release()
        .await
        .map_err(|e| e.to_string())?;
    let asset_name = if cfg!(windows) {
        "yt-dlp.exe"
    } else if cfg!(target_os = "macos") {
        "yt-dlp_macos"
    } else {
        "yt-dlp"
    };
    let asset = release
        .assets
        .iter()
        .find(|a| a.name == asset_name)
        .ok_or_else(|| format!("no asset named {} in the latest release", asset_name))?;
    let dir = ctx.data_dir.join("bin");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join(asset_name);
    let staged = dep_update::staging_path(&target);
    dep_update::download_file(&asset.download_url, &staged)
        .await
        .map_err(|e| e.to_string())?;
    let sums_url = "https://github.com/yt-dlp/yt-dlp/releases/latest/download/SHA2-256SUMS";
    let mut cmd = tokio::process::Command::new("curl");
    cmd.args(["-sSL", "--fail", "--max-time", "60", sums_url]);
    mediax_core::platform::hide_console_tokio(&mut cmd);
    let out = cmd.output().await.map_err(|e| e.to_string())?;
    let map = dep_update::parse_checksum_file(&String::from_utf8_lossy(&out.stdout));
    let expected = map
        .get(asset_name)
        .ok_or_else(|| "no published checksum for this asset".to_string())?;
    let ok = dep_update::verify_checksum(&staged, expected).map_err(|e| e.to_string())?;
    if !ok {
        let _ = std::fs::remove_file(&staged);
        return Err("SHA-256 verification failed — staged download removed".into());
    }
    dep_update::promote_staged(&staged, &target).map_err(|e| e.to_string())?;
    let y = YtDlp { binary: target };
    let v = y.version().await.map_err(|e| e.to_string())?;
    *ctx.ytdlp.lock().unwrap() = Some(y);
    Ok(v)
}

/// Query GitHub Releases for a newer MediaX version (startup & manual checks).
/// Returns `(tag_name, is_prerelease, html_url, changelog_summary)`.
/// Strip raw Markdown syntax from GitHub / Release Please release notes so
/// they render as clean, readable bullet lines inside Slint `Text` widgets.
fn strip_markdown_links(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            if let Some(close_bracket) = chars[i + 1..].iter().position(|&c| c == ']') {
                let cb = i + 1 + close_bracket;
                if cb + 1 < chars.len() && chars[cb + 1] == '(' {
                    if let Some(close_paren) = chars[cb + 2..].iter().position(|&c| c == ')') {
                        let label: String = chars[i + 1..cb].iter().collect();
                        let trimmed = label.trim();
                        // Drop noisy 7-char commit hashes like `([13c3896](...))`.
                        let is_commit_sha =
                            trimmed.len() == 7 && trimmed.chars().all(|c| c.is_ascii_hexdigit());
                        if !is_commit_sha {
                            out.push_str(trimmed);
                        }
                        i = cb + 2 + close_paren + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn format_release_notes_markdown(raw_body: &str) -> String {
    let mut lines_out: Vec<String> = Vec::new();
    for raw in raw_body.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with("---") || trimmed.starts_with("## ") {
            continue;
        }
        let is_section = trimmed.starts_with("### ");
        let bullet_body = trimmed
            .strip_prefix("* ")
            .or_else(|| trimmed.strip_prefix("- "))
            .or_else(|| trimmed.strip_prefix("• "));
        let is_bullet = bullet_body.is_some();
        let body = if is_section {
            trimmed.trim_start_matches('#').trim()
        } else if let Some(b) = bullet_body {
            b.trim()
        } else {
            trimmed
        };
        let cleaned = strip_markdown_links(body)
            .replace("**", "")
            .replace("__", "")
            .replace('`', "")
            .replace(" ()", "")
            .replace("  ", " ")
            .trim()
            .to_string();
        if cleaned.is_empty() {
            continue;
        }
        if is_section {
            lines_out.push(cleaned);
        } else if is_bullet {
            lines_out.push(format!("• {}", cleaned));
        } else {
            lines_out.push(cleaned);
        }
        if lines_out.len() >= 6 {
            break;
        }
    }
    lines_out.join("\n")
}

fn fetch_latest_app_release(
    include_prerelease: bool,
) -> Result<Option<(String, bool, String, String)>, String> {
    let mut cmd = std::process::Command::new("curl");
    cmd.args([
        "-sSL",
        "--fail",
        "--max-time",
        "15",
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "User-Agent: MediaX",
        "https://api.github.com/repos/PrivMITLab/MediaX/releases?per_page=15",
    ]);
    mediax_core::platform::hide_console_std(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| format!("could not run curl: {}", e))?;
    if !out.status.success() {
        return Err("GitHub Releases API unreachable".into());
    }
    let releases: Vec<serde_json::Value> =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("invalid JSON: {}", e))?;
    let current = env!("MEDIAX_VERSION");
    let mut best: Option<(String, bool, String, String)> = None;
    for r in releases {
        if r.get("draft").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        let pre = r
            .get("prerelease")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let Some(tag) = r.get("tag_name").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(html_url) = r.get("html_url").and_then(|v| v.as_str()) else {
            continue;
        };
        if !html_url.starts_with("https://github.com/PrivMITLab/MediaX/releases/") {
            continue;
        }
        if !dep_update::is_update_available(current, tag, pre, include_prerelease) {
            continue;
        }
        let raw_body = r.get("body").and_then(|v| v.as_str()).unwrap_or("");
        let notes = format_release_notes_markdown(raw_body);
        let is_newer = match &best {
            None => true,
            Some((prev_tag, _, _, _)) => {
                dep_update::compare_semver(tag, prev_tag) == std::cmp::Ordering::Greater
            }
        };
        if is_newer {
            best = Some((tag.to_string(), pre, html_url.to_string(), notes));
        }
    }
    Ok(best)
}

#[cfg(test)]
mod release_notes_tests {
    use super::*;

    #[test]
    fn formats_release_please_markdown_cleanly() {
        let md = "\
## [0.4.0](https://github.com/PrivMITLab/MediaX/compare/v0.3.0...v0.4.0) (2026-12-29)

### Features

* **downloader:** ✨ add MV3 browser extension ([#64](https://github.com/PrivMITLab/MediaX/issues/64)) ([13c3896](https://github.com/PrivMITLab/MediaX/commit/13c3896))
* **player:** ✨ wire `mpv` JSON IPC ([#65](https://github.com/PrivMITLab/MediaX/issues/65)) ([f6f51af](https://github.com/PrivMITLab/MediaX/commit/f6f51af))
";
        let out = format_release_notes_markdown(md);
        assert!(!out.contains("https://"));
        assert!(!out.contains("**"));
        assert!(!out.contains('`'));
        assert!(out.contains("Features\n"));
        assert!(out.contains("• downloader: ✨ add MV3 browser extension (#64)"));
        assert!(out.contains("• player: ✨ wire mpv JSON IPC (#65)"));
    }
}
