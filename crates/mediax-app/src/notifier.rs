//! System-level (OS) notifications.
//!
//! MediaX shows in-app toasts for every transient event; when the
//! "Show notifications when downloads finish" setting is enabled it ALSO
//! raises a native OS notification so the user sees completion/failure even
//! when the app is minimised or the window is in the background.
//!
//! * **Windows 10/11**: WinRT toast via `notify-rust` under the app's own
//!   AppUserModelID (`PrivMITLab.MediaX`, registered per-user on first use).
//!   If that fails for any reason it retries with the always-available
//!   Windows toast identity, so a notification is never silently lost.
//! * **macOS**: `osascript` notification.
//! * **Linux**: `notify-send` (libnotify); a no-op when unavailable.
//!
//! Delivery happens on a detached thread: slow notification daemons can
//! never stall downloads or the UI thread.

/// Show a system notification. Best-effort and non-blocking.
pub fn notify(title: &str, body: &str) {
    let title = title.to_string();
    let body = body.to_string();
    let _ = std::thread::Builder::new()
        .name("mediax-notify".into())
        .spawn(move || send(&title, &body));
}

fn send(title: &str, body: &str) {
    #[cfg(target_os = "windows")]
    send_windows(title, body);
    #[cfg(target_os = "macos")]
    send_macos(title, body);
    #[cfg(all(unix, not(target_os = "macos")))]
    send_linux(title, body);
    #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
    {
        let _ = (title, body);
    }
}

#[cfg(target_os = "windows")]
const APP_ID: &str = "PrivMITLab.MediaX";

/// Register the app's AppUserModelID under HKCU so Windows shows "MediaX"
/// as the notification source. Done once per process, best-effort.
#[cfg(target_os = "windows")]
fn ensure_app_id() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let key = format!(r"HKCU\Software\Classes\AppUserModelId\{}", APP_ID);
        let mut c1 = std::process::Command::new("reg");
        c1.args([
            "add",
            &key,
            "/v",
            "DisplayName",
            "/t",
            "REG_SZ",
            "/d",
            "MediaX",
            "/f",
        ]);
        mediax_core::platform::hide_console_std(&mut c1);
        let _ = c1.output();
        let mut c2 = std::process::Command::new("reg");
        c2.args([
            "add",
            &key,
            "/v",
            "ShowInSettings",
            "/t",
            "REG_DWORD",
            "/d",
            "1",
            "/f",
        ]);
        mediax_core::platform::hide_console_std(&mut c2);
        let _ = c2.output();
    });
}

#[cfg(target_os = "windows")]
fn send_windows(title: &str, body: &str) {
    ensure_app_id();
    let shown = notify_rust::Notification::new()
        .app_id(APP_ID)
        .summary(title)
        .body(body)
        .show();
    if shown.is_err() {
        // Some managed/locked-down Windows installs reject custom AUMIDs;
        // the default Windows toast identity always works.
        let _ = notify_rust::Notification::new()
            .summary(title)
            .body(body)
            .show();
    }
}

#[cfg(target_os = "macos")]
fn send_macos(title: &str, body: &str) {
    let escape = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(
        "display notification \"{}\" with title \"{}\"",
        escape(body),
        escape(title)
    );
    let _ = std::process::Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output();
}

#[cfg(all(unix, not(target_os = "macos")))]
fn send_linux(title: &str, body: &str) {
    let _ = std::process::Command::new("notify-send")
        .arg("--app-name=MediaX")
        .arg(title)
        .arg(body)
        .output();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notify_is_non_panicking() {
        // Smoke test: firing a notification must never panic, even in a
        // headless CI environment with no notification daemon.
        notify("MediaX test", "notification smoke test");
    }
}
