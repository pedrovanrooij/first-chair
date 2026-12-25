//! Whether the light should be on.

use crate::{reading::Inches, schedule::is_last_check};
use jiff::Timestamp;

/// The state of a light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    /// Shining.
    On,
    /// Dark.
    Off,
}

/// Decides what the light should be at the check scheduled for `now`.
///
/// `new_snow` is the current reading, if there is one. The light is on from `threshold` inches up.
/// The last check of the day always turns it off. Without a reading, returns `None`: leave the
/// light as it is.
#[must_use]
pub fn wanted(now: Timestamp, new_snow: Option<Inches>, threshold: f64) -> Option<Light> {
    if is_last_check(now) {
        return Some(Light::Off);
    }
    new_snow.map(|snow| {
        if snow.get() >= threshold {
            Light::On
        } else {
            Light::Off
        }
    })
}

/// Returns the command to send, if the light is not what we want.
#[must_use]
pub fn change(current: Light, wanted: Option<Light>) -> Option<Light> {
    wanted.filter(|wanted| *wanted != current)
}
