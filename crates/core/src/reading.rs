//! What a snow report says, in the form every resort shares.

use jiff::Timestamp;

/// More new snow than this means we misread the page.
const MOST_BELIEVABLE: f64 = 72.0;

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
