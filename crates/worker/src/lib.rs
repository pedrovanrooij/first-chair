//! Cloudflare Worker entry point.
//!
//! This crate only connects Cloudflare to the other crates. Decisions belong in
//! `first-chair-core`. The code that needs the Workers runtime is here and tested by `e2e/`.
//! Everything else is in [`check`] and [`light`].

pub mod check;
pub mod light;

use check::{Entry, describe, start};
use first_chair_core::{
    light::{Light, change, wanted},
    reading::Inches,
    schedule::Run,
};
use first_chair_resorts::{RESORTS, Resort};
use first_chair_tplink::{ENDPOINT, parse_state, parse_switched, state_request, switch_request};
use futures_util::future::{Either, select};
use jiff::Timestamp;
use light::{
    Failure, TOKEN_SECRET, device_id_secret, failed, secret, switched, threshold,
    threshold_variable, unchanged,
};
use std::{pin::pin, time::Duration};
use worker::{
    Delay, Env, Fetch, Method, Request, RequestInit, ScheduleContext, ScheduledEvent, Url,
    console_error, console_log, event, wasm_bindgen::JsValue,
};

const FETCH_TIMEOUT: Duration = Duration::from_secs(10);

#[event(scheduled)]
async fn scheduled(event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    // Cloudflare sends whole milliseconds as a float; the cast saturates instead of wrapping.
    #[allow(clippy::cast_possible_truncation)]
    let scheduled_ms = event.schedule() as i64;
    let (now, run) = match start(scheduled_ms) {
        Ok(started) => started,
        Err(entry) => return log(&entry),
    };
    for resort in RESORTS {
        let wanted = match run {
            Run::CheckSnow => check_snow(resort, now, &env).await,
            Run::SwitchOff => Some(Light::Off),
        };
        log(&update_light(resort, wanted, &env)
            .await
            .unwrap_or_else(|failure| failed(resort.id, &failure)));
    }
}

/// Reads the snow report and the threshold, and decides what the light should be.
async fn check_snow(resort: &Resort, now: Timestamp, env: &Env) -> Option<Light> {
    let page = fetch(resort.report_url, RequestInit::new(), env).await;
    let (entry, reading) = describe(resort, page.as_deref().map_err(String::as_str));
    log(&entry);
    let threshold = read_threshold(resort, env)
        .inspect_err(|failure| log(&failed(resort.id, failure)))
        .ok();
    wanted(reading, threshold, now)
}

fn read_threshold(resort: &Resort, env: &Env) -> Result<Inches, Failure> {
    let name = threshold_variable(resort.id);
    let value = env.var(&name).ok().map(|value| value.to_string());
    threshold(&name, value)
}

fn log(entry: &Entry) {
    if entry.is_error {
        console_error!("{}", entry.details);
    } else {
        console_log!("{}", entry.details);
    }
}

/// Reads the light and switches it if needed.
///
/// This happens even without a reading, so that an invalid token is noticed at the next check
/// instead of on the next powder day.
async fn update_light(resort: &Resort, wanted: Option<Light>, env: &Env) -> Result<Entry, Failure> {
    let read_secret = |name: &str| secret(name, env.secret(name).ok().map(|s| s.to_string()));
    let token = read_secret(TOKEN_SECRET)?;
    let device_id = read_secret(&device_id_secret(resort.id))?;

    let current = parse_state(&ask_tplink(state_request(&token, &device_id), env).await?)?;
    let Some(light) = change(current, wanted) else {
        return Ok(unchanged(resort.id, current));
    };
    parse_switched(&ask_tplink(switch_request(&token, &device_id, light), env).await?)?;
    Ok(switched(resort.id, light))
}

async fn ask_tplink(body: String, env: &Env) -> Result<String, Failure> {
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_body(Some(JsValue::from_str(&body)));
    fetch(ENDPOINT, init, env)
        .await
        .map_err(Failure::Unavailable)
}

/// Sends a request and returns the text of the answer, or says why there is none.
async fn fetch(url: &str, init: RequestInit, env: &Env) -> Result<String, String> {
    init.headers
        .set("User-Agent", "Mozilla/5.0 (compatible; snow-report-reader)")
        .map_err(|error| error.to_string())?;
    let request =
        Request::new_with_init(&address(url, env)?, &init).map_err(|error| error.to_string())?;
    let answer = async {
        let mut response = Fetch::Request(request)
            .send()
            .await
            .map_err(|error| error.to_string())?;
        if response.status_code() != 200 {
            return Err(format!("HTTP {}", response.status_code()));
        }
        response.text().await.map_err(|error| error.to_string())
    };
    match select(pin!(answer), pin!(Delay::from(FETCH_TIMEOUT))).await {
        Either::Left((text, _)) => text,
        Either::Right(_) => Err(format!(
            "no answer within {} seconds",
            FETCH_TIMEOUT.as_secs()
        )),
    }
}

/// The end-to-end tests set `TEST_SITE` to a stand-in for every site we contact.
fn address(url: &str, env: &Env) -> Result<String, String> {
    let Ok(test_site) = env.var("TEST_SITE") else {
        return Ok(url.into());
    };
    let url = Url::parse(url).map_err(|error| error.to_string())?;
    Ok(format!("{test_site}{}", url.path()))
}
