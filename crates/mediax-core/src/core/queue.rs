//! Download queue with priorities, concurrency slots and retry policy.
//!
//! Pure logic — no I/O. The application runner drives it and owns the
//! actual process execution.

use crate::models::{DownloadRequest, DownloadState, ProgressEvent};
use std::collections::VecDeque;

/// One queued or active download.
#[derive(Debug, Clone)]
pub struct QueueItem {
    pub id: u64,
    pub request: DownloadRequest,
    pub state: DownloadState,
    /// Higher value = scheduled earlier.
    pub priority: u8,
    pub attempts: u32,
    pub max_attempts: u32,
    pub progress: ProgressEvent,
    /// Filesystem path of the finished file, set on completion.
    pub output_path: Option<String>,
    /// Error text when failed.
    pub error: Option<String>,
}

/// Priority levels exposed in the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Low,
    Normal,
    High,
}

impl Priority {
    pub fn value(self) -> u8 {
        match self {
            Priority::Low => 1,
            Priority::Normal => 2,
            Priority::High => 3,
        }
    }
}

/// In-memory download queue.
#[derive(Debug, Default)]
pub struct DownloadQueue {
    items: VecDeque<QueueItem>,
    next_id: u64,
    max_concurrent: usize,
}

impl DownloadQueue {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            items: VecDeque::new(),
            next_id: 1,
            max_concurrent: max_concurrent.max(1),
        }
    }

    pub fn set_max_concurrent(&mut self, n: usize) {
        self.max_concurrent = n.max(1);
    }

    pub fn max_concurrent(&self) -> usize {
        self.max_concurrent
    }

    /// Enqueue a request; returns the assigned id.
    pub fn push(&mut self, request: DownloadRequest, priority: Priority) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push_back(QueueItem {
            id,
            request,
            state: DownloadState::Queued,
            priority: priority.value(),
            attempts: 0,
            max_attempts: 3,
            progress: ProgressEvent::default(),
            output_path: None,
            error: None,
        });
        id
    }

    pub fn items(&self) -> impl Iterator<Item = &QueueItem> {
        self.items.iter()
    }

    pub fn item(&self, id: u64) -> Option<&QueueItem> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn item_mut(&mut self, id: u64) -> Option<&mut QueueItem> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Number of currently active (Downloading / Extracting / Processing) items.
    pub fn active_count(&self) -> usize {
        self.items
            .iter()
            .filter(|i| {
                matches!(
                    i.state,
                    DownloadState::Downloading
                        | DownloadState::Extracting
                        | DownloadState::Processing
                )
            })
            .count()
    }

    /// Returns `true` when the exact same URL is already queued, active, or paused.
    /// Prevents two yt-dlp processes from writing the same `.part` file on Windows
    /// (`[WinError 32] The process cannot access the file because it is being used`).
    pub fn has_pending_or_active_url(&self, url: &str) -> bool {
        let needle = url.trim();
        if needle.is_empty() {
            return false;
        }
        self.items.iter().any(|i| {
            i.request.url.trim() == needle
                && matches!(
                    i.state,
                    DownloadState::Queued
                        | DownloadState::Extracting
                        | DownloadState::Downloading
                        | DownloadState::Processing
                        | DownloadState::Paused
                )
        })
    }

    /// Pick the next queued item if a concurrency slot is free.
    /// Highest priority first, FIFO within the same priority.
    /// Never starts a queued item whose URL is already actively running.
    pub fn next_ready(&mut self) -> Option<u64> {
        if self.active_count() >= self.max_concurrent {
            return None;
        }
        let mut best: Option<(usize, u64, u8)> = None; // (index, id, priority)
        for (idx, item) in self.items.iter().enumerate() {
            if item.state != DownloadState::Queued {
                continue;
            }
            let needle = item.request.url.trim();
            let same_url_active = !needle.is_empty()
                && self.items.iter().any(|other| {
                    other.id != item.id
                        && other.request.url.trim() == needle
                        && matches!(
                            other.state,
                            DownloadState::Downloading
                                | DownloadState::Extracting
                                | DownloadState::Processing
                        )
                });
            if same_url_active {
                continue;
            }
            match best {
                Some((_, _, p)) if p >= item.priority => {}
                _ => best = Some((idx, item.id, item.priority)),
            }
        }
        best.map(|(_, id, _)| id)
    }

    pub fn set_state(&mut self, id: u64, state: DownloadState) {
        if let Some(item) = self.item_mut(id) {
            item.state = state;
        }
    }

    pub fn update_progress(&mut self, id: u64, event: &ProgressEvent) {
        if let Some(item) = self.item_mut(id) {
            // Phase markers ([Merger], [EmbedThumbnail], [Metadata]) and the
            // final completion ping carry no counters — they must never wipe
            // the last real size/speed/ETA values.
            let empty_counters = event.downloaded_bytes == 0
                && event.total_bytes.is_none()
                && event.speed.is_none()
                && event.eta.is_none();
            let has_data =
                item.progress.downloaded_bytes > 0 || item.progress.total_bytes.is_some();
            if empty_counters && has_data {
                if !item.state.is_terminal() {
                    item.state = event.state;
                }
                item.progress.percent = item.progress.percent.max(event.percent);
                if !event.filename.is_empty() {
                    item.progress.filename = event.filename.clone();
                }
                return;
            }
            item.progress = event.clone();
            if item.state == DownloadState::Queued || item.state == DownloadState::Extracting {
                item.state = event.state;
            }
        }
    }

    /// Record the verified on-disk size of a finished download so the queue
    /// and history always show real byte counts. Zero sizes are rejected —
    /// a failed stat must never erase the live counters.
    pub fn set_final_size(&mut self, id: u64, size: u64) {
        if size == 0 {
            return;
        }
        if let Some(item) = self.item_mut(id) {
            item.progress.total_bytes = Some(size);
            item.progress.downloaded_bytes = size;
        }
    }

    pub fn complete(&mut self, id: u64, output_path: &str) {
        if let Some(item) = self.item_mut(id) {
            item.state = DownloadState::Completed;
            item.progress.percent = 100.0;
            item.output_path = Some(output_path.to_string());
        }
    }

    pub fn fail(&mut self, id: u64, message: &str) {
        if let Some(item) = self.item_mut(id) {
            item.attempts += 1;
            if item.attempts < item.max_attempts {
                item.state = DownloadState::Queued; // automatic retry
            } else {
                item.state = DownloadState::Failed;
            }
            item.error = Some(message.to_string());
        }
    }

    /// Returns `true` if the item reached terminal `Failed` state (retries exhausted).
    pub fn is_failed(&self, id: u64) -> bool {
        self.item(id)
            .map(|i| i.state == DownloadState::Failed)
            .unwrap_or(false)
    }

    /// IDs that failed permanently and can be retried manually.
    pub fn failed_ids(&self) -> Vec<u64> {
        self.items
            .iter()
            .filter(|i| i.state == DownloadState::Failed)
            .map(|i| i.id)
            .collect()
    }

    /// Manually requeue a failed item.
    pub fn retry(&mut self, id: u64) -> bool {
        if let Some(item) = self.item_mut(id) {
            if item.state == DownloadState::Failed {
                item.state = DownloadState::Queued;
                item.attempts = 0;
                item.error = None;
                return true;
            }
        }
        false
    }

    /// Pause: only paused-able states are Downloading/Extracting.
    pub fn pause(&mut self, id: u64) -> bool {
        if let Some(item) = self.item_mut(id) {
            if matches!(
                item.state,
                DownloadState::Downloading | DownloadState::Extracting
            ) {
                item.state = DownloadState::Paused;
                return true;
            }
        }
        false
    }

    /// Resume a paused item into the queue.
    pub fn resume(&mut self, id: u64) -> bool {
        if let Some(item) = self.item_mut(id) {
            if item.state == DownloadState::Paused {
                item.state = DownloadState::Queued;
                return true;
            }
        }
        false
    }

    pub fn cancel(&mut self, id: u64) -> bool {
        if let Some(item) = self.item_mut(id) {
            if !item.state.is_terminal() && item.state != DownloadState::Paused {
                item.state = DownloadState::Cancelled;
                return true;
            }
        }
        false
    }

    /// Remove Completed / Cancelled items from the list. Failed items stay
    /// so the user can retry them.
    pub fn clear_finished(&mut self) -> usize {
        let before = self.items.len();
        self.items
            .retain(|i| !matches!(i.state, DownloadState::Completed | DownloadState::Cancelled));
        before - self.items.len()
    }

    /// Items that are due to start at/after `now_millis` (scheduler support).
    /// Items without a schedule marker are always ready; items with a
    /// `--mediax-start-after:<unix_ms>` marker become ready once the time passes.
    pub fn scheduled_ready(&self, now_millis: u64) -> Vec<u64> {
        self.items
            .iter()
            .filter(|i| i.state == DownloadState::Queued)
            .filter(|i| {
                let ts = i
                    .request
                    .extra_args
                    .iter()
                    .find(|a| a.starts_with("--mediax-start-after:"))
                    .and_then(|a| a.split(':').nth(1))
                    .and_then(|v| v.parse::<u64>().ok());
                ts.map(|t| t <= now_millis).unwrap_or(true)
            })
            .map(|i| i.id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(title: &str) -> DownloadRequest {
        DownloadRequest {
            display_title: title.into(),
            ..Default::default()
        }
    }

    #[test]
    fn queue_lifecycle() {
        let mut q = DownloadQueue::new(2);
        let a = q.push(req("a"), Priority::Normal);
        let b = q.push(req("b"), Priority::Normal);
        let c = q.push(req("c"), Priority::Normal);
        assert_eq!(q.len(), 3);

        // Two slots, two items start.
        assert_eq!(q.next_ready(), Some(a));
        q.set_state(a, DownloadState::Downloading);
        assert_eq!(q.next_ready(), Some(b));
        q.set_state(b, DownloadState::Downloading);
        assert_eq!(q.next_ready(), None); // full

        // One finishes -> third starts.
        q.complete(a, "/tmp/a.mp4");
        assert_eq!(q.next_ready(), Some(c));
    }

    #[test]
    fn priority_ordering() {
        let mut q = DownloadQueue::new(2); // two slots so two can be active
        let low = q.push(req("low"), Priority::Low);
        let high = q.push(req("high"), Priority::High);
        let normal = q.push(req("normal"), Priority::Normal);
        assert_eq!(q.next_ready(), Some(high));
        q.set_state(high, DownloadState::Downloading);
        assert_eq!(q.next_ready(), Some(normal));
        q.set_state(normal, DownloadState::Downloading);
        assert_eq!(q.next_ready(), None); // both slots busy
        q.set_state(normal, DownloadState::Completed);
        assert_eq!(q.next_ready(), Some(low));
        let _ = low;
    }

    #[test]
    fn automatic_retry_then_fail() {
        let mut q = DownloadQueue::new(4);
        let id = q.push(req("x"), Priority::Normal);
        q.set_state(id, DownloadState::Downloading);
        q.fail(id, "network down");
        assert_eq!(q.item(id).unwrap().state, DownloadState::Queued);
        assert_eq!(q.item(id).unwrap().attempts, 1);
        q.set_state(id, DownloadState::Downloading);
        q.fail(id, "network down");
        q.set_state(id, DownloadState::Downloading);
        q.fail(id, "network down");
        assert_eq!(q.item(id).unwrap().state, DownloadState::Failed);
        assert!(q.failed_ids().contains(&id));
        assert!(q.retry(id));
        assert_eq!(q.item(id).unwrap().state, DownloadState::Queued);
    }

    #[test]
    fn pause_resume_cancel() {
        let mut q = DownloadQueue::new(4);
        let id = q.push(req("x"), Priority::Normal);
        q.set_state(id, DownloadState::Downloading);
        assert!(q.pause(id));
        assert_eq!(q.item(id).unwrap().state, DownloadState::Paused);
        assert!(q.resume(id));
        q.set_state(id, DownloadState::Downloading);
        assert!(q.cancel(id));
        assert_eq!(q.item(id).unwrap().state, DownloadState::Cancelled);
        assert!(!q.pause(id)); // terminal, cannot pause
    }

    #[test]
    fn progress_updates() {
        let mut q = DownloadQueue::new(1);
        let id = q.push(req("x"), Priority::Normal);
        let ev = ProgressEvent {
            percent: 40.0,
            downloaded_bytes: 40,
            total_bytes: Some(100),
            state: DownloadState::Downloading,
            ..Default::default()
        };
        q.update_progress(id, &ev);
        assert_eq!(q.item(id).unwrap().progress.percent, 40.0);
        q.complete(id, "/tmp/out.mp4");
        assert_eq!(q.item(id).unwrap().progress.percent, 100.0);
        assert_eq!(
            q.item(id).unwrap().output_path.as_deref(),
            Some("/tmp/out.mp4")
        );
    }

    #[test]
    fn scheduler_filtering() {
        let mut q = DownloadQueue::new(4);
        let mut r = req("later");
        r.extra_args = vec!["--mediax-start-after:99999999999".into()];
        let late = q.push(r, Priority::Normal);
        let now = q.push(req("now"), Priority::Normal);
        let due = q.scheduled_ready(0);
        assert!(due.contains(&now));
        assert!(!due.contains(&late));
        let due2 = q.scheduled_ready(1_000_000_000_000);
        assert!(due2.contains(&late));
    }

    #[test]
    fn clear_finished() {
        let mut q = DownloadQueue::new(4);
        let a = q.push(req("a"), Priority::Normal);
        let b = q.push(req("b"), Priority::Normal);
        q.complete(a, "/x");
        q.set_state(b, DownloadState::Downloading);
        assert_eq!(q.clear_finished(), 1);
        assert_eq!(q.len(), 1);
    }

    #[test]
    fn phase_events_keep_counters() {
        let mut q = DownloadQueue::new(4);
        let id = q.push(req("a"), Priority::Normal);
        let ev = ProgressEvent {
            state: DownloadState::Downloading,
            downloaded_bytes: 4_000_000,
            total_bytes: Some(10_000_000),
            speed: Some(1_500_000.0),
            eta: Some(4),
            ..Default::default()
        };
        q.update_progress(id, &ev);
        assert_eq!(q.item(id).unwrap().progress.total_bytes, Some(10_000_000));

        // [Merger] phase marker: no counters, must not wipe the values.
        let phase = ProgressEvent {
            state: DownloadState::Processing,
            message: Some("[Merger] Merging formats into \"v.mp4\"".into()),
            ..Default::default()
        };
        q.update_progress(id, &phase);
        let p = &q.item(id).unwrap().progress;
        assert_eq!(p.total_bytes, Some(10_000_000));
        assert_eq!(p.downloaded_bytes, 4_000_000);
        assert_eq!(p.speed, Some(1_500_000.0));
        assert_eq!(p.eta, Some(4));
        assert_eq!(q.item(id).unwrap().state, DownloadState::Processing);

        // The final completion ping must not wipe either.
        q.set_state(id, DownloadState::Downloading);
        let done = ProgressEvent {
            state: DownloadState::Completed,
            percent: 100.0,
            filename: "v.mp4".into(),
            ..Default::default()
        };
        q.update_progress(id, &done);
        let p = &q.item(id).unwrap().progress;
        assert_eq!(p.total_bytes, Some(10_000_000));
        assert_eq!(p.filename, "v.mp4");
    }

    #[test]
    fn set_final_size_records_bytes() {
        let mut q = DownloadQueue::new(4);
        let id = q.push(req("a"), Priority::Normal);
        q.set_final_size(id, 12_345);
        let p = &q.item(id).unwrap().progress;
        assert_eq!(p.total_bytes, Some(12_345));
        assert_eq!(p.downloaded_bytes, 12_345);
        assert_eq!(p.size_label(), "12.1 KB / 12.1 KB (0%)");
    }

    #[test]
    fn prevents_duplicate_active_url_collisions() {
        let mut q = DownloadQueue::new(4);
        let mk = |u: &str| DownloadRequest {
            url: u.into(),
            display_title: u.into(),
            ..Default::default()
        };
        let id1 = q.push(mk("https://youtu.be/same"), Priority::Normal);
        assert!(q.has_pending_or_active_url("https://youtu.be/same"));
        let id2 = q.push(mk("https://youtu.be/same"), Priority::Normal);
        let first = q.next_ready().unwrap();
        assert_eq!(first, id1);
        q.set_state(id1, DownloadState::Downloading);
        // Second identical URL must wait until first finishes (prevents WinError 32).
        assert_eq!(q.next_ready(), None);
        q.complete(id1, "out.mp4");
        assert_eq!(q.next_ready(), Some(id2));
    }
}
