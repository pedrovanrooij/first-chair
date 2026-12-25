---
name: check-logs
description: Read First Chair's production logs and find out what went wrong. Use when asked to check the logs, or when the light is wrong or did not change.
---

# Check the logs

`tools/logs.js` reads the logs from Cloudflare and lists every problem: errors, checks that did not run,
and checks that stopped before reaching the light. It uses a read-only token for this Worker only, which the
cloud environment adds to each request. That is enough for troubleshooting, so don't ask for more access to
Cloudflare.

1. **Open the logs.** Start with the summary, and use `--all` when you need everything, including
   Cloudflare's own records, such as processing time and crashes:

   ```sh
   npm run logs -- 24                                 # our events and problems, last 24 hours
   npm run --silent logs -- --all 24 > /tmp/logs.jsonl  # every line, as JSON
   ```

   If the account ID is missing, or Cloudflare refuses or can't be reached, this session doesn't have access yet. Tell the
   person which part of "Let Claude open the logs" in `docs/claude-setup.md` is missing. Cloudflare keeps logs for
   up to 7 days.
2. **Find the cause.** `docs/architecture.md` explains every event. Compare times in Mountain Time.

   | Problem | What to do |
   | --- | --- |
   | `tplink_token_invalid` | The person replaces the token (`docs/setup.md`) |
   | `secret_missing`, `threshold_missing`, `threshold_invalid` | The person fixes the setting in Cloudflare |
   | `light_offline` | The person checks the plug and its Wi-Fi |
   | `tplink_unavailable`, `snow_report_unavailable` | Once is normal. If it repeats, check whether the site is down or blocks us |
   | `snow_report_unreadable` | The page changed. Save a new sample and repair the reader with `onboard-resort` |
   | `tplink_rejected`, `tplink_unreadable` | TP-Link changed something. Compare with `crates/tplink` |
   | Checks did not run | Look at the latest deployment and Cloudflare's status page |
   | Checks stopped before reaching the light, `uncaught_error` | Probably the 10 ms CPU limit or a crash. Reproduce it with a test |

3. **Report** what happened, when, whether the light was wrong, and what you checked. A log line is
   evidence. A guess is not, so say which one you have.
4. **Fix code through a pull request**, starting with a failing test. Never put log lines with a token or
   `deviceId` anywhere. If you ever see one, tell the person to replace it, and fix the leak first.
