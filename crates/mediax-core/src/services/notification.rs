//! Notification service.
//!
//! The core never touches GUI or OS notification APIs directly; it emits
//! events to a [`NotificationSink`]. The desktop app implements the sink
//! with Slint toasts; a future OS-notification implementation can plug in
//! behind the same trait.

use std::sync::Arc;

/// Notification kinds emitted by the core.
#[derive(Debug, Clone, PartialEq)]
pub enum Notification {
    DownloadStarted {
        title: String,
    },
    DownloadCompleted {
        title: String,
        path: String,
    },
    DownloadFailed {
        title: String,
        reason: String,
    },
    PlaylistCompleted {
        playlist: String,
        ok: usize,
        failed: usize,
    },
    DependencyMissing {
        name: String,
    },
}

/// Receiver side of core notifications.
pub trait NotificationSink: Send + Sync {
    fn notify(&self, n: Notification);
}

/// No-op sink used by tests and headless runs.
#[derive(Debug, Default, Clone)]
pub struct NullSink;

impl NotificationSink for NullSink {
    fn notify(&self, _n: Notification) {}
}

/// Shared sink handle.
pub type SharedSink = Arc<dyn NotificationSink>;

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Collector(std::sync::Mutex<Vec<Notification>>);
    impl NotificationSink for Collector {
        fn notify(&self, n: Notification) {
            self.0.lock().unwrap().push(n);
        }
    }

    #[allow(dead_code)]
    fn _collector_is_valid_sink() {
        let _c: Box<dyn NotificationSink> = Box::new(Collector::default());
    }

    #[test]
    fn null_sink_swallows() {
        let sink = NullSink;
        sink.notify(Notification::DownloadCompleted {
            title: "t".into(),
            path: "/x".into(),
        });
    }

    #[test]
    fn notification_equality() {
        assert_eq!(
            Notification::DownloadStarted { title: "a".into() },
            Notification::DownloadStarted { title: "a".into() }
        );
    }
}
