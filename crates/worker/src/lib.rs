//! Cloudflare Worker entry point.
//!
//! This crate only connects Cloudflare to the other crates. Decisions belong in
//! `first-chair-core`.

use first_chair_core::schedule::is_check_time;
use jiff::Timestamp;
use worker::{Env, ScheduleContext, ScheduledEvent, console_log, event};

/// Does one scheduled run and returns what happened, for the log.
#[must_use]
pub fn run(scheduled_ms: i64) -> &'static str {
    match Timestamp::from_millisecond(scheduled_ms) {
        Err(_) => "error: invalid scheduled time",
        Ok(at) if !is_check_time(at) => "skipped: outside window",
        Ok(_) => "check: no resorts yet",
    }
}

#[event(scheduled)]
async fn scheduled(event: ScheduledEvent, _env: Env, _ctx: ScheduleContext) {
    // Cloudflare sends whole milliseconds as a float; the cast saturates instead of wrapping.
    #[allow(clippy::cast_possible_truncation)]
    let scheduled_ms = event.schedule() as i64;
    console_log!("{}", run(scheduled_ms));
}
