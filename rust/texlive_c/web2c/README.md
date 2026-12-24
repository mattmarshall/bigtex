# Headers from web2c

`pdftexd.h` and `pdftexcoerce.h` tell the C of pdfTeX which variables and
routines `pdftex.web` has. web2c, the translator of TeX Live, writes them while
it makes C of `pdftex.web`. That C is not used here; only these declarations are.
They are unchanged, and belong to the same commit of TeX Live as `../sources.bzl`.

`make.sh` makes them again from a checkout of that commit.
