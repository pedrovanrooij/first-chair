# 1. Rust on Cloudflare Workers

**Status:** Accepted, 2026-12-24

## Context

The program runs for a moment every 30 minutes. The owner wants to host it on Cloudflare and prefers
Rust if it fits.

## Decision

Write a Cloudflare Worker in Rust with the `worker` crate, started by a cron trigger.

## Consequences

- No server to look after, and the compiler catches many mistakes before anything runs.
- Cloudflare labels Rust support as beta.
- The free plan allows 10 ms of CPU time per run. The checks on 2026-12-25 used 10 to 20 ms with one
  resort, and Cloudflare completed all of them.
