//! When the light should be on.

#![allow(clippy::unwrap_used)]

use first_chair_core::{
    light::{Light, change, wanted},
    reading::Inches,
};
use jiff::Timestamp;

const NOON: &str = "2026-12-24T12:00:00-07:00";
const THRESHOLD: f64 = 3.0;

fn at(rfc3339: &str) -> Timestamp {
    rfc3339.parse().unwrap()
}

#[test]
fn the_light_is_on_from_the_threshold_up() {
    for (inches, light) in [
        (0.0, Light::Off),
        (2.9, Light::Off),
        (3.0, Light::On),
        (3.1, Light::On),
    ] {
        assert_eq!(
            wanted(at(NOON), Inches::new(inches), THRESHOLD),
            Some(light),
            "{inches} inches"
        );
    }
}

#[test]
fn without_a_usable_reading_the_light_stays_as_it_is() {
    assert_eq!(wanted(at(NOON), None, THRESHOLD), None);
}

#[test]
fn the_last_check_turns_the_light_off_whatever_the_snow() {
    for five_pm in [
        "2026-12-24T17:00:00-07:00",
        "2026-12-24T17:00:40-07:00",
        "2027-04-02T17:00:00-06:00",
    ] {
        for snow in [None, Inches::new(0.0), Inches::new(20.0)] {
            assert_eq!(
                wanted(at(five_pm), snow, THRESHOLD),
                Some(Light::Off),
                "{five_pm}"
            );
        }
    }
    assert_eq!(
        wanted(
            at("2026-12-24T16:30:00-07:00"),
            Inches::new(20.0),
            THRESHOLD
        ),
        Some(Light::On)
    );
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
