//! When snow checks are allowed to run.

use jiff::{Timestamp, civil::Time, tz::TimeZone};

/// Mountain Time, including daylight saving changes.
pub(crate) static MOUNTAIN: TimeZone = jiff::tz::get!("America/Denver");

const FIRST_CHECK: Time = jiff::civil::time(4, 0, 0, 0);
const LAST_CHECK: Time = jiff::civil::time(17, 0, 0, 0);

/// Returns whether a check scheduled for `at` falls inside the daily window.
///
/// The window runs from 4:00 AM to 5:00 PM Mountain Time and includes both ends. Seconds are
/// ignored, so a 5:00 PM run that starts a few seconds late still counts.
///
/// Cloudflare schedules only in UTC, so the cron expression covers a wider range and this
/// function makes the final call.
#[must_use]
pub fn is_check_time(at: Timestamp) -> bool {
    (FIRST_CHECK..=LAST_CHECK).contains(&mountain_minute(at))
}

/// Returns whether `at` is the last check of the day, at 5:00 PM Mountain Time.
pub(crate) fn is_last_check(at: Timestamp) -> bool {
    mountain_minute(at) == LAST_CHECK
}

fn mountain_minute(at: Timestamp) -> Time {
    let local = at.to_zoned_datetime(MOUNTAIN.clone()).time();
    jiff::civil::time(local.hour(), local.minute(), 0, 0)
}
