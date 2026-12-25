#!/usr/bin/env bash
# Before Claude finishes: uncommitted work must pass the checks.
[ "$(jq -r '.stop_hook_active')" = true ] && exit 0
cd "$CLAUDE_PROJECT_DIR" || exit 0
[ -z "$(git status --porcelain)" ] && exit 0
scripts/check.sh --fast >&2 || exit 2
