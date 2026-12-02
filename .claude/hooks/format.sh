#!/usr/bin/env bash
# PostToolUse hook: after Edit/Write, format or lint only the changed file.
# Input is JSON on stdin (tool_input.file_path). Problems are printed to stderr
# and exit code 2 sends them back to the agent so it fixes them.
set -u
export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"

file=$(node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{try{process.stdout.write(JSON.parse(s).tool_input?.file_path??"")}catch{}})')
[ -z "$file" ] || [ ! -f "$file" ] && exit 0

root="${CLAUDE_PROJECT_DIR:-$(git rev-parse --show-toplevel)}"

case "$file" in
  "$root"/backend/*.rs)
    rustfmt --edition 2021 --config-path "$root/backend/rustfmt.toml" "$file" 2>&1 >/dev/null | head -20 >&2
    [ "${PIPESTATUS[0]}" -ne 0 ] && exit 2
    ;;
  "$root"/frontend/*.ts | "$root"/frontend/*.tsx)
    cd "$root/frontend" || exit 0
    out=$(npx --no-install eslint --fix "$file" 2>&1) || { echo "$out" | tail -30 >&2; exit 2; }
    ;;
esac
exit 0
