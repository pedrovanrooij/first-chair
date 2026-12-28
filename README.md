# First Chair

Tracks ski resort conditions, and turns a light on when there is enough new snow.

**Conditions.** A small Rust program on Cloudflare Workers reads the resort's snow report every 30 minutes,
from 4 AM to 5 PM Mountain Time, and logs the new snow. It tracks one resort,
[Brundage Mountain](https://brundage.com/on-the-mountain/snow-report/) in Idaho, using the fresh snow since
4:30 PM at the base.

**The light.** When the new snow reaches your threshold, it switches on a TP-Link Kasa plug. When the number
drops below it, it switches the plug off. At 6 PM Mountain Time the plug
goes off, and stays off until the resort updates its report the next day.

First Chair has been running since December 2026.

## Run your own

You need a TP-Link Kasa plug, a Cloudflare account and a GitHub account.

1. [Set up First Chair](docs/setup.md): get the TP-Link token, create the Cloudflare Worker, set your
   threshold and let GitHub deploy it.
2. [Set up Claude](docs/claude-setup.md), if you want Claude to work on the code, add resorts or read the
   logs. First Chair runs without it.

## Good to know

- **The TP-Link connection is unofficial.** It uses the cloud service behind the Kasa app, which TP-Link
  doesn't document and can change at any time.
- **The access token can expire.** Someone then has to [replace it](docs/setup.md#when-the-token-stops-working).
- **If anything goes wrong, the light stays as it is.** The problem is written to the log.
- This project isn't affiliated with Brundage Mountain, TP-Link or Cloudflare.

## Develop

You need Rust (through [rustup](https://rustup.rs)), Node.js 22.19 or later, Python 3 and `jq`.

```sh
scripts/setup.sh   # install the tools and git hooks
scripts/check.sh   # run every check
```

- [`CLAUDE.md`](CLAUDE.md): how to work here, for people and for Claude.
- [`docs/architecture.md`](docs/architecture.md): how it fits together, and what each log event means.
- [`docs/adr/`](docs/adr/): why things are the way they are.
- [`onboard-resort`](.claude/skills/onboard-resort/SKILL.md): how to add a resort. Claude can do it from a
  link to the snow report.

## License

[MIT](LICENSE). The Cloudflare skills in `.claude/skills/` are Apache 2.0.
