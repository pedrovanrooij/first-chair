# 6. Switch the light through the Kasa cloud with a saved token

**Status:** Accepted, 2026-12-24

## Context

Cloudflare can't reach a plug inside a home, so commands go through TP-Link's cloud. The Kasa cloud API
is unofficial: TP-Link doesn't document it, its error codes or how long a token lasts.

## Decision

- A person logs in and saves the access token as a Cloudflare secret. The program never has the
  TP-Link password, and does not renew the token.
- Each resort has its own light and its own threshold. The threshold is in the resort's module. The
  light's `deviceId` is a secret, because the repository is public.
- Every check reads the light, even without a snow reading. An invalid token is then noticed within
  30 minutes, and not on the next powder day.
- An invalid token has its own error, `tplink_token_invalid`. TP-Link answered made-up tokens with -20651
  "Token expired" and -20652 "Token incorrect" on 2026-12-25. We recognize both codes, and any other
  message that mentions the token. Other codes are logged as `tplink_rejected`.
- We log TP-Link's error codes but not its messages, which could repeat something private.
- A command is sent only when the light is wrong, so nobody's manual change is repeated needlessly.
- The 5:00 PM check always turns the light off.

## Consequences

- Someone must replace the token when it expires. `docs/setup.md` explains how.
- During the day, the program undoes manual changes to the light at the next check with a current reading.
- If TP-Link is unavailable at 5:00 PM, the light stays on until a check the next day turns it off.
- If tokens expire often, revisit storing the login and renewing the token automatically.
- TP-Link could change or block this API without notice. Its official program for Tapo plugs is the
  fallback.
