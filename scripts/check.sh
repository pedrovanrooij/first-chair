#!/usr/bin/env bash
# The one command that decides whether a change is good. Hooks and CI run it too.
#
#   scripts/check.sh           everything, as CI runs it
#   scripts/check.sh --fast    everything except mutation testing (used before a push)
#   scripts/check.sh --commit  formatting and secrets only (used before a commit)
set -uo pipefail
cd "$(dirname "$0")/.." || exit

export WRANGLER_SEND_METRICS=false

mode=${1:-}
case $mode in
  "" | --fast | --commit) ;;
  *) echo "usage: scripts/check.sh [--fast|--commit]" >&2; exit 2 ;;
esac

log=$(mktemp)
trap 'rm -f "$log"' EXIT
failed=()

step() { # name command...
  local name=$1
  shift
  if "$@" >"$log" 2>&1; then
    echo "ok    $name"
  else
    echo "FAIL  $name"
    tail -n 80 "$log" | sed 's/^/      /'
    failed+=("$name")
  fi
}

# Tracked files plus new ones that are not ignored, without files deleted from disk.
files() { git ls-files -z --cached --others --exclude-standard "$@" |
  while IFS= read -r -d '' file; do [ -f "$file" ] && printf '%s\0' "$file"; done; }

secrets() { files ':!:*.lock' ':!:package-lock.json' |
  xargs -0 .venv/bin/detect-secrets-hook --baseline .secrets.baseline; }

# detect-secrets ignores values named "id". TP-Link device IDs are 40 uppercase hex digits.
device_ids() { ! files | xargs -0 grep -nIE '\b[0-9A-F]{40}\b'; }

# The repository describes what exists. The copied Cloudflare skills are not ours to edit.
plans() { ! files ':!:scripts/check.sh' ':!:*.lock' ':!:package-lock.json' \
  ':!:.claude/skills/w*' ':!:crates/*/tests/samples/*' |
  xargs -0 grep -nIiwE 'roadmap|coming soon|in the future|future (feature|version|work)s?|planned|will (add|support)|revisit|reconsider|is the fallback|step [0-9]+ must'; }

shell_scripts() { files 'scripts/*' '.githooks/*' '.claude/hooks/*' |
  xargs -0 .venv/bin/shellcheck; }

step "formatting" cargo fmt --all --check
step "secrets" secrets
step "TP-Link device IDs" device_ids
if [ "$mode" != --commit ]; then
  step "shell scripts" shell_scripts
  step "no plans, only what exists" plans
  step "GitHub workflows" .venv/bin/actionlint
  step "linter" cargo clippy --workspace --all-targets --locked -- -D warnings
  step "unit and architecture tests" cargo test --workspace --locked --quiet
  step "log check tests" npm run --silent test:tools
  step "Cloudflare build" npx --no-install wrangler deploy --dry-run
  step "end-to-end tests" npm run --silent e2e
fi
if [ -z "$mode" ]; then
  step "test strength (mutation testing)" cargo mutants --workspace --no-shuffle --jobs 2
fi

if [ ${#failed[@]} -gt 0 ]; then
  echo
  echo "Failed: $(IFS=,; echo "${failed[*]}")"
  exit 1
fi
echo "All checks passed."
