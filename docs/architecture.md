# Architecture

First Chair is one Cloudflare Worker with no public address. A schedule wakes it every 30 minutes.
It reads snow reports, decides whether each light should be on, and tells TP-Link.

**Status:** the whole program works against a stand-in for TP-Link. It is not deployed yet.

## Crates

| Crate | Job | May depend on |
| --- | --- | --- |
| `core` | Decisions: when to check, whether the light should be on | `jiff` only |
| `resorts` | One module per resort: turns a snow report into a reading | `core`, any library except `worker` |
| `tplink` | Speaks the TP-Link Kasa cloud API | `core`, any library except `worker` |
| `worker` | Connects Cloudflare (schedule, network, secrets, logs) to the rest | Everything except `architecture` |
| `architecture` | Tests that enforce this table. Not deployed | `serde`, `serde_json` |

```mermaid
flowchart LR
  worker --> resorts --> core
  worker --> tplink --> core
  worker --> core
```

`crates/architecture/src/lib.rs` holds the same rules as code. A new crate or a changed rule needs
both files updated, and an ADR.

## Principles

- **Decisions are pure.** `core` gets the time and readings as arguments, so tests need no network.
- **Only `worker` touches Cloudflare.** `resorts` and `tplink` build requests and parse responses.
  `worker` sends them. Their tests use saved responses.
- **Failing means doing nothing.** A bad or old reading leaves the light as it is and logs an error.

## Schedule

Checks run at 4:00 AM, every 30 minutes, until 5:00 PM Mountain Time: 27 a day. Cloudflare's
schedules use UTC, so `wrangler.jsonc` covers the hours needed in both summer and winter, and
`core::schedule` skips the extra runs. That keeps the hours right when the clocks change.

## Readings

`resorts` turns each page into a `Reading`: inches of new snow and when the resort updated it. A reading
counts only if it is newer than the resort's daily reset (ADR 0005).

## The light

Each resort has one light, which is on from the resort's threshold up (`light_on_from`). Every check:

1. `core::light` picks the wanted state. Without a current reading there is none, so the light stays as
   it is. The 5:00 PM check always wants it off.
2. The worker asks TP-Link whether the light is on, even when no state is wanted. That is how an invalid
   token gets noticed.
3. It sends a command only if the light is wrong.

ADR 0006 has the reasons. `docs/setup.md` covers the secrets.

## Log events

Every line is JSON with an `event`. Errors go to the error log, so Cloudflare can alert on them.

| Event | Error | Meaning |
| --- | --- | --- |
| `snow_report` | | A current reading |
| `snow_report_not_updated_yet` | | The page still shows the period before the reset |
| `snow_report_unavailable` | Yes | The site did not answer, or answered with an error |
| `snow_report_unreadable` | Yes | The page changed, or shows something unexpected |
| `light_switched` | | We turned the light on or off |
| `light_unchanged` | | The light was already right, or there was no current reading |
| `tplink_token_invalid` | Yes | The access token must be replaced (`docs/setup.md`) |
| `secret_missing` | Yes | A Cloudflare secret is not set |
| `light_offline` | Yes | TP-Link can't reach the plug |
| `tplink_unavailable` | Yes | TP-Link did not answer, or answered with an HTTP error |
| `tplink_rejected` | Yes | TP-Link or the plug refused, with this code |
| `tplink_unreadable` | Yes | TP-Link's answer is not in the format we know |
| `outside_window` | | The run was outside 4 AM to 5 PM |
| `invalid_scheduled_time` | Yes | Cloudflare sent an impossible time |

## Checks

`scripts/check.sh` is the single definition of "good". It covers formatting, secrets, shell scripts,
lints, unit tests, the crate rules above, the Cloudflare build, end-to-end tests and mutation
testing, which makes small breaks in the code and confirms that a test notices.

| When | What runs |
| --- | --- |
| Claude edits a file or finishes (outside project threads) | Formatting, then `check.sh --fast` |
| Commit | `check.sh --commit`: formatting and secrets |
| Push | `check.sh --fast`, and pushes to `main` are refused |
| Pull request | `check.sh` on GitHub |
