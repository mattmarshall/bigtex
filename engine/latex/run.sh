#!/usr/bin/env bash
# LaTeX for one document: run.sh PDFTEX INPUTS FORMAT FONT [--pdf] DOCUMENT
#
# `bazel run` gives the first four. The document is one of the directory that
# bazel was called from, and what LaTeX writes goes there too: a DVI file, or
# with --pdf a PDF file.

set -euo pipefail

path() { case "$1" in /*) echo "$1" ;; *) echo "$PWD/$1" ;; esac; }
if [ $# = 6 ] && [ "$5" = --pdf ]; then
    first='\pdfoutput=1 \input ' document=$6
elif [ $# = 5 ]; then
    first='' document=$5
else
    echo "usage: bazel run //engine/latex:run -- [--pdf] DOCUMENT" >&2
    exit 2
fi
pdftex=$(path "$1") inputs=$(path "$2") formats=$(dirname "$(path "$3")") fonts=$(dirname "$(path "$4")")

cd "${BUILD_WORKING_DIRECTORY:-.}"
export TEXINPUTS=".:$inputs${TEXINPUTS:+:$TEXINPUTS}" TEXFONTS=".:$fonts${TEXFONTS:+:$TEXFONTS}" TEXFORMATS="$formats"
export T1FONTS=".:$fonts/type1${T1FONTS:+:$T1FONTS}" ENCFONTS=".:$fonts/type1${ENCFONTS:+:$ENCFONTS}"
export TEXFONTMAPS=".${TEXFONTMAPS:+:$TEXFONTMAPS}:$fonts/type1"
exec "$pdftex" "&latex $first$document"
