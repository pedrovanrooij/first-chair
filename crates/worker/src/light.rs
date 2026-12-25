//! What happened to a light, as a line for the log, and the names of its secrets.

use crate::check::Entry;
use first_chair_core::light::Light;
use first_chair_tplink::Error;
use serde_json::{Value, json};

/// The secret that holds the TP-Link access token.
pub const TOKEN_SECRET: &str = "TPLINK_TOKEN";

/// Why we could not read or switch a light.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// This secret is not set in Cloudflare, or is blank.
    SecretMissing(String),
    /// TP-Link did not answer, or answered with an HTTP error.
    Unavailable(String),
    /// TP-Link answered, but not with what we asked for.
    TpLink(Error),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::TpLink(error)
    }
}

/// The name of the secret with the `deviceId` of a resort's light.
#[must_use]
pub fn device_id_secret(resort: &str) -> String {
    format!(
        "TPLINK_DEVICE_ID_{}",
        resort.to_ascii_uppercase().replace('-', "_")
    )
}

/// Cleans up a secret's value.
///
/// # Errors
///
/// Returns [`Failure::SecretMissing`] if it is not set or blank.
pub fn secret(name: &str, value: Option<String>) -> Result<String, Failure> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| Failure::SecretMissing(name.into()))
}

/// The light changed.
#[must_use]
pub fn switched(resort: &str, light: Light) -> Entry {
    Entry::info(json!({"event": "light_switched", "resort": resort, "light": name(light)}))
}

/// The light was already right, or there was no reading to act on.
#[must_use]
pub fn unchanged(resort: &str, light: Light) -> Entry {
    Entry::info(json!({"event": "light_unchanged", "resort": resort, "light": name(light)}))
}

/// Something went wrong. Each kind has its own event, so each can have its own alert.
#[must_use]
pub fn failed(resort: &str, failure: &Failure) -> Entry {
    let mut details = match failure {
        Failure::SecretMissing(name) => json!({"event": "secret_missing", "name": name}),
        Failure::Unavailable(error) => json!({"event": "tplink_unavailable", "error": error}),
        Failure::TpLink(Error::TokenInvalid { code }) => {
            json!({"event": "tplink_token_invalid", "code": code})
        }
        Failure::TpLink(Error::Offline) => json!({"event": "light_offline"}),
        Failure::TpLink(Error::Rejected { code }) => {
            json!({"event": "tplink_rejected", "code": code})
        }
        Failure::TpLink(Error::Unreadable) => json!({"event": "tplink_unreadable"}),
    };
    details["resort"] = Value::from(resort);
    Entry::error(details)
}

fn name(light: Light) -> &'static str {
    match light {
        Light::On => "on",
        Light::Off => "off",
    }
}
