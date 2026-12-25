//! The daily window: 4:00 AM to 5:00 PM Mountain Time, both ends included.

#![allow(clippy::unwrap_used)]

use first_chair_core::schedule::is_check_time;
use jiff::{Timestamp, ToSpan};

fn at(rfc3339: &str) -> bool {
    is_check_time(rfc3339.parse::<Timestamp>().unwrap())
}

#[test]
fn window_in_winter_uses_standard_time() {
    assert!(!at("2026-12-24T03:30:00-07:00"));
    assert!(!at("2026-12-24T03:59:59-07:00"));
    assert!(at("2026-12-24T04:00:00-07:00"));
    assert!(at("2026-12-24T12:00:00-07:00"));
    assert!(at("2026-12-24T17:00:00-07:00"));
    assert!(!at("2026-12-24T17:30:00-07:00"));
}

#[test]
fn window_in_spring_uses_daylight_time() {
    assert!(!at("2027-04-10T03:30:00-06:00"));
    assert!(at("2027-04-10T04:00:00-06:00"));
    assert!(at("2027-04-10T17:00:00-06:00"));
    assert!(!at("2027-04-10T17:30:00-06:00"));
}

#[test]
fn a_five_pm_run_that_starts_late_still_counts() {
    // Cloudflare may start a run a little after its scheduled minute.
    assert!(at("2026-12-24T17:00:59-07:00"));
    assert!(!at("2026-12-24T17:01:00-07:00"));
}

#[test]
fn every_day_has_27_half_hour_checks_even_when_clocks_change() {
    // Standard time, the spring change, and the fall change.
    for midnight in [
        "2026-12-24T00:00:00-07:00",
        "2027-03-14T00:00:00-07:00",
        "2026-11-01T00:00:00-06:00",
    ] {
        let start: Timestamp = midnight.parse().unwrap();
        let checks = (0_i64..46)
            .filter(|i| is_check_time(start.checked_add((i * 30).minutes()).unwrap()))
            .count();
        assert_eq!(checks, 27, "day starting {midnight}");
    }
}
