#!/usr/bin/env bash
# LaTeX from its documented sources, by the pdfTeX that was translated to Rust.
#
#   build.sh PDFTEX SOURCES PLAIN_TEX HYPHEN_TEX LTXDOC_CFG FONT INPUTS FORMAT LOG
#
# SOURCES is a file in base/ of @engine_latex_sources and FONT is one of the
# fonts; both stand for the directories they are in. This writes the
# directory INPUTS, with every file that LaTeX's scripts unpack and what else
# LaTeX reads, then the format FORMAT and the transcript LOG of making it.
#
# LaTeX unpacks itself with any TeX. The scripts run with the plain format,
# which reads a tab as a space; with no format at all, tabs would stay in the
# files, where TeX Live's have spaces.

set -euo pipefail

path() { case "$1" in /*) echo "$1" ;; *) echo "$PWD/$1" ;; esac; }
pdftex=$(path "$1") sources=$(dirname "$(dirname "$(path "$2")")")
plain=$(path "$3") hyphen=$(path "$4") ltxdoc=$(path "$5") fonts=$(dirname "$(path "$6")")
inputs=$(path "$7") format=$(path "$8") log=$(path "$9")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The date is in the formats.
export SOURCE_DATE_EPOCH=1000000000 FORCE_SOURCE_DATE=1
export TEXINPUTS=. TEXFORMATS=. TEXFONTS="$fonts"

# run DIRECTORY LINE: pdfTeX there, with LINE as its first line of input.
run() {
    if ! (cd "$1" && "$pdftex" "$2" < /dev/null > terminal.out); then
        tail -40 "$1/terminal.out" >&2
        exit 1
    fi
}

mkdir "$work/plain" "$work/inputs"
cp "$plain" "$hyphen" "$work/plain"
run "$work/plain" '*plain \dump'

# unpack DIRECTORY SCRIPT...: run its scripts, and keep what they write.
unpack() {
    local directory=$1 script file
    shift
    mkdir "$work/$directory"
    cp "$sources/$directory/"* "$work/$directory"
    cp "$work/plain/plain.fmt" "$work/$directory"
    if [ "$directory" != base ]; then cp "$work/inputs/docstrip.tex" "$work/$directory"; fi
    for script; do run "$work/$directory" "&plain $script"; done
    for file in "$work/$directory"/*; do
        case "$file" in
            */plain.fmt | */terminal.out | *.log | *.aux) ;;
            *) if [ ! -e "$sources/$directory/$(basename "$file")" ]; then cp "$file" "$work/inputs"; fi ;;
        esac
    done
}

unpack base unpack.ins
unpack firstaid firstaid.ins
unpack tools multicol.ins
unpack l3kernel l3.ins
unpack l3backend l3backend.ins
cp "$sources"/unicode/*.txt "$sources/pdftex/glyphtounicode.tex" "$hyphen" "$ltxdoc" "$work/inputs"

# The format is made among its inputs, so that the transcript has no paths.
cp -R "$work/inputs" "$work/format"
chmod -R u+w "$work/format"
run "$work/format" '*\batchmode\input latex.ltx'

mkdir -p "$inputs"
cp "$work/inputs"/* "$inputs"
cp "$work/format/latex.fmt" "$format"
cp "$work/format/latex.log" "$log"
