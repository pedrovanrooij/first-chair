//! When the light should be on.

#![allow(clippy::unwrap_used)]

use first_chair_core::{
    light::{Light, change, wanted},
    reading::{Inches, Reading},
};
use jiff::Timestamp;

fn at(rfc3339: &str) -> Timestamp {
    rfc3339.parse().unwrap()
}

fn report(inches: f64, reported_at: &str) -> Reading {
    Reading {
        new_snow: Inches::new(inches).unwrap(),
        reported_at: at(reported_at),
    }
}

const MORNING: &str = "2026-12-26T05:30:00-07:00";

#[test]
fn the_light_is_on_from_the_threshold_up() {
    for (inches, light) in [
        (0.0, Light::Off),
        (2.9, Light::Off),
        (3.0, Light::On),
        (3.1, Light::On),
    ] {
        assert_eq!(
            wanted(Some(report(inches, MORNING)), Inches::new(3.0), at(MORNING)),
            Some(light),
            "{inches} inches"
        );
    }
}

#[test]
fn a_report_from_an_earlier_day_keeps_the_light_off() {
    let threshold = Inches::new(3.0);
    let now = at("2026-12-26T04:00:00-07:00");
    for reported_at in [
        "2026-12-25T09:39:00-07:00",
        "2026-12-25T23:59:00-07:00",
        "2025-12-26T04:00:00-07:00",
    ] {
        let wanted = wanted(Some(report(8.0, reported_at)), threshold, now);
        assert_eq!(wanted, Some(Light::Off), "reported at {reported_at}");
    }
}

#[test]
fn a_report_counts_from_midnight_mountain_time_until_the_day_ends() {
    let threshold = Inches::new(3.0);
    for (reported_at, now) in [
        ("2026-12-26T00:00:00-07:00", "2026-12-26T04:00:00-07:00"),
        // 5 PM is already the next day in UTC.
        ("2026-12-26T09:39:00-07:00", "2026-12-26T17:00:00-07:00"),
        ("2027-04-10T00:00:00-06:00", "2027-04-10T17:00:00-06:00"),
    ] {
        let wanted = wanted(Some(report(8.0, reported_at)), threshold, at(now));
        assert_eq!(wanted, Some(Light::On), "reported at {reported_at}");
    }
}

#[test]
fn without_a_usable_reading_the_light_stays_as_it_is() {
    assert_eq!(wanted(None, Inches::new(3.0), at(MORNING)), None);
}

#[test]
fn without_a_threshold_the_light_stays_as_it_is() {
    assert_eq!(wanted(Some(report(20.0, MORNING)), None, at(MORNING)), None);
    let yesterday = report(20.0, "2026-12-25T09:39:00-07:00");
    assert_eq!(wanted(Some(yesterday), None, at(MORNING)), None);
}

#[test]
fn a_command_is_needed_only_when_the_light_is_wrong() {
    assert_eq!(change(Light::Off, Some(Light::On)), Some(Light::On));
    assert_eq!(change(Light::On, Some(Light::Off)), Some(Light::Off));
    assert_eq!(change(Light::On, Some(Light::On)), None);
    assert_eq!(change(Light::Off, Some(Light::Off)), None);
    assert_eq!(change(Light::On, None), None);
    assert_eq!(change(Light::Off, None), None);
}
