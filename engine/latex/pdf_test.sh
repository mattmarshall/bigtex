#!/usr/bin/env bash
# LaTeX's two sample documents as PDF files, compared with TeX Live.
#
#   pdf_test.sh PDFTEX SOURCES INPUTS FORMAT FONT COMPARE_SH PDF_SHA256
#
# The arguments are those of documents_test.sh, but for PDF_SHA256: the
# checksums of the files that TeX Live 2023 wrote. The README beside it says
# how.

set -euo pipefail

. "$6"
pdftex=$(bin "$1") sources=$(dirname "$(bin "$2")") inputs=$(bin "$3") format=$(bin "$4")
fonts=$(dirname "$(bin "$5")") pdf_sha256=$(bin "$7")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
cp "$format" latex.fmt

export SOURCE_DATE_EPOCH=1000000000 FORCE_SOURCE_DATE=1
export TEXINPUTS=".:$inputs" TEXFORMATS=. TEXFONTS="$fonts"
export T1FONTS="$fonts/type1" ENCFONTS="$fonts/type1" TEXFONTMAPS="$fonts/type1"
for document in small2e sample2e; do
    cp "$sources/$document.tex" .
    # The second run has the references of the first.
    for run in 1 2; do
        "$pdftex" "&latex \\batchmode\\pdfoutput=1 \\pdfsuppressptexinfo=1 \\input $document" \
            < /dev/null > terminal.out || tail -20 "$document.log"
    done
done
checksums "$pdf_sha256"

exit $failed
