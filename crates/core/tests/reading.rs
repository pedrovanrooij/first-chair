//! Which snow reports we believe, and for how long.

#![allow(clippy::unwrap_used)]

use first_chair_core::reading::{Inches, Reading};
use jiff::{SignedDuration, Timestamp};

const MAX_AGE: SignedDuration = SignedDuration::from_hours(18);

fn is_fresh(reported_at: &str, now: &str) -> bool {
    let reading = Reading {
        new_snow: Inches::new(3.0).unwrap(),
        reported_at: reported_at.parse().unwrap(),
    };
    reading.is_fresh(now.parse::<Timestamp>().unwrap(), MAX_AGE)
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
fn a_report_is_fresh_up_to_its_maximum_age() {
    assert!(is_fresh("2026-12-24T12:00:00Z", "2026-12-24T12:00:00Z"));
    assert!(is_fresh("2026-12-24T12:00:00Z", "2026-12-25T06:00:00Z"));
    assert!(!is_fresh("2026-12-24T12:00:00Z", "2026-12-25T06:00:01Z"));
}

#[test]
fn a_report_from_the_future_is_not_trusted_beyond_clock_drift() {
    assert!(is_fresh("2026-12-24T12:05:00Z", "2026-12-24T12:00:00Z"));
    assert!(!is_fresh("2026-12-24T12:05:01Z", "2026-12-24T12:00:00Z"));
}
