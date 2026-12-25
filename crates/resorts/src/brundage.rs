//! Brundage Mountain, Idaho: "Fresh Snow Since 4:30 PM" at the base.
//!
//! The page is plain HTML with one block per location. `robots.txt` allows the page but not the
//! site's `/wp-json/` API, so this reads the page.

use crate::{ReadError, Resort, text};
use first_chair_core::reading::{Inches, Reading};
use jiff::{
    Timestamp,
    civil::{DateTime, time},
    tz,
};

pub(crate) const RESORT: Resort = Resort {
    id: "brundage",
    report_url: "https://brundage.com/on-the-mountain/snow-report/",
    resets_at: time(16, 30, 0, 0),
    light_on_from: 3.0,
    read,
};

const SNOW: &str = "Base fresh snow";
const UPDATED: &str = "update time";

fn read(page: &str) -> Result<Reading, ReadError> {
    Ok(Reading {
        new_snow: base_fresh_snow(page)?,
        reported_at: updated(page)?,
    })
}

fn base_fresh_snow(page: &str) -> Result<Inches, ReadError> {
    let base = page
        .split("<div class=\"snow-report-snow-fall\">")
        .skip(1)
        .find(|block| {
            text::between(
                block,
                "<h2 class=\"weather-conditions-widget-title\">",
                "</h2>",
            )
            .is_some_and(|title| title.trim_start().starts_with("Base"))
        })
        .ok_or(ReadError::Missing("Base section"))?;
    // Stay inside this list item, so the 24-hour total can never stand in for a missing value.
    let value = text::between(base, "<span>Since 4:30 PM</span>", "</li>")
        .and_then(|item| text::between(item, "<span class=\"snow-fall\">", "</span>"))
        .ok_or(ReadError::Missing(SNOW))?;
    text::inches(value).ok_or_else(|| ReadError::Unreadable {
        part: SNOW,
        found: value.into(),
    })
}

/// The page gives one update time, next to its trail report.
fn updated(page: &str) -> Result<Timestamp, ReadError> {
    let found = text::between(page, "(Last Updated ", ")").ok_or(ReadError::Missing(UPDATED))?;
    parse_update_time(found).ok_or_else(|| ReadError::Unreadable {
        part: UPDATED,
        found: found.into(),
    })
}

/// Parses a time like `12/24/26 12:32PM MST`.
fn parse_update_time(found: &str) -> Option<Timestamp> {
    let (local, zone) = found.rsplit_once(' ')?;
    let offset = match zone {
        "MST" => tz::offset(-7),
        "MDT" => tz::offset(-6),
        _ => return None,
    };
    let local = DateTime::strptime("%m/%d/%y %I:%M%p", local).ok()?;
    offset.to_timestamp(local).ok()
}
