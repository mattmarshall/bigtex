#!/usr/bin/env bash
# Smoke test for the Bazel-built CWEB tools: tangle AND weave one of CWEB's
# bundled examples, asserting both run clean and emit the expected shapes.
#   $1 = ctangle, $2 = cweave, $3 = a .w source
set -euo pipefail

# Resolve runfiles-relative paths to absolute before we cd elsewhere.
CTANGLE="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
CWEAVE="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
WEB="$(cd "$(dirname "$3")" && pwd)/$(basename "$3")"

TMP="$(mktemp -d)"
cp "$WEB" "$TMP/t.w"
cd "$TMP"

echo "== ctangle =="
OUT="$("$CTANGLE" t.w - t.c 2>&1)"
echo "$OUT"
echo "$OUT" | grep -q "No errors were found."
test -s t.c

echo "== cweave =="
OUT="$("$CWEAVE" t.w - t.tex 2>&1)"
echo "$OUT"
echo "$OUT" | grep -q "No errors were found."
grep -q 'input cwebmac' t.tex

echo "SMOKE OK"
