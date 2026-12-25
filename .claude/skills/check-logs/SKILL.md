---
name: check-logs
description: Read First Chair's production logs and find out what went wrong. Use when asked to check the logs, when the light is wrong or did not change, or when the "Check the logs" workflow fails.
---

# Check the logs

`tools/logs.js` reads the logs from Cloudflare and lists every problem: errors, checks that did not run,
and checks that stopped before reaching the light. The "Check the logs" workflow runs it twice a day on
GitHub, which holds the read-only token. You don't need access to Cloudflare, so don't ask for it.

1. **Read the latest run.** Put the repository's `<owner>/<repo>` in these commands:

   ```sh
   gh api repos/<owner>/<repo>/actions/workflows/logs.yml/runs --jq '.workflow_runs[0] | {id, conclusion, created_at}'
   gh api repos/<owner>/<repo>/actions/runs/<run id>/jobs --jq '.jobs[0].id'
   gh api repos/<owner>/<repo>/actions/jobs/<job id>/logs
   ```

2. **Get newer logs if you need them.** Start the workflow again, or ask the person to: on GitHub, open
   **Actions**, **Check the logs**, **Run workflow**, and choose how many hours to look back. Cloudflare
   keeps logs for up to 7 days.
3. **Find the cause.** `docs/architecture.md` explains every event. Compare times in Mountain Time.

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

4. **Report** what happened, when, whether the light was wrong, and what you checked. A log line is
   evidence. A guess is not, so say which one you have.
5. **Fix code through a pull request**, starting with a failing test. Never put log lines with a token or
   `deviceId` anywhere. If you ever see one, tell the person to replace it, and fix the leak first.
