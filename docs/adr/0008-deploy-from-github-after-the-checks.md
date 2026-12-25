# 8. Deploy from GitHub after the checks

**Status:** Accepted, 2026-12-24

## Context

The code that runs should be the code on `main`. Deploying by hand depends on someone's computer and
memory.

## Decision

- Each merge to `main` runs `scripts/check.sh` on GitHub, then deploys the same commit with Wrangler. A
  failed check stops the deployment.
- GitHub holds a Cloudflare token that can deploy only this Worker. TP-Link's token, the `deviceId` and the
  thresholds stay in Cloudflare, where GitHub never sees them.
- We don't connect the repository to Cloudflare's own builds. They would deploy a second time, without
  waiting for the checks.
- Only a push to `main` can deploy. Pull requests run without the Cloudflare token.

## Consequences

- To undo a bad change, revert its pull request, or roll back in the Cloudflare dashboard first.
- Until the GitHub secrets exist, the deploy job fails after every merge.
