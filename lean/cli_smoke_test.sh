#!/usr/bin/env bash
# Smoke test for the `literate` CLI: checks the tangled output of sample.w
# (produced by a genrule running //lean:literate) contains the spliced code.
set -euo pipefail
OUT="$1"
echo "=== tangled sample.w ==="
cat "$OUT"
grep -q 'int main' "$OUT"
grep -q 'return 0;' "$OUT"
echo "CLI SMOKE OK"
