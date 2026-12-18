#!/bin/sh
# Pull the hermes-stack umbrella and update submodules.
#   ./scripts/pull.sh            keep each part at the commit pinned by the stack repo
#   ./scripts/pull.sh --remote   move each part to the latest main, then bump pointers
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$ROOT"
git pull --ff-only
if [ "${1:-}" = "--remote" ]; then
  git submodule update --init --recursive --remote
  echo "submodules moved to latest main — review, run stack-sync apply, commit pointer bumps:"
else
  git submodule update --init --recursive
  echo "submodules at pinned commits:"
fi
git submodule status
