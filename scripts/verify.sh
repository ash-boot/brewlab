#!/usr/bin/env bash
# Vérification complète, identique à la CI (ADR-0004) : un vert ici = un vert en CI.
#   scripts/verify.sh            les deux workspaces
#   scripts/verify.sh rust       workspace racine seulement
#   scripts/verify.sh firmware   firmwares seulement
set -euo pipefail
cd "$(dirname "$0")/.."

step() { printf '\n== %s\n' "$*"; }

rust() {
  step "racine : format"
  cargo fmt --all --check
  step "racine : clippy"
  cargo clippy --workspace --all-targets --locked -- -D warnings
  step "racine : clippy no_std (cible des firmwares)"
  cargo clippy -p brew-core -p brew-proto --target riscv32imac-unknown-none-elf --locked -- -D warnings
  step "racine : tests"
  cargo test --workspace --locked
  step "racine : cargo deny"
  cargo deny --locked check
}

firmware() {
  for fw in firmware/*/; do
    fw=${fw%/}
    step "$fw : format, clippy, build release, cargo deny"
    (
      cd "$fw"
      cargo fmt --check
      cargo clippy --release --locked -- -D warnings
      cargo build --release --locked
      cargo deny --locked --config ../../deny.toml check
    )
  done
}

case "${1:-all}" in
  rust) rust ;;
  firmware) firmware ;;
  all) rust; firmware ;;
  *) echo "usage : $0 [rust|firmware]" >&2; exit 2 ;;
esac
printf '\n== vérification OK\n'
