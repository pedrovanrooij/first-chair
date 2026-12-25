//! The requests we send to TP-Link, and how we read its answers.

#![allow(clippy::unwrap_used)]

use first_chair_core::light::Light;
use first_chair_tplink::{Error, parse_state, parse_switched, state_request, switch_request};
use serde_json::{Value, json};

const TOKEN: &str = "made-up-token";
const DEVICE: &str = "made-up-device";

fn passthrough(system: &Value) -> Value {
    json!({
        "method": "passthrough",
        "params": {
            "token": TOKEN,
            "deviceId": DEVICE,
            "requestData": {"system": system},
        }
    })
}

fn state(system: &Value) -> String {
    json!({"error_code": 0, "result": {"responseData": {"system": system}}}).to_string()
}

#[test]
fn requests_match_the_api_documentation() {
    let body = |request: String| serde_json::from_str::<Value>(&request).unwrap();
    assert_eq!(
        body(state_request(TOKEN, DEVICE)),
        passthrough(&json!({"get_sysinfo": null}))
    );
    assert_eq!(
        body(switch_request(TOKEN, DEVICE, Light::On)),
        passthrough(&json!({"set_relay_state": {"state": 1}}))
    );
    assert_eq!(
        body(switch_request(TOKEN, DEVICE, Light::Off)),
        passthrough(&json!({"set_relay_state": {"state": 0}}))
    );
}

#[test]
fn reads_whether_the_light_is_on() {
    for (relay, light) in [(0, Light::Off), (1, Light::On)] {
        let info = json!({"get_sysinfo": {"relay_state": relay, "err_code": 0}});
        assert_eq!(parse_state(&state(&info)), Ok(light));
    }
}

#[test]
fn reads_device_data_sent_as_text() {
    // TP-Link answers with text inside the JSON in some cases, and with plain JSON in others.
    let text = json!({"system": {"get_sysinfo": {"relay_state": 1, "err_code": 0}}}).to_string();
    let response = json!({"error_code": 0, "result": {"responseData": text}}).to_string();
    assert_eq!(parse_state(&response), Ok(Light::On));
}

#[test]
fn confirms_a_switch() {
    assert_eq!(
        parse_switched(&state(&json!({"set_relay_state": {"err_code": 0}}))),
        Ok(())
    );
    assert_eq!(
        parse_switched(&state(&json!({"set_relay_state": {"err_code": -3}}))),
        Err(Error::Rejected { code: -3 })
    );
}

#[test]
fn recognizes_an_invalid_token_by_code_or_by_message() {
    for (code, message) in [
        // TP-Link's real answers to made-up tokens, on 2026-12-25.
        (-20651, "Token expired"),
        (-20652, "Token incorrect"),
        (-20651, ""),
        (-20652, ""),
        (-1, "Invalid Token"),
        (-1, "token is wrong"),
    ] {
        let response = json!({"error_code": code, "msg": message}).to_string();
        assert_eq!(parse_state(&response), Err(Error::TokenInvalid { code }));
        assert_eq!(parse_switched(&response), Err(Error::TokenInvalid { code }));
    }
}

#[test]
fn recognizes_an_offline_light() {
    let response = json!({"error_code": -20571, "msg": "Device is offline"}).to_string();
    assert_eq!(parse_state(&response), Err(Error::Offline));
}

#[test]
fn other_refusals_keep_their_code() {
    let response = json!({"error_code": -10000, "msg": "Something else"}).to_string();
    assert_eq!(
        parse_state(&response),
        Err(Error::Rejected { code: -10000 })
    );
    let info = json!({"get_sysinfo": {"relay_state": 1, "err_code": -1}});
    assert_eq!(
        parse_state(&state(&info)),
        Err(Error::Rejected { code: -1 })
    );
}

#[test]
fn anything_unexpected_is_unreadable_and_never_off() {
    for response in [
        String::new(),
        "<html>Busy</html>".into(),
        "{}".into(),
        json!({"error_code": 0}).to_string(),
        json!({"error_code": 0, "result": {"responseData": "not json"}}).to_string(),
        state(&json!({})),
        state(&json!({"get_sysinfo": {"relay_state": 1}})),
        state(&json!({"get_sysinfo": {"err_code": 0}})),
        state(&json!({"get_sysinfo": {"err_code": 0, "relay_state": 2}})),
        state(&json!({"get_sysinfo": {"err_code": 0, "relay_state": null}})),
    ] {
        assert_eq!(parse_state(&response), Err(Error::Unreadable), "{response}");
    }
    assert_eq!(parse_switched(&state(&json!({}))), Err(Error::Unreadable));
}
