#!/usr/bin/env bash
# Installs everything scripts/check.sh needs. Safe to run again.
set -euo pipefail
cd "$(dirname "$0")/.."

WORKER_BUILD=0.9.0
CARGO_MUTANTS=27.1.0

# Installs the toolchain and Wasm target pinned in rust-toolchain.toml.
rustup show active-toolchain >/dev/null 2>&1 || rustup toolchain install

install_crate() { # name version
  if ! grep -q "^$1 v$2:" <<<"$(cargo install --list)"; then
    cargo install --locked --quiet "$1" --version "$2"
  fi
}

install_crate worker-build "$WORKER_BUILD" &
crates=$!
npm ci --no-audit --no-fund --loglevel=error &
node=$!
{ [ -x .venv/bin/pip ] || python3 -m venv .venv; } &&
  .venv/bin/pip install --quiet --disable-pip-version-check -r requirements-dev.txt &
python=$!
wait "$crates"
wait "$node"
wait "$python"
install_crate cargo-mutants "$CARGO_MUTANTS"

git config core.hooksPath .githooks
echo "Setup complete. Run scripts/check.sh to check your work."
