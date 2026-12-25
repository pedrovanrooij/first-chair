//! Brundage's "Fresh Snow Since 4:30 PM" at Base.

#![allow(clippy::unwrap_used)]

use first_chair_core::reading::Reading;
use first_chair_resorts::{RESORTS, ReadError};
use jiff::Timestamp;

const SAMPLE: &str = include_str!("samples/brundage-2026-12-24.html");
const BASE: &str = "Base\n            (6,050&#039;)</h2>";
const FRESH: &str = "<span>Since 4:30 PM</span>\n            <span class=\"snow-fall\">0”</span>";

fn read(page: &str) -> Result<Reading, ReadError> {
    let resort = RESORTS.iter().find(|r| r.id == "brundage").unwrap();
    (resort.read)(page)
}

/// The sample, with Base's fresh snow showing `value`. Lakeview keeps showing 0.
fn with_fresh_snow(value: &str) -> String {
    let (before, base) = SAMPLE.split_at(SAMPLE.find(BASE).unwrap());
    assert!(base.contains(FRESH));
    let changed = FRESH.replace("0”", value);
    format!("{before}{}", base.replacen(FRESH, &changed, 1))
}

fn inches(page: &str) -> f64 {
    read(page).unwrap().new_snow.get()
}

fn assert_inches(page: &str, expected: f64) {
    let found = inches(page);
    assert!((found - expected).abs() < 1e-9, "{found} is not {expected}");
}

#[test]
fn the_saved_page_has_no_new_snow_and_its_update_time() {
    assert_inches(SAMPLE, 0.0);
    assert_eq!(
        read(SAMPLE).unwrap().reported_at,
        "2026-12-24T12:32:00-07:00".parse::<Timestamp>().unwrap()
    );
}

#[test]
fn new_snow_comes_from_base_and_not_lakeview() {
    assert_inches(&with_fresh_snow("7”"), 7.0);
    assert_inches(&with_fresh_snow("10.5”"), 10.5);
    let (base, lakeview) = SAMPLE.split_at(SAMPLE.rfind(FRESH).unwrap());
    let snowy_lakeview = format!("{base}{}", lakeview.replace("0”", "9”"));
    assert_inches(&snowy_lakeview, 0.0);
}

#[test]
fn other_ways_to_write_inches_are_understood() {
    for value in ["4\"", "4″", "4&#8243;", "4&#8221;", "4&quot;", " 4 ” "] {
        assert_inches(&with_fresh_snow(value), 4.0);
    }
}

#[test]
fn a_value_we_do_not_understand_is_an_error_and_never_zero() {
    for value in [
        "", "—", "&#8212;", "TBD", "”", "7", "7 cm", "-1”", "700”", "2-4”", "NaN”",
    ] {
        let error = read(&with_fresh_snow(value)).unwrap_err();
        assert!(
            matches!(
                error,
                ReadError::Unreadable {
                    part: "Base fresh snow",
                    ..
                }
            ),
            "{value:?}: {error}"
        );
    }
}

#[test]
fn a_changed_layout_is_an_error() {
    for (from, to) in [
        ("Base\n            (6,050", "Summit\n            (7,640"),
        (
            "Since 4:30 PM</span>\n            <span class=\"snow-fall\"",
            "Since noon</span>\n            <span class=\"snow-fall\"",
        ),
        ("class=\"snow-fall\"", "class=\"amount\""),
        ("Last Updated", "Updated"),
    ] {
        assert!(SAMPLE.contains(from));
        let error = read(&SAMPLE.replace(from, to)).unwrap_err();
        assert!(matches!(error, ReadError::Missing(_)), "{from}: {error}");
    }
    assert!(matches!(read(""), Err(ReadError::Missing(_))));
}

#[test]
fn the_24_hour_total_never_stands_in_for_a_missing_value() {
    let row = format!(
        "<li>\n            <strong>Fresh Snow</strong>\n            {FRESH}\n        </li>"
    );
    let page = with_fresh_snow("0”");
    let (before, base) = page.split_at(page.find(BASE).unwrap());
    assert!(base.contains(&row));
    let page = format!("{before}{}", base.replacen(&row, "", 1));
    assert_eq!(read(&page), Err(ReadError::Missing("Base fresh snow")));
    let unvalued = FRESH.replace("<span class=\"snow-fall\">0”</span>", "");
    let page = format!("{before}{}", base.replacen(FRESH, &unvalued, 1));
    assert_eq!(read(&page), Err(ReadError::Missing("Base fresh snow")));
}

#[test]
fn the_update_time_uses_the_zone_on_the_page() {
    let summer = SAMPLE.replace("12/24/26 12:32PM MST", "4/10/27 6:05AM MDT");
    assert_eq!(
        read(&summer).unwrap().reported_at,
        "2027-04-10T06:05:00-06:00".parse::<Timestamp>().unwrap()
    );
    for bad in [
        "12/24/26 12:32PM PST",
        "13/40/26 12:32PM MST",
        "yesterday",
        "",
    ] {
        let page = SAMPLE.replace("12/24/26 12:32PM MST", bad);
        assert!(
            matches!(
                read(&page),
                Err(ReadError::Unreadable {
                    part: "update time",
                    ..
                })
            ),
            "{bad:?}"
        );
    }
}
