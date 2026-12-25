//! Whether the light should be on.

use crate::reading::Inches;

/// The state of a light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    /// Shining.
    On,
    /// Dark.
    Off,
}

/// Decides what the light should be: on from `threshold` inches of new snow up.
///
/// Without a reading, returns `None`: leave the light as it is.
#[must_use]
pub fn wanted(new_snow: Option<Inches>, threshold: f64) -> Option<Light> {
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
