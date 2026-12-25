//! What each check logs about the light, and where its secrets come from.

#![allow(clippy::unwrap_used)]

use first_chair_core::light::Light;
use first_chair_resorts::RESORTS;
use first_chair_tplink::Error;
use first_chair_worker::light::{Failure, device_id_secret, failed, secret, switched, unchanged};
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
