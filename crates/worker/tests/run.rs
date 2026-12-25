//! What a scheduled run reports.

#![allow(clippy::unwrap_used)]

use first_chair_worker::run;
use jiff::Timestamp;

fn ms(rfc3339: &str) -> i64 {
    rfc3339.parse::<Timestamp>().unwrap().as_millisecond()
}

#[test]
fn runs_inside_the_window_only() {
    assert_eq!(
        run(ms("2026-12-24T04:00:00-07:00")),
        "check: no resorts yet"
    );
    assert_eq!(
        run(ms("2026-12-24T03:30:00-07:00")),
        "skipped: outside window"
    );
}

#[test]
fn an_impossible_time_is_reported() {
    assert_eq!(run(i64::MAX), "error: invalid scheduled time");
}
