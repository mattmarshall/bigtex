#!/usr/bin/env bash
# same_file_test.sh A B: passes when the two files are identical.
set -euo pipefail
cmp "$1" "$2"
echo "identical: $(wc -c < "$1") bytes"
