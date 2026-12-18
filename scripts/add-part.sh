#!/bin/sh
# Add a new part repo to hermes-stack: git submodule + manifest entry stub + next steps.
# Usage: ./scripts/add-part.sh <name> <git-url> [--role ROLE] [--why WHY] [--order N] [--binary BIN]
# Thin shell glue: runs git submodule add, writes a stub entry into stack.json and prints
# the new-part checklist. Fill role/why/contract, add stack-part.json + README block, then
# run stack-sync apply && stack-sync check.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$ROOT"

if [ "$#" -lt 2 ]; then
  echo "usage: $0 <name> <git-url> [--role ROLE] [--why WHY] [--order N] [--binary BIN]" >&2
  exit 2
fi
NAME=$1
URL=$2
shift 2
ROLE=""
WHY=""
ORDER=""
BIN="$NAME"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --role) ROLE=${2:-}; shift 2 ;;
    --why) WHY=${2:-}; shift 2 ;;
    --order) ORDER=${2:-}; shift 2 ;;
    --binary) BIN=${2:-}; shift 2 ;;
    -h|--help) sed -n '2,7p' "$0"; exit 0 ;;
    *) echo "add-part: unknown option $1" >&2; exit 2 ;;
  esac
done

case "$NAME" in
  *[!a-z0-9_-]*|"") echo "add-part: name must match ^[a-z0-9_-]+$" >&2; exit 2 ;;
esac
if [ -e "$NAME" ]; then
  echo "add-part: $NAME already exists in $ROOT" >&2
  exit 1
fi
if [ -f stack.json ] && grep -q "\"path\": \"$NAME\"" stack.json; then
  echo "add-part: $NAME is already in stack.json" >&2
  exit 1
fi
if [ ! -f stack.json ]; then
  echo "add-part: run from a hermes-stack checkout (stack.json missing)" >&2
  exit 1
fi

git submodule add -b main "$URL" "$NAME"
SHA=$(git -C "$NAME" rev-parse HEAD)

if [ -z "$ORDER" ]; then
  ORDER=$(sed -n 's/.*"install_order": *\([0-9][0-9]*\).*/\1/p' stack.json | sort -n | tail -n 1)
  ORDER=$((ORDER + 1))
fi

esc() { printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g'; }
ESC_NAME=$(esc "$NAME")
ESC_URL=$(esc "$URL")
ESC_ROLE=$(esc "$ROLE")
ESC_WHY=$(esc "$WHY")
ESC_BIN=$(esc "$BIN")
STUB=$(printf '    {"name":"%s","status":"live","tier":"addon","install_order":%s,"role":"%s","why":"%s","repo":"%s","path":"%s","docs":"README.md","binary":"%s","hub":null,"contract":"","submodule_sha":"%s","self_url":null,"self":null,"license":"MIT OR Apache-2.0"}' \
  "$ESC_NAME" "$ORDER" "$ESC_ROLE" "$ESC_WHY" "$ESC_URL" "$ESC_NAME" "$ESC_BIN" "$SHA")

tmp=$(mktemp)
STUB="$STUB" awk '
  BEGIN { stub = ENVIRON["STUB"] }
  /^  \]$/ && !done {
    if (have) {
      if (prev !~ /,$/ && prev !~ /\[$/) prev = prev ","
      print prev
    }
    print stub
    print
    done=1; have=0
    next
  }
  { if (have) print prev; prev=$0; have=1 }
  END { if (have) print prev }
' stack.json > "$tmp"
mv "$tmp" stack.json

echo "added submodule $NAME @ $(git -C "$NAME" rev-parse --short HEAD)"
echo "wrote a stub entry to stack.json (install_order $ORDER)"
cat <<EOF

Next (docs/CONSOLIDATION.md checklist):
  1. Add $NAME/stack-part.json with the 14 required fields
     (name, tagline, what_it_is, why_it_exists, who_uses_it, inputs, outputs,
      interfaces, health_check, install, depends_on, used_by, license, repo).
     Licence defaults to dual MIT OR Apache-2.0: ship LICENSE-MIT, LICENSE-APACHE and a
     LICENSE dual statement, set license = "MIT OR Apache-2.0" in the manifest and the
     README badge, and check dependency licences with license-guard / cargo deny.
  2. Add a "## What this part is" block to $NAME/README.md.
  3. Fill role, why, contract, hub and self mirror in stack.json for $NAME.
  4. Update the README parts intro / install order if needed.
  5. Run: stack-sync apply && stack-sync check
  6. Commit only this task's paths: git add $NAME stack.json .gitmodules
EOF
