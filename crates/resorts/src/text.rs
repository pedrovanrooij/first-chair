//! Small helpers for reading values out of a page.
//!
//! A full HTML parser would use more of the 10 ms of CPU time the free plan allows.

use first_chair_core::reading::Inches;

/// The text after the first `start`, up to the next `end`.
pub(crate) fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(start)?;
    rest.split_once(end).map(|(found, _)| found)
}

/// Reads a whole value like `4”`. The inch mark is required, so centimeters never pass as inches.
pub(crate) fn inches(text: &str) -> Option<Inches> {
    const MARKS: [&str; 6] = ["\"", "”", "″", "&#8221;", "&#8243;", "&quot;"];
    let text = text.trim();
    let number = MARKS.iter().find_map(|mark| text.strip_suffix(mark))?;
    Inches::new(number.trim_end().parse().ok()?)
}
