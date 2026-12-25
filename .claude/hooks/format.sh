#!/usr/bin/env bash
# After an edit: format the Rust file that changed.
file=$(jq -r '.tool_input.file_path // ""')
if [[ $file == *.rs && -f $file ]]; then
  rustfmt --edition 2024 "$file" >&2 || exit 2
fi
