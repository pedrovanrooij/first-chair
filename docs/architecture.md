# Architecture

First Chair is one Cloudflare Worker with no public address. A schedule wakes it every 30 minutes.
It reads snow reports, decides whether each light should be on, and tells TP-Link. At 6 PM it turns every light
off.

**Status:** deployed on Cloudflare since 2026-12-24, with one resort.

## Crates

| Crate | Job | May depend on |
| --- | --- | --- |
| `core` | Decisions: what each run does, whether the light should be on | `jiff` only |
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
- **Failing means doing nothing.** A missing or unreadable report leaves the light as it is and logs an error.

## Schedule

Snow checks run at 4:00 AM, every 30 minutes, until 5:00 PM Mountain Time: 27 a day. At 6:00 PM, one more run
turns every light off without reading the snow reports (ADR 0010). Cloudflare's schedules use UTC, so
`wrangler.jsonc` covers the hours needed in both summer and winter, and `core::schedule` skips the extra
runs. That keeps the hours right when the clocks change.

## Readings

`resorts` turns each page into a `Reading`: inches of new snow and when the resort updated it. The number
counts only on the day of that update, in Mountain Time (ADR 0010).

## The light

Each resort has one light, which is on from the resort's threshold up, if the report is from today.
The threshold is a variable in Cloudflare. Every snow check:

1. `core::light` picks the wanted state. Without a reading or a threshold there is none, so the
   light stays as it is.
2. The worker asks TP-Link whether the light is on, even when no state is wanted. That is how an invalid
   token gets noticed.
3. It sends a command only if the light is wrong.

The 6:00 PM run always wants the light off, and does only steps 2 and 3.

ADRs 0006 and 0010 have the reasons. `docs/setup.md` covers the secrets and thresholds.

## Log events

Every line is JSON with an `event`. Errors go to the error log, so Cloudflare can alert on them.
`tools/logs.js` opens the logs, and looks for problems (ADR 0009). A new event that isn't a problem must
be added to its `HEALTHY` list.

| Event | Error | Meaning |
| --- | --- | --- |
| `snow_report` | | What the report says |
| `snow_report_unavailable` | Yes | The site did not answer, or answered with an error |
| `snow_report_unreadable` | Yes | The page changed, or shows something unexpected |
| `light_switched` | | We turned the light on or off |
| `light_unchanged` | | The light was already right, or there was no reading or threshold |
| `tplink_token_invalid` | Yes | The access token must be replaced (`docs/setup.md`) |
| `secret_missing` | Yes | A Cloudflare secret is not set |
| `threshold_missing` | Yes | A resort's threshold is not set in Cloudflare |
| `threshold_invalid` | Yes | A threshold is not a number of inches above zero, up to 72 |
| `light_offline` | Yes | TP-Link can't reach the plug |
| `tplink_unavailable` | Yes | TP-Link did not answer, or answered with an HTTP error |
| `tplink_rejected` | Yes | TP-Link or the plug refused, with this code |
| `tplink_unreadable` | Yes | TP-Link's answer is not in the format we know |
| `outside_window` | | The run was outside 4 AM to 5 PM, and not at 6 PM |
| `invalid_scheduled_time` | Yes | Cloudflare sent an impossible time |

## Checks

`scripts/check.sh` is the single definition of "good". It covers formatting, secrets, scripts, workflows,
plans left in the text, lints, unit tests, the crate rules above, the Cloudflare build, end-to-end tests and
[mutation testing](#mutation-testing).

| When | What runs |
| --- | --- |
| Claude edits a file or finishes (outside project threads) | Formatting, then `check.sh --fast` |
| Commit | `check.sh --commit`: formatting and secrets |
| Push | `check.sh --fast`, and pushes to `main` are refused |
| Pull request | `check.sh` on GitHub |
| Merge to `main` | `check.sh` on GitHub, then the deployment to Cloudflare (ADR 0008) |

### Mutation testing

Mutation testing checks the tests. [cargo-mutants](https://mutants.rs), a tool for Rust, makes small breaks in the
code, called mutants, and runs the unit tests against each one. For example, it changes `>=` to `<` where
`core::light` compares the snow with the threshold. If the tests still pass, they would not notice a real bug there.

It ends with a summary like `86 mutants tested in 78s: 68 caught, 18 unviable`. Results with a count of zero are
left out, so this one has no missed mutants.

| Result | Meaning | What to do |
| --- | --- | --- |
| Caught | A test failed, as it should | Nothing |
| Missed | Every test passed despite the break. Fails the check | Add a test for the behavior that broke |
| Unviable | The break didn't compile, so it says nothing about the tests | Nothing |
| Timeout | The tests ran too long and were stopped, often because of an endless loop. Fails the check | Find out why |

`scripts/check.sh` shows this output only when the check fails. Afterwards, `mutants.out/` lists the mutants by
result, such as `missed.txt`. To see the summary of a passing run, use `cargo mutants --workspace --no-shuffle --jobs 2`.

`.cargo/mutants.toml` holds the settings. It leaves out `crates/worker/src/lib.rs`, which needs Cloudflare's runtime
and is covered by the end-to-end tests. No missed mutants doesn't mean no bugs, only that the tests notice breaks of
this kind.
