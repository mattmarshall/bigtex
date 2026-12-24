# Vendored real WEB test fixtures

- `tangle.web` — Knuth's TANGLE, the WEB literate source. Header states it is
  "not copyrighted and can be used freely." 130 KB, 3324 lines, 189 sections.
- `tangle.ch` — the web2c change file for tangle (TeX Live). 30 KB, 61 changes.
- `pdftex.web` — pdfTeX's full integrated WEB source (before web2c change-files
  get tied in). 1.5 MB, 40 334 lines. The actual engine source; ~12× the size
  of tangle.web. Used by `//lean:pdftex_parse_test` to push the same
  diagnostic loop landed for tangle.web onto a real-engine workload.

Source: github.com/TeX-Live/pdftex @ stable,
`source/src/texk/web2c/{tangle.web,tangle.ch,pdftexdir/pdftex.web}`.

Used by `//lean:real_tangle_test` to exercise the dep-free `Literate` phases on
genuine WEB source: lexer round-trip, section parsing, and `@x/@y/@z`
change-file application (including a targeted check of `tangle.ch`'s first
change — the `\def\title{TANGLE}` → `\def\title{TANGLE changes for C}` replacement).
