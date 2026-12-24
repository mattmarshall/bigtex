#!/usr/bin/env bash
# pdfTeX's own primitives when it writes a DVI file, compared with TeX Live.
#
#   dvimode_test.sh PDFTEX CMR10_TFM DVIMODE_TEX COMPARE_SH EXPECTED_DIFF
#
# Beside DVIMODE_TEX, in texlive/, is what the pdfTeX of TeX Live 2023 wrote
# for it:
#
#   SOURCE_DATE_EPOCH=1000000000 FORCE_SOURCE_DATE=1 \
#     pdftex -ini -etex -translate-file=cp227.tcx dvimode
#
# The DVI file and dvimode.out, which is what the primitives expand to, must
# be the same files. The transcript may differ in the lines that
# EXPECTED_DIFF lists, which are the banner and the first line of input.

set -euo pipefail

. "$4"
pdftex=$(bin "$1") tfm=$(bin "$2") dvimode=$(dirname "$(bin "$3")") expected=$(bin "$5")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

export SOURCE_DATE_EPOCH=1000000000 FORCE_SOURCE_DATE=1
cp "$dvimode/dvimode.tex" "$tfm" .
"$pdftex" '*dvimode' < /dev/null > dvimode.fot || true

if cmp dvimode.dvi "$dvimode/texlive/dvimode.dvi"; then
    echo "ok      dvimode.dvi"
else
    echo "DIFFERS dvimode.dvi"
    tail -5 dvimode.fot
    failed=1
fi
same dvimode.out "$dvimode/texlive/dvimode.out" dvimode.out
record found.diff dvimode.log "$dvimode/texlive/dvimode.log" dvimode.log
listed dvimode.log "$expected" found.diff

exit $failed
