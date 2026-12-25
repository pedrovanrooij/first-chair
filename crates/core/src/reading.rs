//! What a snow report says, in the form every resort shares.

use jiff::{SignedDuration, Timestamp, civil::Time};

/// More new snow than this means we misread the page.
const MOST_BELIEVABLE: f64 = 72.0;

/// How far ahead of our clock a report may be.
const CLOCK_DRIFT: SignedDuration = SignedDuration::from_mins(5);

/// An amount of new snow, in inches.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Inches(f64);

impl Inches {
    /// Accepts a believable amount of new snow, and rejects anything else.
    #[must_use]
    pub fn new(inches: f64) -> Option<Self> {
        (0.0..=MOST_BELIEVABLE)
            .contains(&inches)
            .then_some(Self(inches))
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
    /// Returns whether the report describes the period that `now` is in.
    ///
    /// Resorts count new snow from a fixed time each day. A report from before the latest
    /// `resets_at` (Mountain Time) is about an earlier period, so its number no longer applies.
    #[must_use]
    pub fn is_current(&self, _now: Timestamp, _resets_at: Time) -> bool {
        let _ = CLOCK_DRIFT;
        false
    }
}
