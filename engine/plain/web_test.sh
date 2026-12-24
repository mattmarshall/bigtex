#!/usr/bin/env bash
# Knuth's programs as documents: WEAVE and plain TeX, compared with TeX Live.
#
#   web_test.sh WEAVE TEX TEX_WEB MF_WEB PLAIN_TEX FONT WOVEN_SHA256 DVI_SHA256
#
# WEAVE writes tex.web and mf.web as TeX documents, plain TeX typesets them,
# and both must do so exactly as TeX Live's do: WOVEN_SHA256 has the checksums
# of the documents and DVI_SHA256 those of the DVI files, of 536 and 499 pages.
# PLAIN_TEX is in the directory of hyphen.tex and webmac.tex as well, and FONT
# in the directory of the fonts. Every program in this test is translated
# from WEB.
#
# To make the checksums with TeX Live 2023, in a directory with these files:
#
#   weave tex; weave mf; sha256sum tex.tex mf.tex
#   export TEXINPUTS=. TEXFONTS=…/engine/fonts
#   tex -ini plain '\dump'
#   tex -fmt=./plain "$date \input tex"; tex -fmt=./plain "$date \input mf"
#   sha256sum tex.dvi mf.dvi

set -euo pipefail

path() { case "$1" in /*) echo "$1" ;; *) echo "$PWD/$1" ;; esac; }
weave=$(path "$1") tex=$(path "$2") tex_web=$(path "$3") mf_web=$(path "$4")
plain=$(dirname "$(path "$5")") fonts=$(dirname "$(path "$6")")
woven_sha256=$(path "$7") dvi_sha256=$(path "$8")

# TeX prints the date in the DVI file and on the page of contents.
date='\year=2001 \month=9 \day=9 \time=106'

sha256() { if command -v sha256sum > /dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

"$weave" "$tex_web" /dev/null tex.tex > tex.fot
"$weave" "$mf_web" /dev/null mf.tex > mf.fot
sha256 -c "$woven_sha256"

cp "$plain"/{plain,hyphen,webmac}.tex .
export TEXINPUTS=. TEXFORMATS=. TEXFONTS="$fonts"
"$tex" 'plain \dump' < /dev/null > plain.fot
for program in tex mf; do
    "$tex" "&plain $date \\input $program" < /dev/null > "$program.fot" || tail -20 "$program.fot"
    grep 'Output written' "$program.log"
done
sha256 -c "$dvi_sha256"
