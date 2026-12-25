//! TP-Link Kasa cloud API: builds requests and reads the answers. The worker sends them.
//!
//! The API is unofficial (ADR 0006). The token travels in the request body, never in the address,
//! so it does not end up in logs of visited addresses.

use first_chair_core::light::Light;
use serde_json::{Value, json};

/// Where every request goes, as a POST with a JSON body.
pub const ENDPOINT: &str = "https://wap.tplinkcloud.com/";

const TOKEN_EXPIRED: i64 = -20651;
const TOKEN_INCORRECT: i64 = -20652;
const DEVICE_OFFLINE: i64 = -20571;

/// Why TP-Link did not do what we asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The access token expired or was never valid. Someone has to replace it.
    TokenInvalid {
        /// TP-Link's error code.
        code: i64,
    },
    /// TP-Link can't reach the plug.
    Offline,
    /// TP-Link or the plug refused for another reason.
    Rejected {
        /// The error code.
        code: i64,
    },
    /// The answer is not in the format we know.
    Unreadable,
}

/// The request that asks whether the light is on.
#[must_use]
pub fn state_request(token: &str, device_id: &str) -> String {
    passthrough(token, device_id, &json!({"get_sysinfo": null}))
}

/// The request that turns the light on or off.
#[must_use]
pub fn switch_request(token: &str, device_id: &str, light: Light) -> String {
    let state = match light {
        Light::On => 1,
        Light::Off => 0,
    };
    passthrough(
        token,
        device_id,
        &json!({"set_relay_state": {"state": state}}),
    )
}

/// Reads the answer to [`state_request`].
///
/// # Errors
///
/// Returns why the state is unknown.
pub fn parse_state(response: &str) -> Result<Light, Error> {
    match answer(response, "get_sysinfo")?["relay_state"].as_i64() {
        Some(1) => Ok(Light::On),
        Some(0) => Ok(Light::Off),
        _ => Err(Error::Unreadable),
    }
}

/// Reads the answer to [`switch_request`].
///
/// # Errors
///
/// Returns why the light may not have changed.
pub fn parse_switched(response: &str) -> Result<(), Error> {
    answer(response, "set_relay_state").map(|_| ())
}

fn passthrough(token: &str, device_id: &str, system: &Value) -> String {
    json!({
        "method": "passthrough",
        "params": {
            "token": token,
            "deviceId": device_id,
            "requestData": {"system": system},
        }
    })
    .to_string()
}

/// Returns the plug's answer to `command`, once TP-Link and the plug both report success.
fn answer(response: &str, command: &str) -> Result<Value, Error> {
    let response: Value = serde_json::from_str(response).map_err(|_| Error::Unreadable)?;
    match response["error_code"].as_i64() {
        Some(0) => {}
        Some(code) => return Err(refusal(code, response["msg"].as_str().unwrap_or_default())),
        None => return Err(Error::Unreadable),
    }
    let data = &response["result"]["responseData"];
    // TP-Link sends the plug's data as JSON or as text that contains JSON.
    let data = match data.as_str() {
        Some(text) => serde_json::from_str(text).map_err(|_| Error::Unreadable)?,
        None => data.clone(),
    };
    let answer = &data["system"][command];
    match answer["err_code"].as_i64() {
        Some(0) => Ok(answer.clone()),
        Some(code) => Err(Error::Rejected { code }),
        None => Err(Error::Unreadable),
    }
}

/// TP-Link does not publish its error codes, so the message also counts for tokens. We do not keep
/// the message, because it could repeat something private.
fn refusal(code: i64, message: &str) -> Error {
    match code {
        TOKEN_EXPIRED | TOKEN_INCORRECT => Error::TokenInvalid { code },
        DEVICE_OFFLINE => Error::Offline,
        _ if message.to_ascii_lowercase().contains("token") => Error::TokenInvalid { code },
        _ => Error::Rejected { code },
    }
}
