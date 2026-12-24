#!/usr/bin/env bash
# PDF files by plain TeX, compared with TeX Live.
#
#   pdf_test.sh PDFTEX TEXT_TEX PLAIN_TEX FONT COMPARE_SH
#
# TEXT_TEX is one of the documents in pdf/. The others and what they read are
# beside it: images/ has images and fonts/ a TrueType font and a bitmap font.
# pages.tex includes the pages of the PDF files that the others make.
# In texlive/ are page.pdf and the checksums of all the PDF files as the pdfTeX
# of TeX Live 2023 wrote them. FONT is in the directory of
# the fonts, and PLAIN_TEX in that of hyphen.tex.
#
# To make them with TeX Live 2023, in a directory with the files of pdf/,
# plain.tex and hyphen.tex:
#
#   export SOURCE_DATE_EPOCH=1000000000 FORCE_SOURCE_DATE=1
#   fonts=…/engine/fonts
#   export TEXINPUTS=. TEXFONTS=.:$fonts VFFONTS=. T1FONTS=$fonts/type1
#   export ENCFONTS=.:$fonts/type1 TEXFONTMAPS=$fonts/type1
#   export TTFONTS=fonts PKFONTS=fonts
#   for document in text page compact fonts images gamma old pages; do pdftex -ini -etex $document; done

set -euo pipefail

. "$5"
pdftex=$(bin "$1") documents=$(dirname "$(bin "$2")") plain=$(dirname "$(bin "$3")")
fonts=$(dirname "$(bin "$4")")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
cp "$documents"/*.* "$plain/plain.tex" "$plain/hyphen.tex" .
cp -R "$documents/images" "$documents/fonts" .

export SOURCE_DATE_EPOCH=1000000000 FORCE_SOURCE_DATE=1
export TEXINPUTS=. TEXFONTS=".:$fonts" VFFONTS=. T1FONTS="$fonts/type1"
export ENCFONTS=".:$fonts/type1" TEXFONTMAPS="$fonts/type1"
export TTFONTS=fonts PKFONTS=fonts
for document in text page compact fonts images gamma old pages; do
    "$pdftex" "*$document" < /dev/null > "$document.fot" || tail -20 "$document.fot"
done

checksums "$documents/texlive/pdf.sha256"
# page.pdf is not compressed, so this shows what is different in it.
same page.pdf "$documents/texlive/page.pdf" page.pdf

exit $failed
