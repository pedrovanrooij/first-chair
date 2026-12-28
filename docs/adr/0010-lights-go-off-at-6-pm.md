# 10. Lights go off at 6 PM

**Status:** Accepted, 2026-12-28. Replaces "nothing else turns it on or off" in ADR 0007.

## Context

Brundage doesn't update its number in the evening. After a snowy day, a light that only follows the page
stays on all night.

## Decision

At 6:00 PM Mountain Time every day, turn every light off, whatever the snow. This run doesn't read the snow
reports or thresholds, so a problem with either can't keep a light on. Snow checks still end at 5:00 PM, and
follow ADR 0007.

## Consequences

- No light stays on overnight, unless TP-Link or the plug fails at 6:00 PM. There is one attempt a day. If it
  fails, the log has the error and the light stays on until a snow check turns it off.
- A light that someone turns on by hand after 6:00 PM stays on until the 4:00 AM check.
- The 4:00 AM check follows the page. If the page still shows the previous day's snow, the light comes back on
  until the resort posts a lower number.
