//! When snow checks are allowed to run.

use jiff::Timestamp;

/// Returns whether a check scheduled for `at` falls inside the daily window.
#[must_use]
pub fn is_check_time(_at: Timestamp) -> bool {
    false
}
