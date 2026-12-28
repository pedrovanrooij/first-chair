//! What each check writes to the log.

#![allow(clippy::unwrap_used)]

use first_chair_core::{
    reading::{Inches, Reading},
    schedule::Run,
};
use first_chair_resorts::{ReadError, Resort};
use first_chair_worker::check::{Entry, describe, start};
use jiff::Timestamp;
use serde_json::json;

/// Reports 3.5 inches at 5:45 AM, or an error for the page "broken".
const RESORT: Resort = Resort {
    id: "test-hill",
    report_url: "https://example.com/snow",
    read: |page| match page {
        "broken" => Err(ReadError::Missing("snow")),
        _ => Ok(Reading {
            new_snow: Inches::new(3.5).unwrap(),
            reported_at: "2026-12-24T05:45:00-07:00".parse().unwrap(),
        }),
    },
};

fn at(rfc3339: &str) -> Timestamp {
    rfc3339.parse().unwrap()
}

fn entry(is_error: bool, details: serde_json::Value) -> Entry {
    Entry { is_error, details }
}

#[test]
fn runs_start_only_at_their_times() {
    let four = at("2026-12-24T04:00:00-07:00");
    assert_eq!(start(four.as_millisecond()), Ok((four, Run::CheckSnow)));
    let six = at("2026-12-24T18:00:00-07:00");
    assert_eq!(start(six.as_millisecond()), Ok((six, Run::SwitchOff)));
    assert_eq!(
        start(at("2026-12-24T03:30:00-07:00").as_millisecond()),
        Err(entry(false, json!({"event": "outside_window"})))
    );
}

#[test]
fn an_impossible_time_is_an_error() {
    assert_eq!(
        start(i64::MAX),
        Err(entry(true, json!({"event": "invalid_scheduled_time"})))
    );
}

#[test]
fn a_report_is_logged_with_its_numbers() {
    assert_eq!(
        describe(&RESORT, Ok("fine")),
        (
            entry(
                false,
                json!({
                    "event": "snow_report",
                    "resort": "test-hill",
                    "new_snow_inches": 3.5,
                    "reported_at": "2026-12-24T12:45:00Z",
                })
            ),
            Some(Reading {
                new_snow: Inches::new(3.5).unwrap(),
                reported_at: at("2026-12-24T05:45:00-07:00"),
            })
        )
    );
}

#[test]
fn problems_are_errors_that_say_why() {
    assert_eq!(
        describe(&RESORT, Ok("broken")),
        (
            entry(
                true,
                json!({
                    "event": "snow_report_unreadable",
                    "resort": "test-hill",
                    "error": "snow is missing",
                })
            ),
            None
        )
    );
    assert_eq!(
        describe(&RESORT, Err("HTTP 503")),
        (
            entry(
                true,
                json!({
                    "event": "snow_report_unavailable",
                    "resort": "test-hill",
                    "error": "HTTP 503",
                })
            ),
            None
        )
    );
}
