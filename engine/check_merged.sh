#!/usr/bin/env bash
# web_apply_changes applied the real tangle.ch to the real tangle.web:
# verify tangle.ch's first change landed.
set -euo pipefail
OUT="$1"
echo "merged bytes: $(wc -c < "$OUT")"
grep -q 'TANGLE changes for C' "$OUT"
echo "ENGINE_APPLY_CHANGES OK"
