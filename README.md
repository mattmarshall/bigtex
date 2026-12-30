# bigtex

TeX, e-TeX, pdfTeX and LaTeX in Rust, translated by the build.

Knuth's `tex.web` goes in, and a TeX in safe Rust comes out. `pdftex.web` goes in
together with the C and C++ that TeX Live links to it, and a pdfTeX comes out that
runs LaTeX. From the sources of TeX Live 2023 it writes the same DVI and PDF files as
the program of TeX Live 2023, byte for byte.
None of the translated Rust is written by hand or checked in: Bazel fetches the
original sources at pinned versions and translates them.

The translators are [Polyglot](https://polyglot.marsh.build)'s. They come from the
public Bazel module [rules_lang](https://github.com/tomato-bazel/rules_lang), and
bigtex is the example of what they can do with a large old program.

## Try it

You need [Bazelisk](https://github.com/bazelbuild/bazelisk), or Bazel 7.4.1. The
first build downloads a Lean toolchain of about 2.5 GB. It does not need a TeX
installation.

```sh
bazel run //engine/latex:run -- --pdf paper   # paper.tex of this directory to paper.pdf
bazel run //engine/latex:run -- paper         # to paper.dvi

bazel build //rust/programs:all   # tex, etex, pdftex, mf, tangle, weave, pltotf, tftopl, dvitype
bazel test  //...
```

The LaTeX here is the kernel and `multicol`, built from their documented sources
by the Rust pdfTeX itself. [With a TeX Live tree](docs/translation.md#latex) the
same program runs any package that is installed there.

## How it works

```
tex.web, pdftex.web, …  +  change files          C and C++ of pdfTeX, libpng, zlib, xpdf
   │  Web.Tangle    expand the macros               │  Clang          syntax trees
   │  PascalH.Parse the whole program, typed        │  c_to_rust      explicit memory,
   │  PascalH.Lower every goto structured           │                 classes as structures
   ▼                                                ▼
one `struct Tex`, a method for each routine  ◄──►  2,016 functions, methods of the same `Tex`
```

- **Nothing is stubbed.** A construct that a translator does not understand stops
  the build. There are no fallbacks and no patches to the output.
- **No `unsafe`.** What C can point to is in an explicit memory: a use after `free` or
  an access outside a block stops the program.
- **Little is written by hand:** the change files, the search for files, the clock,
  POSIX regular expressions, and the runtime library for Pascal's files and records.

[docs/translation.md](docs/translation.md) has the details, program by program.

**To read the Rust**, start with its [documentation](https://mattmarshall.github.io/bigtex/),
or look at the branch
[`rust/v0.2.0`](https://github.com/mattmarshall/bigtex/tree/rust/v0.2.0). It has nothing but
the generated code, as a Cargo workspace whose modules go by topic, such as
`tex::memory::nodes` and `tex::paragraph::hyphenate`. The older
[`rust/v0.0.1`](https://github.com/mattmarshall/bigtex/tree/rust/v0.0.1) has a file for each
part of Knuth's programs instead. CI writes both the site and the branch when a change on
`main` changes the code.

## How it is checked

Every test compares files byte for byte. Where a difference from the original is
expected, such as the program's name, the list of differences is checked instead.

| Program | Test |
| --- | --- |
| TeX | Knuth's TRIP test. `tex.web` and `mf.web` typeset, 1,035 pages, against TeX Live. A file that needs TeX Live's sizes: 300 fonts, 229,098 words of memory |
| e-TeX | TRIP in both modes, and e-TRIP |
| pdfTeX | The same, its own primitives, and PDF files with every kind of font and image it reads and with pages of other PDF files |
| METAFONT | Knuth's TRAP test |
| LaTeX | The format built from its sources; documents of 137 pages to DVI, and two to PDF, against TeX Live |
| TANGLE | The string pool that Polyglot's TANGLE makes of `tex.web` against the one that Knuth's makes, itself running as translated Rust |

By hand, `source2e` (1,126 pages), a document with 25 packages, `beamer`, TikZ, and pages
of 531 PDF files gave TeX Live's files too.

`tex` takes 0.34 s for the 536 pages of `tex.web`, where TeX Live's takes 0.27 s.
pdfTeX takes one to two times as long as TeX Live's on LaTeX documents, and two and a
half times when it compresses several megabytes.

## Limits

- The Rust is faithful, not yet idiomatic. Its routines have the shape of Pascal and C, with
  their names, and nearly half of TeX's are methods of the whole program, because whatever
  can report an error can reach almost everything. Knuth's macros and his commentary are
  in it, as methods and as documentation.
- METAFONT passes Knuth's TRAP test, but no test makes a real font with it yet.
- `texmf.cnf` is not read. Directories come from `TEXINPUTS`, `TEXFONTS` and
  similar variables, and the date is in UTC.
- `pdftex` is made from a newer `pdftex.web`, which places words differently after a
  change of font, with the C of TeX Live 2023. The PDF tests use `pdftex_2023`, where
  both are of that year.

## Where things are

| Directory | What it has |
| --- | --- |
| `engine/` | The pinned sources, the change files, and the tests of each program |
| `rust/programs` | The programs, and what is written by hand for them |
| `rust/texlive_c` | The translation of pdfTeX's C and C++ |
| `rust/pascal_rt` | The runtime library of the translated Pascal |
| `rust/regroup` | The names of the topics of each program, for the tool that puts it in order |
| `rust/export` | What makes the branch `rust/v0.2.0` of the generated Rust |
| `lean/` | The calls of the translator, and a [model of WEB and CWEB](docs/literate.md) with proofs that parsing loses nothing |
| `cweb/`, `web/` | CWEB built by Bazel, and rules that tangle WEB and CWEB files |

## License

The GNU General Public License, version 2 or any later version: see
[LICENSE](LICENSE). pdfTeX and xpdf are under the GPL, and so is their translation.
The fonts, Knuth's files and other files that are not ours keep
[their own terms](THIRD_PARTY.md).
