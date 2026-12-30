#!/usr/bin/env bash
# Knuth's TRAP test, as "A torture test for METAFONT" (trapman.tex) sets it out.
# Everything METAFONT writes must be what Knuth's METAFONT wrote.
#
#   trap_test.sh MF GFTYPE TFTOPL TRAP_MF
#
# MF is mf.web built with trap.ch. Beside TRAP_MF, which is trap.mf, are
# mftrap1.in, mftrap2.in, mftrapin.log, mftrap.log, mftrap.fot, trap.typ and
# mftrap.pl. TeX Live gave some of Knuth's files the prefix "mf", because
# MetaPost has a test of the same name; it did not change what is in them.

set -euo pipefail

bin() { case "$1" in /*) echo "$1" ;; *) echo "$PWD/$1" ;; esac; }
mf=$(bin "$1") gftype=$(bin "$2") tftopl=$(bin "$3") trap=$(dirname "$(bin "$4")")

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

# Step 2: INIMF makes trap.base.
cp "$trap/trap.mf" .
"$mf" < "$trap/mftrap1.in" > trapin.fot || true
same trapin.log "$trap/mftrapin.log" trap.log

# Step 3: the real run.
"$mf" < "$trap/mftrap2.in" > trap.fot || true

# Step 4: the transcript, and what was on the terminal. Knuth's terminal showed
# the line he typed. Ours is read from a file, so the line is not there, and
# what follows it starts on the same line as the prompt.
same trap.log "$trap/mftrap.log" trap.log
sed '2{N;s/^\*\* &trap  trap \n/**/;}' "$trap/mftrap.fot" > expected.fot
same trap.fot expected.fot trap.fot

# Step 5: the GF file, as GFtype describes it with both of its options.
printf 'y\ny\n' | "$gftype" trap.72270gf > trap.typ 2> /dev/null
same trap.typ "$trap/trap.typ" trap.typ

# Step 6: the font metrics.
"$tftopl" trap.tfm trap.pl > /dev/null
same trap.pl "$trap/mftrap.pl" trap.pl

exit $failed
