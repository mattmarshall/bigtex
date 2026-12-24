#!/usr/bin/env bash
# Makes pdftexd.h and pdftexcoerce.h with TeX Live's own translator.
#
#   make.sh TEXLIVE_SOURCE
#
# TEXLIVE_SOURCE is a checkout of TeX-Live/texlive-source at the commit below, of
# which texk/kpathsea and texk/web2c are enough. It needs cc, and tie and tangle,
# which TeX Live has.

set -euo pipefail

commit=871c7a2856d70e1a9703d1f72f0587b9995dba5f

here=$(cd "$(dirname "$0")" && pwd)
source=$(cd "$1" && pwd)
found=$(git -C "$source" rev-parse HEAD)
[ "$found" = "$commit" ] || { echo "TEXLIVE_SOURCE is at $found, not at $commit" >&2; exit 1; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
web2c=$source/texk/web2c
mkdir "$work/web2c"
includes=(-I"$here/../config" -I"$source/texk" -I"$web2c")
# xfopen of kpathsea needs most of the rest of kpathsea.
cat > "$work/xfopen.c" << 'END'
#include <stdio.h>
#include <stdlib.h>
FILE *xfopen(const char *name, const char *mode)
{
    FILE *file = fopen(name, mode);
    if (!file) { perror(name); exit(1); }
    return file;
}
void xfclose(FILE *file, const char *name)
{
    if (fclose(file)) { perror(name); exit(1); }
}
END
helpers=(xfopen.c "$source"/texk/kpathsea/{concat,concat3,uppercasify,xcalloc,xmalloc,xrealloc,xstrdup}.c)
(
    cd "$work"
    cc -w -o web2c/web2c "${includes[@]}" "$web2c"/web2c/{main,web2c-lexer,web2c-parser}.c "${helpers[@]}"
    cc -w -o web2c/fixwrites "${includes[@]}" "$web2c/web2c/fixwrites.c"
    cc -w -o web2c/splitup "${includes[@]}" "$web2c/web2c/splitup.c" "${helpers[@]}"
    tie -c pdftex.ch "$web2c"/pdftexdir/{pdftex.web,tex.ch0} \
        "$web2c"/{tex,tracingstacklevels,partoken-102,partoken,showstream,zlib-fmt}.ch \
        "$web2c"/enctexdir/{enctex1,enctex-pdftex,enctex2}.ch \
        "$web2c"/synctexdir/synctex-{def.ch0,mem.ch0,e-mem.ch0,e-mem.ch1,rec.ch0,rec.ch1,e-rec.ch0,pdf-rec.ch2} \
        "$web2c"/pdftexdir/{pdftex,char-warning-pdftex}.ch "$web2c/tex-binpool.ch" > tie.log
    tangle "$web2c/pdftexdir/pdftex.web" pdftex.ch > tangle.log
    srcdir=$web2c sh "$web2c/web2c/convert" pdftex
)
cp "$work/pdftexd.h" "$work/pdftexcoerce.h" "$here"
