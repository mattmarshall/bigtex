#!/usr/bin/env bash
# Knuth's TRIP test, as "A torture test for TeX" (tripman.tex) sets it out.
# Everything TeX writes must be what Knuth's TeX wrote.
#
#   trip_test.sh TEX PLTOTF TFTOPL DVITYPE TRIP_TEX
#
# TEX is tex.web built with trip.ch. Beside TRIP_TEX, which is trip.tex, are
# trip.pl, trip1.in, trip2.in, tripin.log, trip.log, trip.fot, trip.typ and
# tripos.tex.

set -euo pipefail

bin() { case "$1" in /*) echo "$1" ;; *) echo "$PWD/$1" ;; esac; }
tex=$(bin "$1") pltotf=$(bin "$2") tftopl=$(bin "$3") dvitype=$(bin "$4") trip=$(dirname "$(bin "$5")")

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

failed=0
same() { # same NAME EXPECTED ACTUAL
    if diff "$2" "$3" > "$1.diff"; then
        echo "ok      $1"
    else
        echo "DIFFERS $1"
        head -40 "$1.diff"
        failed=1
    fi
}

# Step 1: the font metrics, and back again.
"$pltotf" "$trip/trip.pl" trip.tfm > /dev/null
"$tftopl" trip.tfm tmp.pl > /dev/null
same "trip.pl through PLtoTF and TFtoPL" "$trip/trip.pl" tmp.pl

# Step 3: INITEX makes trip.fmt.
cp "$trip/trip.tex" .
"$tex" < "$trip/trip1.in" > tripin.fot || true
same tripin.log "$trip/tripin.log" trip.log

# Step 4: the real run.
"$tex" < "$trip/trip2.in" > trip.fot || true
same trip.log "$trip/trip.log" trip.log
same tripos.tex "$trip/tripos.tex" tripos.tex
test -f 8terminal.tex || { echo "MISSING 8terminal.tex"; failed=1; }

# Knuth's terminal showed the line he typed. Ours is read from a file, so the
# line is not there, and what follows it starts on the same line as the prompt.
sed '2{N;s/^\*\* &trip  trip \n/**/;}' "$trip/trip.fot" > expected.fot
same trip.fot expected.fot trip.fot

# Step 5: the DVI file, as DVItype describes it.
printf '2\n*.*.*.*.*.*.*.*.*.*\n1000000\n7227/100\n0\n' | "$dvitype" trip.dvi > trip.typ 2> /dev/null
same trip.typ "$trip/trip.typ" trip.typ

exit $failed
