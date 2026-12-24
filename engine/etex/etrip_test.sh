#!/usr/bin/env bash
# The e-TRIP test, as Appendix B of "A torture test for e-TeX" (etripman.tex)
# sets it out.
#
#   etrip_test.sh ETEX PLTOTF DVITYPE ETRIP_TEX COMPARE_SH ETRIP_DIFF
#
# ETEX is tex.web with etex.ch and the TRIP sizes. Beside ETRIP_TEX, which is
# etrip.tex, are TeX Live's etrip.pl, etrip2.in, etrip3.in, etripin.log,
# etrip.log, etrip.fot, etrip.typ and etrip.out.
#
# The master files were written by TeX Live's e-TeX, which is this program
# with web2c's changes on top. expected/etrip.diff lists the differences: the
# name, the date, "./" before file names, and the statistics of memory,
# strings and hyphenation exceptions, which web2c stores in its own way.
# Everything else must be the same, and etrip.out must be the same file.

set -euo pipefail

. "$5"
etex=$(bin "$1") pltotf=$(bin "$2") dvitype=$(bin "$3") etrip=$(dirname "$(bin "$4")") expected=$(bin "$6")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

# Steps 6 to 8: the font metrics, e-INITEX, and the real run.
"$pltotf" "$etrip/etrip.pl" etrip.tfm > /dev/null
cp "$etrip/etrip.tex" .
"$etex" < "$etrip/etrip2.in" > etripin.fot || true
mv etrip.log etripin.log
"$etex" < "$etrip/etrip3.in" > etrip.fot || true

# Step 10: the DVI file, as DVItype describes it.
printf '2\n*.*.*.*.*.*.*.*.*.*\n1000000\n7227/100\n0\n' | "$dvitype" etrip.dvi > etrip.typ 2> /dev/null

for f in etripin.log etrip.log etrip.fot etrip.typ; do record found.diff $f "$etrip/$f" $f; done
listed "etripin.log, etrip.log, etrip.fot, etrip.typ" "$expected" found.diff
same etrip.out "$etrip/etrip.out" etrip.out

exit $failed
