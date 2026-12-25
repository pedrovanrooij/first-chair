//! What one scheduled check found, as a line for the log.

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

/// Decides whether a run scheduled for `scheduled_ms` should check the resorts.
///
/// # Errors
///
/// Returns the line to log when it should not.
pub fn start(_scheduled_ms: i64) -> Result<Timestamp, Entry> {
    Err(info(json!({})))
}

/// Describes the result of fetching `resort`'s report: its text, or why the fetch failed.
#[must_use]
pub fn describe(_resort: &Resort, _page: Result<&str, &str>, _now: Timestamp) -> Entry {
    info(json!({}))
}

fn info(details: Value) -> Entry {
    Entry {
        is_error: false,
        details,
    }
}
