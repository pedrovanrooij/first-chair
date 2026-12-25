//! Which amounts of new snow we believe.

#![allow(clippy::unwrap_used)]

use first_chair_core::reading::Inches;
#[test]
fn believable_amounts_are_accepted() {
    for inches in [0.0, 0.5, 6.0, 72.0] {
        assert_eq!(Inches::new(inches).map(Inches::get), Some(inches));
    }
}

#[test]
fn impossible_amounts_are_rejected() {
    // 72 inches in a day would be close to the US record, so more means we misread the page.
    for inches in [-0.1, 72.1, f64::NAN, f64::INFINITY] {
        assert_eq!(Inches::new(inches), None, "{inches}");
    }
}
