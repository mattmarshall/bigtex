#!/usr/bin/env bash
# Verify web_tangle expanded the @<Greet the user@> module reference.
set -euo pipefail
OUT="$1"
echo "=== tangled hello.c ==="
cat "$OUT"
grep -q 'int main' "$OUT"
grep -q 'printf("hi' "$OUT"
echo "WEB_TANGLE OK"
