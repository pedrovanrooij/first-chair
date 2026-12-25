//! Brundage Mountain, Idaho.

use crate::{ReadError, Resort};
use first_chair_core::reading::Reading;
use jiff::civil::time;

pub(crate) const RESORT: Resort = Resort {
    id: "brundage",
    report_url: "https://brundage.com/on-the-mountain/snow-report/",
    resets_at: time(16, 30, 0, 0),
    read,
};

fn read(_page: &str) -> Result<Reading, ReadError> {
    Err(ReadError::Missing("everything"))
}
