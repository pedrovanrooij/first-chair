//! What each check logs about the light, and where its secrets come from.

#![allow(clippy::unwrap_used)]

use first_chair_core::{light::Light, reading::Inches};
use first_chair_resorts::RESORTS;
use first_chair_tplink::Error;
use first_chair_worker::light::{
    Failure, device_id_secret, failed, secret, switched, threshold, threshold_variable, unchanged,
};
use serde_json::json;

#[test]
fn changes_and_non_changes_are_logged() {
    let entry = switched("test-hill", Light::On);
    assert!(!entry.is_error);
    assert_eq!(
        entry.details,
        json!({"event": "light_switched", "resort": "test-hill", "light": "on"})
    );
    let entry = unchanged("test-hill", Light::Off);
    assert!(!entry.is_error);
    assert_eq!(
        entry.details,
        json!({"event": "light_unchanged", "resort": "test-hill", "light": "off"})
    );
}

#[test]
fn each_failure_is_an_error_with_its_own_name() {
    for (failure, details) in [
        (
            Failure::from(Error::TokenInvalid { code: -20651 }),
            json!({"event": "tplink_token_invalid", "resort": "test-hill", "code": -20651}),
        ),
        (
            Failure::from(Error::Offline),
            json!({"event": "light_offline", "resort": "test-hill"}),
        ),
        (
            Failure::from(Error::Rejected { code: -1 }),
            json!({"event": "tplink_rejected", "resort": "test-hill", "code": -1}),
        ),
        (
            Failure::from(Error::Unreadable),
            json!({"event": "tplink_unreadable", "resort": "test-hill"}),
        ),
        (
            Failure::Unavailable("HTTP 503".into()),
            json!({"event": "tplink_unavailable", "resort": "test-hill", "error": "HTTP 503"}),
        ),
        (
            Failure::ThresholdMissing("NAME".into()),
            json!({"event": "threshold_missing", "resort": "test-hill", "name": "NAME"}),
        ),
        (
            Failure::ThresholdInvalid {
                name: "NAME".into(),
                value: "three".into(),
            },
            json!({
                "event": "threshold_invalid",
                "resort": "test-hill",
                "name": "NAME",
                "value": "three",
            }),
        ),
        (
            Failure::SecretMissing("TPLINK_TOKEN".into()),
            json!({"event": "secret_missing", "resort": "test-hill", "name": "TPLINK_TOKEN"}),
        ),
    ] {
        let entry = failed("test-hill", &failure);
        assert!(entry.is_error, "{failure:?}");
        assert_eq!(entry.details, details);
    }
}

#[test]
fn secrets_are_trimmed_and_blank_ones_are_missing() {
    // Pasting a secret into a terminal often adds a line break.
    assert_eq!(secret("NAME", Some("abc\n".into())), Ok("abc".into()));
    for blank in [None, Some(String::new()), Some(" \n".into())] {
        assert_eq!(
            secret("NAME", blank),
            Err(Failure::SecretMissing("NAME".into()))
        );
    }
}

#[test]
fn every_resort_has_its_own_light() {
    assert_eq!(device_id_secret("brundage"), "TPLINK_DEVICE_ID_BRUNDAGE");
    assert_eq!(device_id_secret("big-sky"), "TPLINK_DEVICE_ID_BIG_SKY");
}

#[test]
fn every_resort_has_its_own_threshold() {
    assert_eq!(
        threshold_variable("big-sky"),
        "SNOW_THRESHOLD_INCHES_BIG_SKY"
    );
}

#[test]
fn thresholds_are_inches_above_zero() {
    for (value, inches) in [("3", 3.0), (" 4.5\n", 4.5), ("0.1", 0.1), ("72", 72.0)] {
        assert_eq!(
            threshold("NAME", Some(value.into())),
            Ok(Inches::new(inches).unwrap()),
            "{value:?}"
        );
    }
    // Zero would keep the light on forever.
    for value in ["0", "-3", "73", "three", "3 inches", "NaN", "3,5"] {
        assert_eq!(
            threshold("NAME", Some(value.into())),
            Err(Failure::ThresholdInvalid {
                name: "NAME".into(),
                value: value.into(),
            }),
            "{value:?}"
        );
    }
    for blank in [None, Some(" ".into())] {
        assert_eq!(
            threshold("NAME", blank),
            Err(Failure::ThresholdMissing("NAME".into()))
        );
    }
}

#[test]
fn deploying_keeps_the_thresholds_set_in_cloudflare() {
    let config = include_str!("../../../wrangler.jsonc");
    assert!(config.contains("\"keep_vars\": true"));
    // A value here would replace the one in Cloudflare at every deployment.
    assert!(!config.contains("SNOW_THRESHOLD_INCHES_"));
}

#[test]
fn deploying_requires_every_secret() {
    let config = include_str!("../../../wrangler.jsonc");
    let required = config.split("\"required\": [").nth(1).unwrap();
    let required = required.split(']').next().unwrap();
    assert!(required.contains("\"TPLINK_TOKEN\""));
    for resort in RESORTS {
        let name = device_id_secret(resort.id);
        assert!(required.contains(&format!("\"{name}\"")), "{name}");
    }
}
