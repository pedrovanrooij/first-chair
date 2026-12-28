//! The daily schedule in Mountain Time: snow checks from 4:00 AM to 5:00 PM, and the light off at 6:00 PM.

#![allow(clippy::unwrap_used)]

use first_chair_core::schedule::{Run, run_at};
use jiff::{Timestamp, ToSpan};

fn at(rfc3339: &str) -> Option<Run> {
    run_at(rfc3339.parse::<Timestamp>().unwrap())
}

#[test]
fn winter_uses_standard_time() {
    assert_eq!(at("2026-12-24T03:30:00-07:00"), None);
    assert_eq!(at("2026-12-24T03:59:59-07:00"), None);
    assert_eq!(at("2026-12-24T04:00:00-07:00"), Some(Run::CheckSnow));
    assert_eq!(at("2026-12-24T12:00:00-07:00"), Some(Run::CheckSnow));
    assert_eq!(at("2026-12-24T17:00:00-07:00"), Some(Run::CheckSnow));
    assert_eq!(at("2026-12-24T17:30:00-07:00"), None);
    assert_eq!(at("2026-12-24T18:00:00-07:00"), Some(Run::SwitchOff));
    assert_eq!(at("2026-12-24T18:30:00-07:00"), None);
}

#[test]
fn spring_uses_daylight_time() {
    assert_eq!(at("2027-04-10T03:30:00-06:00"), None);
    assert_eq!(at("2027-04-10T04:00:00-06:00"), Some(Run::CheckSnow));
    assert_eq!(at("2027-04-10T17:00:00-06:00"), Some(Run::CheckSnow));
    assert_eq!(at("2027-04-10T17:30:00-06:00"), None);
    assert_eq!(at("2027-04-10T18:00:00-06:00"), Some(Run::SwitchOff));
    assert_eq!(at("2027-04-10T18:30:00-06:00"), None);
}

#[test]
fn a_run_that_starts_late_still_counts() {
    // Cloudflare may start a run a little after its scheduled minute.
    assert_eq!(at("2026-12-24T17:00:59-07:00"), Some(Run::CheckSnow));
    assert_eq!(at("2026-12-24T17:01:00-07:00"), None);
    assert_eq!(at("2026-12-24T18:00:59-07:00"), Some(Run::SwitchOff));
    assert_eq!(at("2026-12-24T18:01:00-07:00"), None);
}

#[test]
fn every_day_has_27_snow_checks_and_one_switch_off_even_when_clocks_change() {
    // Standard time, the spring change, and the fall change.
    for midnight in [
        "2026-12-24T00:00:00-07:00",
        "2027-03-14T00:00:00-07:00",
        "2026-11-01T00:00:00-06:00",
    ] {
        let start: Timestamp = midnight.parse().unwrap();
        let runs: Vec<Run> = (0_i64..46)
            .filter_map(|i| run_at(start.checked_add((i * 30).minutes()).unwrap()))
            .collect();
        let count = |wanted| runs.iter().filter(|run| **run == wanted).count();
        assert_eq!(count(Run::CheckSnow), 27, "day starting {midnight}");
        assert_eq!(count(Run::SwitchOff), 1, "day starting {midnight}");
    }
}
