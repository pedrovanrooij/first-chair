# 5. One reader per resort, and reports that expire at the daily reset

**Status:** Accepted, 2026-12-24. The daily reset was removed by [ADR 0007](0007-only-the-number-on-the-page-counts.md).

## Context

Every resort publishes snow differently. A wrong number switches a real light, and a page can keep
yesterday's number for hours. Brundage counts new snow from 4:30 PM each day, and staff update the page
in the morning. Until then it still shows the previous day's number.

## Decision

- A resort is a `Resort` value: an id, a link, the time its count resets, and a `read` function that
  turns page text into a `Reading`. All of them are listed in `RESORTS`.
- `read` never sends requests, and returns an error for anything it does not fully understand.
- A reading counts only if the resort updated its report after the latest reset. An older report is
  normal in the morning, so it is logged as information and not as an error.
- We search the page text directly instead of using an HTML parser, to stay within the free plan's
  10 ms of CPU time.

## Consequences

- Between the reset and the next update there is no usable reading, so the light keeps its state.
- Brundage shows one update time, next to its trail report. We assume it covers snow too. If staff
  update trails before snow in the morning, we would briefly use yesterday's number.
- Text search breaks when a page's markup changes. The reader then logs `snow_report_unreadable`.
