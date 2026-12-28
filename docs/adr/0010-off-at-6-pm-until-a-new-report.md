# 10. Lights go off at 6 PM, until a new report

**Status:** Accepted, 2026-12-28. Replaces ADR 0007.

## Context

Brundage doesn't update its number in the evening, so a light that only follows the page stays on all night
after a snowy day. The page also still shows the old number at 4:00 AM. On 2026-12-26 the light came on at
4:00 AM for the previous day's 8 inches, and went off at 5:30 AM, when the resort posted 0.

## Decision

- At 6:00 PM Mountain Time every day, turn every light off, whatever the snow. This run doesn't read the snow
  reports or thresholds, so a problem with either can't keep a light on.
- At every snow check, from 4:00 AM to 5:00 PM, the light is on if the number on the page reaches the resort's
  threshold and the resort updated the report that day, in Mountain Time. Otherwise it is off.

## Consequences

- In the morning the light stays off until the resort updates its report. Brundage did that between 4:40 and
  5:30 AM on 2026-12-25, 26 and 27. If a resort doesn't update its report all day, the light stays off all day.
- There is one switch-off a day. If TP-Link or the plug fails at 6:00 PM, the log has the error and the light
  stays on until the 4:00 AM check, which corrects it.
- A light that someone turns on by hand after 6:00 PM stays on until the 4:00 AM check.
- Brundage has one update time, next to its trail report. If staff update trails before snow in the morning,
  the light briefly follows the previous day's number.
