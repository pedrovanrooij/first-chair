# 4. One check command behind git hooks and CI

**Status:** Accepted, 2026-12-24

## Context

Checks should not depend on someone remembering them. Claude Code hooks would be the natural place,
but they [do not run in Claude project threads](https://code.claude.com/docs/en/claude-projects),
where much of this work happens.

## Decision

`scripts/check.sh` defines every check. Git hooks and GitHub Actions run it everywhere. Claude Code
hooks run it too, where they are supported. The commit hook allows failing tests, because we commit
tests before code. The push hook does not.

## Consequences

- A result on one machine means the same thing on another.
- Git hooks need `scripts/setup.sh` to have run, and can be bypassed. CI is the final gate, and it
  needs a GitHub rule on `main` that requires the check (`docs/setup.md`, step 4).
