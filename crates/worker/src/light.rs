//! What happened to a light, as a line for the log, and the names of its settings.

use crate::check::Entry;
use first_chair_core::{light::Light, reading::Inches};
use first_chair_tplink::Error;
use serde_json::{Value, json};

/// The secret that holds the TP-Link access token.
pub const TOKEN_SECRET: &str = "TPLINK_TOKEN";

/// Why we could not read or switch a light.
#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    /// This secret is not set in Cloudflare, or is blank.
    SecretMissing(String),
    /// The threshold variable is not set in Cloudflare, or is blank.
    ThresholdMissing(String),
    /// The threshold variable is not a number of inches above zero.
    ThresholdInvalid {
        /// The variable.
        name: String,
        /// What it says.
        value: String,
    },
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
    setting("TPLINK_DEVICE_ID", resort)
}

/// The name of the variable with a resort's threshold, in inches.
#[must_use]
pub fn threshold_variable(resort: &str) -> String {
    setting("SNOW_THRESHOLD_INCHES", resort)
}

fn setting(kind: &str, resort: &str) -> String {
    format!("{kind}_{}", resort.to_ascii_uppercase().replace('-', "_"))
}

/// Cleans up a secret's value.
///
/// # Errors
///
/// Returns [`Failure::SecretMissing`] if it is not set or blank.
pub fn secret(name: &str, value: Option<String>) -> Result<String, Failure> {
    cleaned(value).ok_or_else(|| Failure::SecretMissing(name.into()))
}

/// Reads a threshold.
///
/// # Errors
///
/// Returns an error if it is missing, or not a believable number of inches above zero. We never
/// fall back to a default, because the light would then follow a number nobody chose.
pub fn threshold(name: &str, value: Option<String>) -> Result<Inches, Failure> {
    let value = cleaned(value).ok_or_else(|| Failure::ThresholdMissing(name.into()))?;
    value
        .parse()
        .ok()
        .and_then(Inches::new)
        .filter(|inches| inches.get() > 0.0)
        .ok_or(Failure::ThresholdInvalid {
            name: name.into(),
            value,
        })
}

fn cleaned(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// The light changed.
#[must_use]
pub fn switched(resort: &str, light: Light) -> Entry {
    Entry::info(json!({"event": "light_switched", "resort": resort, "light": name(light)}))
}

/// The light was already right, or there was nothing to act on.
#[must_use]
pub fn unchanged(resort: &str, light: Light) -> Entry {
    Entry::info(json!({"event": "light_unchanged", "resort": resort, "light": name(light)}))
}

/// Something went wrong. Each kind has its own event, so each can have its own alert.
#[must_use]
pub fn failed(resort: &str, failure: &Failure) -> Entry {
    let mut details = match failure {
        Failure::SecretMissing(name) => json!({"event": "secret_missing", "name": name}),
        Failure::ThresholdMissing(name) => json!({"event": "threshold_missing", "name": name}),
        Failure::ThresholdInvalid { name, value } => {
            json!({"event": "threshold_invalid", "name": name, "value": value})
        }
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
