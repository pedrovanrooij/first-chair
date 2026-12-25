//! Decision logic for First Chair.
//!
//! Everything here is pure: callers pass in the time and the readings, and get a decision back.
//! That keeps the rules testable without a network, a clock or Cloudflare.

pub mod light;
pub mod reading;
pub mod schedule;
