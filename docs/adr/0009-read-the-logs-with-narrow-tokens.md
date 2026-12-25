# 9. Read the logs with narrow tokens

**Status:** Accepted, 2026-12-25

## Context

Someone has to notice when the light stops working. Claude could read the logs through Cloudflare's
connector, but that also gives access to the rest of the account. We want to grant access gradually.

## Decision

- `tools/logs.js` reads the logs and lists problems. A GitHub workflow runs it twice a day, and fails when
  there is a problem.
- GitHub holds a separate Cloudflare token for this. It is limited to this Worker and its **Metadata
  Read-Only** role, so it can't change anything or read the code or the secrets.
- Claude has a second token with the same limits, and can open every log line of this Worker. It is a network
  secret in Claude's cloud environment, so Claude can use it without seeing it.
- Any event that isn't known to be healthy counts as a problem. Missing checks count too, because a
  program that doesn't run logs no errors.

## Consequences

- Problems are noticed within about 13 hours, or sooner with Cloudflare's own alerts.
- Once the repository is public, anyone can read the workflow's output: snow, whether the light is on, and
  errors. It never has the token or the `deviceId`, because the program doesn't log them.
- GitHub can start scheduled workflows late, and pauses them after 60 days without activity in a public
  repository.
