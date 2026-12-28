# 7. Only the number on the page counts

**Status:** Accepted, 2026-12-24. Replaces the daily reset in ADR 0005. Since
[ADR 0010](0010-lights-go-off-at-6-pm.md), lights also go off at 6:00 PM.

## Context

Brundage counts new snow from 4:30 PM, but its page keeps showing the previous number until staff update
it, often the next morning. We first ignored reports from before the reset, and considered turning
the light off at 5:00 PM. Both rules made the light harder to predict. A failed "off" command at 5:00 PM would have
left it on all night.

## Decision

At every check, compare the number on the page with the resort's threshold, and switch the light to
match. Nothing else turns it on or off. The report's update time is logged but not used.

## Consequences

- The same page always gives the same result, and the next check corrects any missed command.
- After a snowy day the light can stay on overnight, until the resort posts a lower number.
- A light that is on early in the morning may still be showing the previous day's snow.
- If a resort stops updating its page, the light keeps following the last number. The log shows how old
  the report is.
