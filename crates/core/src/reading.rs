//! What a snow report says, in the form every resort shares.

use crate::schedule::MOUNTAIN;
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
    pub fn is_current(&self, now: Timestamp, resets_at: Time) -> bool {
        self.reported_at.duration_since(now) <= CLOCK_DRIFT
            && last_occurrence(resets_at, now).is_some_and(|start| self.reported_at >= start)
    }
}

/// The latest moment at or before `now` when Mountain Time clocks showed `time`.
fn last_occurrence(time: Time, now: Timestamp) -> Option<Timestamp> {
    let today = now.to_zoned_datetime(MOUNTAIN.clone()).date();
    [Some(today), today.yesterday().ok()]
        .into_iter()
        .flatten()
        .filter_map(|date| {
            date.to_datetime(time)
                .to_zoned_datetime(MOUNTAIN.clone())
                .ok()
        })
        .map(|start| start.timestamp())
        .find(|start| *start <= now)
}
