//! Cloudflare Worker entry point.
//!
//! This crate only connects Cloudflare to the other crates. Decisions belong in
//! `first-chair-core`. The code that needs the Workers runtime is here and tested by `e2e/`.
//! Everything else is in [`check`].

pub mod check;

use check::{Entry, describe, start};
use first_chair_resorts::{RESORTS, Resort};
use futures_util::future::{Either, select};
use std::{pin::pin, time::Duration};
use worker::{
    Delay, Env, Fetch, Headers, Request, RequestInit, ScheduleContext, ScheduledEvent,
    console_error, console_log, event,
};

const FETCH_TIMEOUT: Duration = Duration::from_secs(10);

#[event(scheduled)]
async fn scheduled(event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    // Cloudflare sends whole milliseconds as a float; the cast saturates instead of wrapping.
    #[allow(clippy::cast_possible_truncation)]
    let scheduled_ms = event.schedule() as i64;
    let now = match start(scheduled_ms) {
        Ok(now) => now,
        Err(entry) => return log(&entry),
    };
    for resort in RESORTS {
        let page = fetch_report(resort, &env).await;
        log(&describe(
            resort,
            page.as_deref().map_err(String::as_str),
            now,
        ));
    }
}

fn log(entry: &Entry) {
    if entry.is_error {
        console_error!("{}", entry.details);
    } else {
        console_log!("{}", entry.details);
    }
}

/// Fetches the text of a resort's report, or says why it could not.
async fn fetch_report(resort: &Resort, env: &Env) -> Result<String, String> {
    let url = report_url(resort, env)?;
    match select(pin!(fetch_text(&url)), pin!(Delay::from(FETCH_TIMEOUT))).await {
        Either::Left((page, _)) => page,
        Either::Right(_) => Err(format!(
            "no answer within {} seconds",
            FETCH_TIMEOUT.as_secs()
        )),
    }
}

async fn fetch_text(url: &str) -> Result<String, String> {
    let headers = Headers::new();
    headers
        .set("User-Agent", "Mozilla/5.0 (compatible; snow-report-reader)")
        .map_err(|error| error.to_string())?;
    let mut init = RequestInit::new();
    init.with_headers(headers);
    let request = Request::new_with_init(url, &init).map_err(|error| error.to_string())?;
    let mut response = Fetch::Request(request)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    if response.status_code() != 200 {
        return Err(format!("HTTP {}", response.status_code()));
    }
    response.text().await.map_err(|error| error.to_string())
}

/// The end-to-end tests set `TEST_SITE` to read reports from a stand-in site.
fn report_url(resort: &Resort, env: &Env) -> Result<String, String> {
    let Ok(test_site) = env.var("TEST_SITE") else {
        return Ok(resort.report_url.into());
    };
    let url = worker::Url::parse(resort.report_url).map_err(|error| error.to_string())?;
    Ok(format!("{}{}", test_site, url.path()))
}
