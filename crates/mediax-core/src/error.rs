//! Unified error type for the whole application.

use thiserror::Error;

/// Application-wide error type.
#[derive(Debug, Error)]
pub enum MediaxError {
    #[error("invalid URL: {0}")]
    InvalidUrl(String),

    #[error("engine binary not found: {0}")]
    EngineNotFound(String),

    #[error("{engine} exited with code {code}: {stderr}")]
    EngineFailure {
        engine: String,
        code: i32,
        stderr: String,
    },

    #[error("output path rejected: {0}")]
    InvalidPath(String),

    #[error("output file already exists: {0}")]
    OutputExists(String),

    #[error("download not pauseable: {0}")]
    NotPauseable(String),

    #[error("checksum mismatch for {path}")]
    ChecksumMismatch { path: String },

    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("{0}")]
    Other(String),
}

/// Convenient result alias used across the crate.
pub type Result<T> = std::result::Result<T, MediaxError>;
