//! Snow report readers. Each resort gets one module, added with the `onboard-resort` skill.
//!
//! Readers turn the text of a report into a [`Reading`]. They never send requests.

mod brundage;
mod text;

use first_chair_core::reading::Reading;
use jiff::civil::Time;
use std::fmt;

/// A resort we track.
#[derive(Debug)]
pub struct Resort {
    /// Short name for logs and settings: lowercase letters, digits and dashes.
    pub id: &'static str,
    /// Where the snow report is.
    pub report_url: &'static str,
    /// When the resort starts counting new snow each day, in Mountain Time.
    pub resets_at: Time,
    /// The light is on from this many inches of new snow.
    pub light_on_from: f64,
    /// Reads the text of the report.
    pub read: fn(&str) -> Result<Reading, ReadError>,
}

/// Every resort we track.
pub const RESORTS: &[Resort] = &[brundage::RESORT];

/// Why a report could not be read. Never treat this as "no new snow".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadError {
    /// The page no longer has this part, so its layout probably changed.
    Missing(&'static str),
    /// This part is there, but we don't understand what it says.
    Unreadable {
        /// Which part.
        part: &'static str,
        /// What it says.
        found: String,
    },
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(part) => write!(f, "{part} is missing"),
            Self::Unreadable { part, found } => write!(f, "{part} is unreadable: {found:?}"),
        }
    }
}

impl std::error::Error for ReadError {}
