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

/// Windows creation flag that suppresses flashing console windows for CLI helpers.
#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Suppress console window popups on Windows for `tokio::process::Command` (no-op elsewhere).
pub fn hide_console_tokio(cmd: &mut tokio::process::Command) -> &mut tokio::process::Command {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Suppress console window popups on Windows for `std::process::Command` (no-op elsewhere).
pub fn hide_console_std(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}
