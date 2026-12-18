#!/usr/bin/env bash
# hermes-stack installer: one clone, every part.
#   1. initializes the git submodules (each part stays its own repo in a visible folder)
#   2. builds and installs stack-sync (Rust) into ~/.local/bin
#   3. runs hermes-powerkit/install-stack.sh when present, else prints the per-part
#      install commands in manifest install_order (from stack.json)
# Usage: ./install.sh [--list]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"

LIST=0
case "${1:-}" in
  --list|-l) LIST=1 ;;
  -h|--help) sed -n '2,9p' "$0"; exit 0 ;;
  "") ;;
  *) echo "install.sh: unknown argument $1 (use --list)" >&2; exit 2 ;;
esac

if [ ! -f stack.json ]; then
  echo "install.sh: run from a hermes-stack checkout (stack.json missing)" >&2
  exit 1
fi

# Live part folders in manifest order (pending parts have no folder and are skipped).
manifest_paths() {
  sed -n 's/^[[:space:]]*"path": "\([^"]*\)".*/\1/p' stack.json
}

print_part_commands() {
  echo "== per-part install commands (manifest install_order)"
  i=0
  for p in $(manifest_paths); do
    if [ ! -d "$p" ]; then
      echo "  - $p: pending (repo not published yet) — skipped"
      continue
    fi
    i=$((i + 1))
    if [ -f "$p/install.sh" ]; then
      printf '  %2d. (cd %s && ./install.sh)\n' "$i" "$p"
    elif [ "$p" = "powerkit-android" ]; then
      printf '  %2d. (cd %s/hub && cargo build --release --locked && install -m755 target/release/powerkit-hub ~/.local/bin/powerkit-hub)\n' "$i" "$p"
    else
      printf '  %2d. (cd %s && cargo build --release --locked)\n' "$i" "$p"
    fi
  done
  echo
  echo "Then wire Hermes: hermes-powerkit setup"
}

if [ "$LIST" -eq 1 ]; then
  print_part_commands
  exit 0
fi

echo "== initializing submodules"
git submodule sync --recursive
git submodule update --init --recursive

echo "== building stack-sync"
if command -v cargo >/dev/null 2>&1; then
  cargo build --release --locked --quiet --manifest-path "$ROOT/Cargo.toml" 2>/dev/null     || cargo build --release --quiet --manifest-path "$ROOT/Cargo.toml"
  mkdir -p "$HOME/.local/bin"
  install -m755 "$ROOT/target/release/stack-sync" "$HOME/.local/bin/stack-sync"
  echo "installed stack-sync -> $HOME/.local/bin/stack-sync"
else
  echo "cargo not found — skipping stack-sync build (install Rust: https://rustup.rs)"
fi

if [ -x "$ROOT/hermes-powerkit/install-stack.sh" ] || [ -f "$ROOT/hermes-powerkit/install-stack.sh" ]; then
  echo "== running hermes-powerkit/install-stack.sh"
  bash "$ROOT/hermes-powerkit/install-stack.sh" --dir "$ROOT/hermes-powerkit"
else
  echo "hermes-powerkit/install-stack.sh not found — listing per-part commands instead"
  print_part_commands
  exit 0
fi

echo "== stack-sync check"
if [ -x "$HOME/.local/bin/stack-sync" ]; then
  "$HOME/.local/bin/stack-sync" --root "$ROOT" check || echo "stack-sync check reported drift (see above)"
fi
