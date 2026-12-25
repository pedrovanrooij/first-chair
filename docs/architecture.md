# Architecture

First Chair is one Cloudflare Worker with no public address. A schedule wakes it every 30 minutes.
It reads snow reports, decides whether each light should be on, and tells TP-Link.

**Status:** the schedule, the time window and all the checks exist. Snow reports arrive in step 2
and the light in step 3, so a run currently logs that there are no resorts yet.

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
