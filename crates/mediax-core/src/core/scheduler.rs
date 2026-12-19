//! Download scheduling.
//!
//! The queue supports a `--mediax-start-after:<unix_ms>` marker argument
//! (see `queue.scheduled_ready`). This module converts a wall-clock
//! `HH:MM` string into that timestamp and evaluates readiness.

use crate::error::{MediaxError, Result};

/// Convert a local `HH:MM` time into the next occurrence (today or tomorrow)
/// as a Unix timestamp in milliseconds.
pub fn scheduled_time_to_unix_ms(hhmm: &str, now_unix_ms: u64) -> Result<u64> {
    let parts: Vec<&str> = hhmm.trim().split(':').collect();
    if parts.len() != 2 {
        return Err(MediaxError::Other(format!(
            "invalid schedule time '{}': expected HH:MM",
            hhmm
        )));
    }
    let h: u32 = parts[0]
        .parse()
        .map_err(|_| MediaxError::Other(format!("invalid hour in '{}'", hhmm)))?;
    let m: u32 = parts[1]
        .parse()
        .map_err(|_| MediaxError::Other(format!("invalid minute in '{}'", hhmm)))?;
    if h > 23 || m > 59 {
        return Err(MediaxError::Other(format!("time '{}' out of range", hhmm)));
    }
    // The GUI passes the user's local timezone offset; schedule times are
    // local wall-clock, so a plain-UTC comparison would shift them.
    Ok(next_occurrence(h, m, now_unix_ms, 0))
}

/// Compute the next Unix-ms timestamp where local time is `h:m`.
/// `now_unix_ms` is current time; `tz_offset_secs` is local UTC offset.
pub fn next_occurrence(h: u32, m: u32, now_unix_ms: u64, tz_offset_secs: i64) -> u64 {
    let target_secs = (h as i64) * 3600 + (m as i64) * 60;
    let local_now_secs = (now_unix_ms / 1000) as i64 + tz_offset_secs;
    let now_day = local_now_secs.div_euclid(86_400);
    let now_secs = local_now_secs.rem_euclid(86_400);
    let mut target_day = now_day;
    if target_secs <= now_secs {
        target_day += 1;
    }
    let local_target = target_day * 86_400 + target_secs;
    (local_target - tz_offset_secs) as u64 * 1000
}

/// Marker argument builder used by the queue.
pub fn start_after_marker(unix_ms: u64) -> String {
    format!("--mediax-start-after:{}", unix_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    // 2026-01-01 00:00:00 UTC, in milliseconds.
    const DAY_MS: u64 = 20_454 * 86_400 * 1000;

    #[test]
    fn next_occurrence_later_today() {
        // now = 10:00 UTC; schedule 12:30 same day.
        let now_ms = DAY_MS + 10 * 3_600_000;
        let target = next_occurrence(12, 30, now_ms, 0);
        assert_eq!(target, DAY_MS + 12 * 3_600_000 + 1_800_000);
    }

    #[test]
    fn next_occurrence_tomorrow() {
        // now = 12:30 UTC; schedule 09:00 -> next day.
        let now_ms = DAY_MS + 12 * 3_600_000 + 1_800_000;
        let target = next_occurrence(9, 0, now_ms, 0);
        assert_eq!(target, DAY_MS + 86_400_000 + 9 * 3_600_000);
    }

    #[test]
    fn timezone_shift() {
        // IST (+19800s): local 15:30 == UTC 10:00.
        let now_ms = DAY_MS + 10 * 3_600_000;
        // Schedule 16:30 local == 11:00 UTC, still today.
        let target = next_occurrence(16, 30, now_ms, 19_800);
        assert_eq!(target, DAY_MS + 11 * 3_600_000);
    }

    #[test]
    fn invalid_times_rejected() {
        assert!(scheduled_time_to_unix_ms("25:00", 0).is_err());
        assert!(scheduled_time_to_unix_ms("10:70", 0).is_err());
        assert!(scheduled_time_to_unix_ms("noon", 0).is_err());
        assert!(scheduled_time_to_unix_ms("9:30", 0).is_ok());
    }

    #[test]
    fn marker_format() {
        assert_eq!(start_after_marker(123), "--mediax-start-after:123");
    }
}
