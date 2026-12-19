//! Platform adapters. One file per OS; each exposes the same interface.

pub mod android;
pub mod desktop;
pub mod linux;
pub mod macos;
pub mod windows;

/// Returns the per-user application data directory (for settings,
/// database, managed binaries and logs).
pub use desktop::app_data_dir;

/// Returns the default user-visible download directory.
pub use desktop::default_download_dir;

/// Log file directory.
pub use desktop::log_dir;

/// Ensure data/bin/log directories exist. Returns (data, bin, logs).
pub use desktop::ensure_app_dirs;

/// Locate an installed VLC player (preferred playback backend).
pub use desktop::find_vlc;
