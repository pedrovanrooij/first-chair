# 3. Separate crates with enforced dependencies

**Status:** Accepted, 2026-12-24

## Context

Each resort is a separate change, mostly written by Claude. The logic that switches a real light should not be
disturbed by that, and written guidance alone does not stop shortcuts.

## Decision

Split the code into `core`, `resorts`, `tplink` and `worker`. The `architecture` crate tests the
allowed dependencies on every check.

## Consequences

- A resort module cannot reach TP-Link or Cloudflare, so its mistakes stay contained.
- A new crate or dependency rule takes a deliberate change in the rules, the guide and an ADR.
