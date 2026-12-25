//! What a snow report says, in the form every resort shares.

use jiff::{SignedDuration, Timestamp};

/// An amount of new snow, in inches.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Inches(f64);

impl Inches {
    /// Accepts a believable amount of new snow, and rejects anything else.
    #[must_use]
    pub fn new(_inches: f64) -> Option<Self> {
        None
    }

    /// The amount as a number.
    #[must_use]
    pub fn get(self) -> f64 {
        self.0
    }
}

/// One resort's snow report.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    /// New snow over the period the resort reports.
    pub new_snow: Inches,
    /// When the resort last updated the report.
    pub reported_at: Timestamp,
}

impl Reading {
    /// Returns whether the report is recent enough to act on at `now`.
    #[must_use]
    pub fn is_fresh(&self, _now: Timestamp, _max_age: SignedDuration) -> bool {
        false
    }
}
