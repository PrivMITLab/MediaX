//! End-to-end verification of the real download chain against a live
//! yt-dlp binary (skipped by default; run with `cargo test -p mediax-core
//! --test e2e_real -- --ignored`). Requires network access and yt-dlp.

use mediax_core::core::downloader::{run_download, DownloadOutcome};
use mediax_core::engines::ytdlp::YtDlp;
use mediax_core::models::download::ProgressEvent;
use mediax_core::models::download::{DownloadKind, DownloadRequest};
use std::sync::Arc;
use tokio::sync::mpsc;

#[tokio::test]
#[ignore = "needs network + yt-dlp on PATH; run explicitly with --ignored"]
async fn real_download_reports_path_and_size() {
    let engine = YtDlp::detect(&[]).expect("yt-dlp on PATH");
    let dir = tempfile::tempdir().expect("tmp dir");

    // Absolute output template exactly like the app builds it.
    // Fixed name: the generic extractor's %(id)s is a huge URL blob, which
    // makes the real app template fail with "file name too long" on this URL.
    let template = dir
        .path()
        .join("MediaX_E2E_Sample.%(ext)s")
        .to_string_lossy()
        .to_string();
    let req = DownloadRequest {
        // Small, reliably downloadable direct-file URL (generic extractor).
        url: "https://github.com/yt-dlp/yt-dlp/releases/download/2025.01.26/SHA2-256SUMS"
            .to_string(),
        display_title: "SHA2-256SUMS".to_string(),
        output_template: template,
        kind: DownloadKind::Video,
        // "-f 0": take the single generic format — this URL is a plain file,
        // so bestvideo/best selectors legitimately fail on it.
        format_selector: "0".to_string(),
        ..Default::default()
    };

    let (tx, mut rx) = mpsc::channel::<ProgressEvent>(256);
    let cancel = Arc::new(tokio::sync::Notify::new());
    let outcome = run_download(&engine, &req, tx, cancel)
        .await
        .expect("run_download");

    // Collect what streamed (drain without blocking on outcome).
    let mut saw_progress = false;
    let mut n_events = 0usize;
    while let Ok(ev) = rx.try_recv() {
        n_events += 1;
        println!(
            "EV: state={:?} dl={} total={:?} file={}",
            ev.state, ev.downloaded_bytes, ev.total_bytes, ev.filename
        );
        if ev.downloaded_bytes > 0 {
            saw_progress = true;
        }
    }
    println!("EVENTS: {}", n_events);

    println!("OUTCOME: {:?}", outcome);
    match outcome {
        DownloadOutcome::Completed { output_path } => {
            let raw = output_path.unwrap_or_default();
            // The chain that produced the 0 B / file-moved bugs:
            // 1. path must be non-empty
            assert!(!raw.is_empty(), "empty final path");
            // 2. the file must exist and have bytes
            let meta = std::fs::metadata(&raw).expect("file exists at final path");
            assert!(meta.len() > 0, "zero-byte output");
            // 3. progress events carried real counters
            assert!(
                saw_progress,
                "no progress events with bytes received (events: {})",
                n_events
            );
        }
        other => panic!("unexpected outcome: {:?}", other),
    }
}

#[tokio::test]
#[ignore = "needs network + yt-dlp on PATH; run explicitly with --ignored"]
async fn failing_download_reports_failure_not_completed() {
    let engine = YtDlp::detect(&[]).expect("yt-dlp on PATH");
    let dir = tempfile::tempdir().expect("tmp dir");
    let req = DownloadRequest {
        // Bogus URL: yt-dlp exits non-zero quickly.
        url: "https://mediax-invalid.example/nothing".to_string(),
        display_title: "bad".to_string(),
        output_template: dir.path().join("x.%(ext)s").to_string_lossy().to_string(),
        kind: DownloadKind::Video,
        ..Default::default()
    };
    let (tx, mut rx) = mpsc::channel::<ProgressEvent>(64);
    let cancel = Arc::new(tokio::sync::Notify::new());
    let outcome = run_download(&engine, &req, tx, cancel)
        .await
        .expect("run_download");
    while let Ok(_ev) = rx.try_recv() {}
    match outcome {
        DownloadOutcome::Completed { .. } => {
            panic!("a failing yt-dlp run must not be reported as Completed")
        }
        DownloadOutcome::Failed { message } => {
            assert!(!message.is_empty());
            println!("FAILED as expected: {}", message);
        }
    }
}
