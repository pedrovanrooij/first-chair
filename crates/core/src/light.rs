//! Whether the light should be on.

use crate::{
    reading::{Inches, Reading},
    schedule::is_same_day,
};
use jiff::Timestamp;

/// The state of a light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    /// Shining.
    On,
    /// Dark.
    Off,
}

/// Decides what the light should be at `now`: on from `threshold` inches of new snow up.
///
/// A report from an earlier day still shows that day's snow, so it keeps the light off.
///
/// Without a reading or a threshold, returns `None`: leave the light as it is.
#[must_use]
pub fn wanted(report: Option<Reading>, threshold: Option<Inches>, now: Timestamp) -> Option<Light> {
    let (report, threshold) = (report?, threshold?);
    let is_current = is_same_day(report.reported_at, now);
    Some(if is_current && report.new_snow >= threshold {
        Light::On
    } else {
        Light::Off
    })
}

/// Returns the command to send, if the light is not what we want.
#[must_use]
pub fn change(current: Light, wanted: Option<Light>) -> Option<Light> {
    wanted.filter(|wanted| *wanted != current)
}
