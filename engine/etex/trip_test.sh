#!/usr/bin/env bash
# Knuth's TRIP test run by e-TeX, twice, as Appendix A of "A torture test for
# e-TeX" (etripman.tex) sets it out.
#
#   trip_test.sh ETEX PLTOTF DVITYPE TRIP_TEX COMPARE_SH COMPATIBILITY_DIFF EXTENDED_DIFF
#
# ETEX is tex.web with etex.ch and the TRIP sizes. Beside TRIP_TEX, which is
# trip.tex, are Knuth's trip.pl, trip1.in, trip2.in, tripin.log, trip.log,
# trip.fot, trip.typ and tripos.tex.
#
# In compatibility mode e-TeX must be TeX: the manual allows the name and
# version to differ and, as for any TeX, the string statistics.
# expected/trip_compatibility.diff is that list. In extended mode the manual
# gives the differences from the first run item by item.
# expected/trip_extended.diff is that list, plus one help message that TeX
# Live's etex.ch extends.

set -euo pipefail

. "$5"
etex=$(bin "$1") pltotf=$(bin "$2") dvitype=$(bin "$3") trip=$(dirname "$(bin "$4")")
compatibility=$(bin "$6") extended=$(bin "$7")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/compatibility" "$work/extended"

typ() { printf '2\n*.*.*.*.*.*.*.*.*.*\n1000000\n7227/100\n0\n' | "$dvitype" trip.dvi > trip.typ 2> /dev/null; }

# Step 3: compatibility mode, compared with Knuth's files.
cd "$work/compatibility"
"$pltotf" "$trip/trip.pl" trip.tfm > /dev/null
cp "$trip/trip.tex" .
"$etex" < "$trip/trip1.in" > tripin.fot || true
mv trip.log tripin.log
"$etex" < "$trip/trip2.in" > trip.fot || true
typ
record ../compatibility.diff tripin.log "$trip/tripin.log" tripin.log
record ../compatibility.diff trip.log "$trip/trip.log" trip.log
record ../compatibility.diff trip.fot "$trip/trip.fot" trip.fot
listed "compatibility mode: tripin.log, trip.log, trip.fot" "$compatibility" ../compatibility.diff
same "compatibility mode: tripos.tex" "$trip/tripos.tex" tripos.tex
same "compatibility mode: trip.typ" "$trip/trip.typ" trip.typ

# Step 4: extended mode, compared with the run above.
cd "$work/extended"
cp ../compatibility/trip.tfm ../compatibility/trip.tex .
printf '\n*\\input trip\n' | "$etex" > tripin.fot || true
mv trip.log tripin.log
printf '&trip \\toksdef\\tokens=0 \\input trip\n' | "$etex" > trip.fot || true
typ
for f in tripin.log trip.log trip.fot; do record ../extended.diff $f ../compatibility/$f $f; done
listed "extended mode: tripin.log, trip.log, trip.fot" "$extended" ../extended.diff
same "extended mode: tripos.tex" "$trip/tripos.tex" tripos.tex
same "extended mode: trip.typ" "$trip/trip.typ" trip.typ

exit $failed
