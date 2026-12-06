#!/usr/bin/env bash
# Hook Stop — ADR-0010 : avant de rendre la main, clippy et tests si du Rust a changé
# (modifications non commitées). En cas d'échec, code 2 : Claude corrige d'abord.
input=$(cat)
active=$(jq -r '.stop_hook_active // false' <<<"$input")
cd "${CLAUDE_PROJECT_DIR:-.}" || exit 0

changed=$(git status --porcelain --untracked-files=all | awk '{print $NF}' | grep -E '\.rs$|Cargo\.(toml|lock)$' || true)
[ -n "$changed" ] || exit 0

log=$(mktemp)
fail=0
if grep -qv '^firmware/' <<<"$changed"; then
  { cargo clippy --workspace --all-targets --quiet -- -D warnings && cargo test --workspace --quiet; } >"$log" 2>&1 || fail=1
fi
if [ $fail -eq 0 ]; then
  for fw in $(grep -oE '^firmware/[^/]+' <<<"$changed" | sort -u); do
    (cd "$fw" && cargo clippy --release --quiet -- -D warnings) >>"$log" 2>&1 || { fail=1; break; }
  done
fi

if [ $fail -eq 1 ]; then
  if [ "$active" = "true" ]; then
    # Deuxième échec de suite : on n'insiste pas, mais on le dit.
    jq -n --arg m "clippy ou les tests échouent encore (voir scripts/verify.sh)." '{systemMessage: $m}'
    rm -f "$log"; exit 0
  fi
  { echo "clippy ou les tests échouent : corrige avant de rendre la main."; tail -n 40 "$log"; } >&2
  rm -f "$log"; exit 2
fi
rm -f "$log"
exit 0
