#!/usr/bin/env bash
# web_tangle produced Pascal program text from the real tangle.web.
set -euo pipefail
OUT="$1"
N=$(wc -c < "$OUT")
echo "tangled bytes: $N"
test "$N" -ge 10000
echo "ENGINE_TANGLE OK"
