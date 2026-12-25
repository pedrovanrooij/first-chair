//! Rules every resort follows.

use first_chair_core::reading::Inches;
use first_chair_resorts::{RESORTS, ReadError};
use std::collections::HashSet;

#[test]
fn every_resort_is_set_up_properly() {
    let mut ids = HashSet::new();
    for resort in RESORTS {
        assert!(ids.insert(resort.id), "{} is listed twice", resort.id);
        assert!(
            !resort.id.is_empty()
                && resort
                    .id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{}",
            resort.id
        );
        assert!(resort.report_url.starts_with("https://"), "{}", resort.id);
        assert!(
            resort.light_on_from > 0.0 && Inches::new(resort.light_on_from).is_some(),
            "{}",
            resort.id
        );
    }
}

#[test]
fn thresholds_are_the_ones_we_chose() {
    let chosen: Vec<_> = RESORTS.iter().map(|r| (r.id, r.light_on_from)).collect();
    assert_eq!(chosen, [("brundage", 3.0)]);
}

#[test]
fn no_resort_reads_an_error_page_as_a_report() {
    for resort in RESORTS {
        for page in ["", "<html><body>Error 503</body></html>"] {
            assert!((resort.read)(page).is_err(), "{}", resort.id);
        }
    }
}

#[test]
fn errors_say_what_went_wrong() {
    assert_eq!(ReadError::Missing("date").to_string(), "date is missing");
    let error = ReadError::Unreadable {
        part: "date",
        found: "soon".into(),
    };
    assert_eq!(error.to_string(), "date is unreadable: \"soon\"");
}
