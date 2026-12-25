//! What one scheduled check found, as a line for the log.

use first_chair_core::{reading::Inches, schedule::is_check_time};
use first_chair_resorts::Resort;
use jiff::Timestamp;
use serde_json::{Value, json};

/// One structured log line.
#[derive(Debug, PartialEq)]
pub struct Entry {
    /// Errors go to the error log, where Cloudflare can alert on them.
    pub is_error: bool,
    /// The details. `event` names what happened.
    pub details: Value,
}

impl Entry {
    pub(crate) fn info(details: Value) -> Self {
        Self {
            is_error: false,
            details,
        }
    }

    pub(crate) fn error(details: Value) -> Self {
        Self {
            is_error: true,
            details,
        }
    }
}

/// Decides whether a run scheduled for `scheduled_ms` should check the resorts.
///
/// # Errors
///
/// Returns the line to log when it should not.
pub fn start(scheduled_ms: i64) -> Result<Timestamp, Entry> {
    match Timestamp::from_millisecond(scheduled_ms) {
        Err(_) => Err(Entry::error(json!({"event": "invalid_scheduled_time"}))),
        Ok(now) if !is_check_time(now) => Err(Entry::info(json!({"event": "outside_window"}))),
        Ok(now) => Ok(now),
    }
}

/// Describes the result of fetching `resort`'s report: its text, or why the fetch failed.
///
/// Also returns the new snow, if the report is current.
#[must_use]
pub fn describe(
    resort: &Resort,
    page: Result<&str, &str>,
    now: Timestamp,
) -> (Entry, Option<Inches>) {
    let unusable = |entry| (entry, None);
    let page = match page {
        Ok(page) => page,
        Err(error) => {
            return unusable(Entry::error(json!({
                "event": "snow_report_unavailable",
                "resort": resort.id,
                "error": error,
            })));
        }
    };
    match (resort.read)(page) {
        Err(error) => unusable(Entry::error(json!({
            "event": "snow_report_unreadable",
            "resort": resort.id,
            "error": error.to_string(),
        }))),
        Ok(reading) if !reading.is_current(now, resort.resets_at) => unusable(Entry::info(json!({
            "event": "snow_report_not_updated_yet",
            "resort": resort.id,
            "reported_at": reading.reported_at.to_string(),
        }))),
        Ok(reading) => (
            Entry::info(json!({
                "event": "snow_report",
                "resort": resort.id,
                "new_snow_inches": reading.new_snow.get(),
                "reported_at": reading.reported_at.to_string(),
            })),
            Some(reading.new_snow),
        ),
    }
}
