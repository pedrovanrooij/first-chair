# First Chair

Tracks ski resort conditions, and turns a TP-Link light on when there is enough new snow. Rust on
Cloudflare Workers.

## Every change

1. Work on a branch. `main` only changes through pull requests.
2. **Tests first.** Write tests that describe the behavior, watch them fail, and commit them. Then
   write the code until they pass, in a separate commit.
3. Run `scripts/check.sh`. It must end with "All checks passed." CI runs the same command.
4. Before the pull request is ready, review your diff against `docs/architecture.md`, and paste the
   check output into the pull request as evidence.
5. **Keep the title and description current.** They describe what merging would change now, not how the
   work got there. After every push, and whenever a decision changes, reread them against the whole diff
   (`git diff origin/main...`). Rewrite what is no longer true, and leave out earlier versions and dropped
   ideas. Replace the check output with the latest run.

If a mistake gets past the checks, add a check that would have caught it.

## Commands

| Command | Use |
| --- | --- |
| `scripts/setup.sh` | Install tools and git hooks. Run it first in a new clone or cloud session |
| `scripts/check.sh` | Every check, as CI runs them |
| `scripts/check.sh --fast` | Everything except mutation testing. The pre-push hook runs it |
| `cargo test -p first-chair-core` | One crate's tests while you work |
| `npm run logs` | Problems in the production logs. It needs access, so use the `check-logs` skill |
| `npm run e2e` | The real Worker in Cloudflare's local runtime |

Claude Code hooks in `.claude/settings.json` do not run in Claude project threads. The git hooks and
CI do, so never skip them with `--no-verify`.

## Rules

- **Never commit secrets.** This repository is public. Passwords, tokens and the TP-Link `deviceId`
  live in Cloudflare secrets, or in `.dev.vars` on your machine. Never print them in logs or tests.
- Decisions belong in `crates/core`, which has no network, clock or Cloudflare access.
- Return errors instead of panicking. The linter rejects `unwrap`, `expect` and `panic!` outside tests.
- **Describe only what exists now.** Leave plans, ideas and possible features out of the code, docs, ADRs
  and pull requests. `scripts/check.sh` catches the common phrases, not all of them.
- Do not weaken, skip or delete a test or lint to make a check pass.
- If a reading is missing or unreadable, leave the light as it is. Only the 6 PM switch-off ignores readings.

## Where to look

- `docs/architecture.md`: the parts and what may depend on what. Tests enforce it.
- `docs/setup.md`: TP-Link, Cloudflare and GitHub, and what to do when the TP-Link token stops working.
- `docs/claude-setup.md`: the Claude project and cloud environment, including access to the logs.
- `docs/adr/`: why things are the way they are. Add an ADR for each major decision.
- `.claude/skills/onboard-resort/`: how to add a ski resort.
- `.claude/skills/check-logs/`: how to investigate problems in production.
- `.claude/skills/`: Cloudflare's own guidance. This project uses Wrangler, not `cf` (ADR 0002).
