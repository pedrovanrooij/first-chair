# 1. Rust on Cloudflare Workers

**Status:** Accepted, 2026-12-24

## Context

The program runs for a moment every 30 minutes. The owner wants to host it on Cloudflare and prefers
Rust if it fits.

## Decision

Write a Cloudflare Worker in Rust with the `worker` crate, started by a cron trigger.

## Consequences

- No server to look after, and the compiler catches many mistakes before anything runs.
- Cloudflare labels Rust support as beta. If it blocks us, TypeScript is the fallback, and the pure
  logic in `core` is small enough to port.
- The free plan allows 10 ms of CPU time per run. Step 2 must measure this with a real snow report.
