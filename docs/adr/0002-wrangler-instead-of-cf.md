# 2. Wrangler instead of `cf`

**Status:** Accepted, 2026-12-24

## Context

Cloudflare has two command-line tools. It recommends the newer one, `cf`, for new projects. Its Rust
guide uses Wrangler, because a Rust Worker needs a custom build step (`worker-build`). On this date the
`cf` project documentation did not mention Rust.

## Decision

Use Wrangler, pinned in `package.json`, with settings in `wrangler.jsonc`.

## Consequences

- We follow the documented path for Rust.
- We go against the general advice in the copied Cloudflare skills, which point new projects to `cf`.
- Reconsider when Cloudflare documents Rust with `cf`. `cf migrate` converts the settings.
