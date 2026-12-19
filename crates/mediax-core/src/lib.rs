//! MediaX — core library.
//!
//! Business logic lives here and is fully independent of the GUI layer.
//! The `mediax-app` crate owns the Slint UI and drives this library through
//! its public API.
//!
//! Layout:
//! - [`models`]: shared data structures (video metadata, downloads, settings)
//! - [`engines`]: external process engines (yt-dlp, FFmpeg, FFprobe)
//! - [`core`]: downloader orchestration, queue, progress, playlist logic
//! - [`storage`]: SQLite database and filesystem helpers
//! - [`platform`]: per-OS platform adapters
//! - [`services`]: dependency management, diagnostics, notifications

pub mod core;
pub mod engines;
pub mod error;
pub mod models;
pub mod platform;
pub mod services;
pub mod storage;

pub use error::{MediaxError, Result};
