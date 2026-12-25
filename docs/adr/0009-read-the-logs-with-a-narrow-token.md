# 9. Read the logs with a narrow token

**Status:** Accepted, 2026-12-25

## Context

Someone has to notice when the light stops working. Claude could read the logs through Cloudflare's
connector, but that also gives access to the rest of the account. We want to grant access gradually.

## Decision

- `tools/logs.js` opens every log line of this Worker, and lists problems. Claude runs it from its cloud
  environment, whenever it needs to.
- Its Cloudflare token is limited to this Worker and the **Metadata Read-Only** role, so it can't change
  anything or read the code or the secrets.
- The token is a network secret in the cloud environment, so Claude can use it without seeing it. It isn't in
  GitHub, where the output of a scheduled check would become public with the repository.
- Any event that isn't known to be healthy counts as a problem. Missing checks count too, because a
  program that doesn't run logs no errors.

## Consequences

- Claude can look at any time, up to 7 days back, which is as long as Cloudflare keeps logs.
- Nothing checks the logs by itself. Cloudflare's alerts (`docs/setup.md`, step 4) report new problems.
- The token works in every session that uses the same cloud environment.
