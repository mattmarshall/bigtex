#!/usr/bin/env bash
# LaTeX, from its sources to typeset documents, compared with TeX Live.
#
#   documents_test.sh PDFTEX SOURCES INPUTS FORMAT LOG FONT COMPARE_SH EXPECTED_DIFF
#
# INPUTS, FORMAT and LOG are what build.sh wrote. SOURCES is a file in base/
# of @engine_latex_sources, and FONT is one of the fonts. Beside EXPECTED_DIFF,
# in ../texlive/, is what TeX Live 2023 wrote; the README there says how.
#
# - The files that LaTeX's scripts unpack must be TeX Live's.
# - The transcript of making the format may differ in the lines that
#   EXPECTED_DIFF lists: the banner, the first line of input and the memory
#   statistics.
# - small2e and sample2e, LaTeX's two sample documents, must give the same DVI
#   files. Their transcripts may differ as listed.
# - So must three of LaTeX's sources, which are documents of 137 pages in all.
#   For these only the checksums of the DVI files are kept.

set -euo pipefail

. "$7"
pdftex=$(bin "$1") sources=$(dirname "$(bin "$2")") inputs=$(bin "$3") format=$(bin "$4")
log=$(bin "$5") fonts=$(dirname "$(bin "$6")") expected=$(bin "$8")
texlive=$(dirname "$expected")/../texlive

sha256() { if command -v sha256sum > /dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

cp -RL "$inputs" "$work/inputs"
chmod -R u+w "$work/inputs"
cd "$work/inputs"
if sha256 -c "$texlive/unpacked.sha256" > ../unpacked.out 2>&1; then
    echo "ok      $(grep -c OK ../unpacked.out) unpacked files"
else
    echo "DIFFERS unpacked files"
    grep -v 'OK$' ../unpacked.out | head -20
    failed=1
fi

# The documents are made among the files they read, for the sake of the paths
# in the transcripts.
export SOURCE_DATE_EPOCH=1000000000 FORCE_SOURCE_DATE=1
export TEXINPUTS=. TEXFORMATS=. TEXFONTS="$fonts"
cp "$format" latex.fmt
documents=(small2e.tex sample2e.tex classes.dtx ltfssbas.dtx ltoutenc.dtx)
for document in "${documents[@]}"; do
    cp "$sources/$document" .
    # The second run has the references of the first.
    for run in 1 2; do
        "$pdftex" "&latex \\batchmode\\input $document" < /dev/null > terminal.out || true
    done
done

record found.diff latex.log "$texlive/latex.log" "$log"
for document in small2e sample2e; do
    if cmp "$document.dvi" "$texlive/$document.dvi"; then
        echo "ok      $document.dvi"
    else
        echo "DIFFERS $document.dvi"
        tail -5 "$document.log"
        failed=1
    fi
    record found.diff "$document.log" "$texlive/$document.log" "$document.log"
done
if sha256 -c "$texlive/documents.sha256"; then
    echo "ok      $(wc -l < "$texlive/documents.sha256") larger documents"
else
    echo "DIFFERS larger documents"
    failed=1
fi
listed transcripts "$expected" found.diff

exit $failed
