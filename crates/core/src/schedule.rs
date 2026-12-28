//! What each scheduled run should do.

use jiff::{Timestamp, civil::Time, tz::TimeZone};

/// Mountain Time, including daylight saving changes.
static MOUNTAIN: TimeZone = jiff::tz::get!("America/Denver");

const FIRST_CHECK: Time = jiff::civil::time(4, 0, 0, 0);
const LAST_CHECK: Time = jiff::civil::time(17, 0, 0, 0);
const SWITCH_OFF: Time = jiff::civil::time(18, 0, 0, 0);

/// The job of one scheduled run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Run {
    /// Read the snow reports, and make the lights match.
    CheckSnow,
    /// Turn the lights off for the night, whatever the snow.
    SwitchOff,
}

/// Returns what a run scheduled for `at` should do, or `None` if it should do nothing.
///
/// Snow checks run from 4:00 AM to 5:00 PM Mountain Time, both ends included, and the lights go off
/// at 6:00 PM. Seconds are ignored, so a 5:00 PM run that starts a few seconds late still counts.
///
/// Cloudflare schedules only in UTC, so the cron expression covers a wider range and this
/// function makes the final call.
#[must_use]
pub fn run_at(at: Timestamp) -> Option<Run> {
    let local = at.to_zoned_datetime(MOUNTAIN.clone()).time();
    let minute = jiff::civil::time(local.hour(), local.minute(), 0, 0);
    if (FIRST_CHECK..=LAST_CHECK).contains(&minute) {
        Some(Run::CheckSnow)
    } else if minute == SWITCH_OFF {
        Some(Run::SwitchOff)
    } else {
        None
    }
}

/// Returns whether `a` and `b` fall on the same day in Mountain Time.
#[must_use]
pub fn is_same_day(a: Timestamp, b: Timestamp) -> bool {
    let day = |at: Timestamp| at.to_zoned_datetime(MOUNTAIN.clone()).date();
    day(a) == day(b)
}
