//! What one scheduled check found, as a line for the log.

use first_chair_core::{
    reading::Reading,
    schedule::{Run, run_at},
};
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

/// Decides what a run scheduled for `scheduled_ms` should do, and returns that time with it.
///
/// # Errors
///
/// Returns the line to log when it should do nothing.
pub fn start(scheduled_ms: i64) -> Result<(Timestamp, Run), Entry> {
    match Timestamp::from_millisecond(scheduled_ms) {
        Err(_) => Err(Entry::error(json!({"event": "invalid_scheduled_time"}))),
        Ok(now) => run_at(now)
            .map(|run| (now, run))
            .ok_or_else(|| Entry::info(json!({"event": "outside_window"}))),
    }
}

/// Describes the result of fetching `resort`'s report: its text, or why the fetch failed.
///
/// Also returns the reading, if there is one.
#[must_use]
pub fn describe(resort: &Resort, page: Result<&str, &str>) -> (Entry, Option<Reading>) {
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
        Ok(reading) => (
            Entry::info(json!({
                "event": "snow_report",
                "resort": resort.id,
                "new_snow_inches": reading.new_snow.get(),
                "reported_at": reading.reported_at.to_string(),
            })),
            Some(reading),
        ),
    }
}
