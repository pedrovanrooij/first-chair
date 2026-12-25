# First Chair

Turns a light on when your ski resort reports enough new snow.

A small Rust program on Cloudflare Workers reads the resort's snow report every 30 minutes, from
4 AM to 5 PM Mountain Time, and switches a TP-Link Kasa plug.

**Status:** early. It tracks Brundage Mountain, where the light turns on when there is enough new snow
since 4:30 PM. It is not deployed yet.

## Develop

You need Rust (through [rustup](https://rustup.rs)), Node.js 22.19 or later, Python 3 and `jq`.

```sh
scripts/setup.sh   # install the tools and git hooks
scripts/check.sh   # run every check
```

[`CLAUDE.md`](CLAUDE.md) explains how to work here, for people and for Claude.
[`docs/architecture.md`](docs/architecture.md) explains how it fits together.
[`docs/setup.md`](docs/setup.md) explains how to deploy it, connect the light and set the threshold.
To add a resort, ask Claude to onboard it and give it the snow report link.

## License

MIT. The Cloudflare skills in `.claude/skills/` are Apache 2.0.
