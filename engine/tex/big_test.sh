#!/usr/bin/env bash
# TeX past the sizes of tex.web, compared with TeX Live.
#
#   big_test.sh TEX CMR10_TFM BIG_TEX COMPARE_SH EXPECTED_DIFF
#
# TEX is tex.web with wide.ch and the sizes of tex.ch, or e-TeX with the same.
# BIG_TEX is big/big.tex, which needs more than 256 fonts, more than 2100
# control sequences and more than 65535 words of memory. Beside it, in
# texlive/, are the big.dvi and big.log that TeX Live 2023 wrote for it.
#
# The DVI file must be TeX Live's, byte for byte. The transcript says how much
# memory was used, and EXPECTED_DIFF lists the lines of it that may differ:
# the banner, the strings that web2c adds, and how the size of the hash table is
# written.

set -euo pipefail

. "$4"
tex=$(bin "$1") tfm=$(bin "$2") big=$(dirname "$(bin "$3")") expected=$(bin "$5")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

# The date is in the transcript, so it is fixed.
export SOURCE_DATE_EPOCH=1000000000 FORCE_SOURCE_DATE=1
cp "$big/big.tex" "$tfm" .
"$tex" big < /dev/null > big.fot || true

if cmp big.dvi "$big/texlive/big.dvi"; then
    echo "ok      big.dvi"
else
    echo "DIFFERS big.dvi"
    tail -5 big.fot
    failed=1
fi
record found.diff big.log "$big/texlive/big.log" big.log
listed big.log "$expected" found.diff

exit $failed
