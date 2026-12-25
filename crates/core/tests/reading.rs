//! Which snow reports we believe, and for how long.

#![allow(clippy::unwrap_used)]

use first_chair_core::reading::{Inches, Reading};
use jiff::{Timestamp, civil::time};

fn is_current(reported_at: &str, now: &str) -> bool {
    let reading = Reading {
        new_snow: Inches::new(3.0).unwrap(),
        reported_at: reported_at.parse().unwrap(),
    };
    reading.is_current(now.parse::<Timestamp>().unwrap(), time(16, 30, 0, 0))
}

#[test]
fn believable_amounts_are_accepted() {
    for inches in [0.0, 0.5, 6.0, 72.0] {
        assert_eq!(Inches::new(inches).map(Inches::get), Some(inches));
    }
}

#[test]
fn impossible_amounts_are_rejected() {
    // 72 inches in a day would be close to the US record, so more means we misread the page.
    for inches in [-0.1, 72.1, f64::NAN, f64::INFINITY] {
        assert_eq!(Inches::new(inches), None, "{inches}");
    }
}

#[test]
fn a_morning_report_applies_until_the_count_resets() {
    let morning = "2026-12-25T05:45:00-07:00";
    assert!(is_current(morning, "2026-12-25T06:00:00-07:00"));
    assert!(is_current(morning, "2026-12-25T16:29:59-07:00"));
    assert!(!is_current(morning, "2026-12-25T16:30:00-07:00"));
}

#[test]
fn yesterdays_report_does_not_apply_this_morning() {
    // At 4 AM the page still shows yesterday's number, until staff update it.
    assert!(!is_current(
        "2026-12-24T12:32:00-07:00",
        "2026-12-25T04:00:00-07:00"
    ));
    assert!(is_current(
        "2026-12-24T16:30:00-07:00",
        "2026-12-25T04:00:00-07:00"
    ));
}

#[test]
fn the_reset_follows_local_time_when_the_clocks_change() {
    // Clocks went forward at 2 AM on March 14, so 4:30 PM the day before was at UTC-7.
    assert!(is_current(
        "2027-03-13T16:30:00-07:00",
        "2027-03-14T06:00:00-06:00"
    ));
    assert!(!is_current(
        "2027-03-13T16:29:00-07:00",
        "2027-03-14T06:00:00-06:00"
    ));
}

#[test]
fn a_report_from_the_future_is_not_trusted_beyond_clock_drift() {
    let now = "2026-12-24T06:00:00-07:00";
    assert!(is_current("2026-12-24T06:05:00-07:00", now));
    assert!(!is_current("2026-12-24T06:05:01-07:00", now));
}
