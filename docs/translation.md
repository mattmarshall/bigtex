# How bigtex is translated and tested

`tex.web` goes in, and a TeX written in safe Rust comes out. `pdftex.web` goes
in, and a pdfTeX comes out that runs LaTeX and writes DVI and PDF files. The programs
are not written by hand. What pdfTeX has in C is translated as well, by another
way that is described [below](#pdf-files):

```
tex.web + tex.ch
   │  Web.Change, Web.Tangle     apply the change file, expand the macros
   ▼
Pascal tokens + string pool
   │  PascalH.Parse              the whole program, typed
   ▼
Pascal program
   │  PascalH.Lower              via Polyglot.Rust.Builders (rules_lang)
   ▼
Rust syntax tree (JSON)
   │  json_to_rust
   ▼
tex.rs  +  rust/pascal_rt  +  a few files of rust/programs  →  the `tex` binary
```

```
bazel build //rust/programs:all       # tex, etex, pdftex, mf, tangle, weave, pltotf, tftopl, dvitype, and the test versions
bazel test  //engine/tex:all          # Knuth's TRIP test, every file identical, and TeX Live's sizes
bazel test  //engine/mf:trap_test     # Knuth's TRAP test of METAFONT, every file identical
bazel test  //engine/etex:all         # the same by e-TeX, and the e-TRIP test
bazel test  //engine/pdftex:all       # the same by pdfTeX, its own primitives, and PDF files
bazel test  //engine/plain:web_test   # tex.web and mf.web typeset, 1035 pages, against TeX Live
bazel test  //engine/latex:all        # LaTeX from its sources, and documents to DVI and PDF, against TeX Live
bazel test  //lean:tangle_pool_agreement_test
```

The translator is Polyglot's. Its compiled modules (`Web`, `PascalH`) come with
rules_lang, and this repository holds the change files, the hand-written `main`
functions and the tests.

What the translation does:

- **Nothing is stubbed.** A construct the translator does not understand stops
  it with the line number. There are no fallbacks and no patches to the output.
- **One struct, no `unsafe`.** The translator makes the program's global variables the
  fields of `Tex` and its 329 routines methods, and every crate starts with
  `#![forbid(unsafe_code)]`. The next step divides the struct.
- **Modules by topic.** Knuth's book has 55 parts, and only one call in five stays inside
  its part. Polyglot's `regroup` makes a module of each part and a structure of the
  variables that it declares. A plan,
  [`tex.plan`](../rust/regroup/plans/tex.plan), gives them better names, such as `Memory`
  or `Fonts`, joins some, and moves the few variables that Knuth declares early and uses
  elsewhere. The rest is computed from what a routine reaches, itself and through all it
  calls. One that reaches a single structure becomes its method (`self.memory.link(p)`), one
  that reaches two or three becomes a method of one and takes the others as parameters, and
  one that reaches none becomes a function (`badness(t, s)`). The others stay methods of `Tex`. The program then reads
  its result back, undoes these steps, and stops unless every routine, constant and
  variable is what the translator wrote. The tests run the regrouped programs.
- **Types for integers.** Pascal's ranges are nearly all `i32` here, but Knuth's names for
  them say more. The translator finds which integers a program keeps apart, and gives each
  kind a type: a `Pointer` into `mem`, a `Scaled` dimension, a `CurCmd`. `Pointer + 1` is a
  `Pointer` and the difference of two is a number; two `Scaled` can be added but not
  multiplied; a command code can only be compared. The translator checks that the program is
  the one with plain integers when the types are taken away.
- **Knuth's macros keep their names.** `tex.web` says `link(p)` for the link
  field of a word of memory. TANGLE replaces it by `mem[p].hh.rh`; here it is a
  method, `self.link(p)`, and `link(p):=q` is `self.set_link(p, q)`. That holds
  for the macros that stand for a variable or a value. The rest, such as
  `char_width(f)(i)`, are expanded as TANGLE does it. The translator also reads
  the program with every macro expanded, and stops if the two differ.
- **Knuth's commentary is the documentation.** The text of a section of
  `tex.web` stands on the first routine that the section declares, or on its part of
  the program, and a comment on the routine, field or constant that it follows; each
  ends with its section number, such as §123. A module has the text of its parts, and where
  the text names a routine or a variable, the name is a link. TeX that Markdown cannot show, such as an
  alignment, stays as it is in a code block.
- **`memory_word` is a structure.** A record with variants becomes a `struct` with the fields
  of one of them: `MemoryWord` has `hh`, a `TwoHalves` with `rh` and `lh`. The fields of the
  other variants, such as `int()` and `gr()`, are methods on the same bits, so reading a word
  one way after writing it another is defined. Format files do not depend on the machine.
- **Every `goto` is structured.** A jump forward leaves a labeled block, a jump
  back continues a labeled loop, a jump to the end of a routine returns, and
  jumps that cross become a `match` in a loop.
- **Leaving early is a `Result`.** `jump_out` is a `goto` out of every routine that is
  running. A routine that can end that way returns `Result<T, Exit>`, and its callers hand
  the exit on with `?`. `overflow`, `fatal_error` and `confusion` never return, so they go up
  as values, such as `Exit::Overflow(s, n)`, and run in `go_on` when their callers are gone.
  The translator undoes this and stops if the program is not the one it began with. The
  translated C of pdfTeX has no `Result`, so an exit through it still unwinds.
- **Storage is as narrow as the range.** `array [0..255] of 0..65535` is
  `Box<[u16]>`. Arithmetic is `i32`.

How it is checked:

- `//engine/tex:trip_test` runs the TRIP test as `tripman.tex` describes it.
  `tripin.log`, `trip.log`, the terminal output, `tripos.tex` and the DVI file
  (as DVItype lists it) must be byte for byte what Knuth's TeX wrote. PLtoTF,
  TFtoPL and DVItype are translated from their WEB sources too.
- `//engine/mf:trap_test` runs the TRAP test as `trapman.tex` describes it, on `mf.web`
  with `engine/mf/trap.ch`. `trapin.log`, `trap.log`, the terminal output, the GF file
  (as GFtype lists it) and the TFM file (as TFtoPL does) must be byte for byte what
  Knuth's METAFONT wrote. GFtype is translated too, for this test.
- `//engine/tex:big_test` typesets a file that needs TeX Live's sizes, and the
  DVI file must be the one TeX Live wrote; see below.
- `//engine/plain:web_test` typesets the programs themselves. WEAVE, translated
  from `weave.web`, makes TeX documents of `tex.web` and `mf.web`, and `tex`
  typesets them with `plain.tex`. The documents and the DVI files (536 and 499
  pages) must be the ones that TeX Live 2023 makes. The checksums of its files
  are in `engine/plain/texlive/`.
- `//engine/latex:documents_test` does the same for LaTeX, and
  `//engine/latex:pdf_test` and `//engine/pdftex:pdf_test` for PDF files; see
  below.
- `//engine/etex:trip_test` and `//engine/etex:etrip_test` do the same for
  e-TeX, and the tests of `//engine/pdftex` for pdfTeX; see below.
- `Web.Tangle` agrees with TeX Live's `tangle` token for token on tex, mf,
  pdftex, tangle, pltotf, tftopl and dvitype (`lean/Web/tangle_agreement.py`),
  and with Knuth's TANGLE, run as translated Rust, on the string pool.

## TeX Live's sizes

`tex.web` as Knuth distributes it has 30000 words of memory, 16-bit pointers
and room for 75 fonts. Two change files make it as large as TeX Live's TeX:

- `engine/tex/wide.ch` is the layout of a word of memory: pointers of 28 bits
  and quarterwords of 16, so that a font number can pass 255. Every TeX here
  has it, the one for the TRIP test too, so the TRIP test is passed with the
  layout that is used every day.
- `engine/tex/tex.ch` is the sizes of TeX Live 2023's `texmf.cnf`: 5,000,000
  words of memory, 9000 fonts, 615,000 control sequences, 500,000 strings, and
  the rest. They are constants of the program, as Knuth wrote it, where TeX
  Live reads them when it starts.

`//engine/tex:big_test` runs `engine/tex/big/big.tex`, which loads 300 fonts,
defines 20,000 control sequences and builds a box of 78,000 characters, 229,098
words of memory in all. The DVI file must be byte for byte the one TeX Live
2023 wrote for the same file. The
transcript reports the memory used: the words of memory, the words of font
information and the stack positions are TeX Live's numbers. The lines that
differ are listed in `engine/tex/big/tex.diff`: the banner, the strings that
web2c adds, and the hash table, which TeX Live writes as 15000+600000.

One limit is still Knuth's: 255 hyphenation operations for a language, where
TeX Live allows 65535.

The tables come to 140 MB, nearly all of it never touched. An optimized
program gets them from the system already clear, so TeX starts in 8 ms;
`web_rust_binary` therefore optimizes whatever the compilation mode.

## Files and characters

The programs for everyday use also read their input as TeX Live's do:

- `engine/tex/tex.ch` lets all 256 characters in, and asks the clock for the
  date. The date is in Greenwich time, because the Rust library knows no time
  zones.
- `engine/tex/names.ch` has TeX Live's rules for file names: names in quotes or
  braces can have spaces in them, the extension begins at the last dot, and
  `\input name` finds `name.tex` or `name`.
- `rust/programs/search.rs` looks for files in the current directory and then
  in the directories of `TEXINPUTS`, `TEXFONTS` and `TEXFORMATS`. A directory
  that ends in `//` stands for the tree below it. The configuration files of
  TeX Live are not read.

## e-TeX

e-TeX is `tex.web` with a change file, and that is how it is built here: the
change files are applied one after another, each to the result of the one
before.

| Program | Change files, in order |
| --- | --- |
| `tex` | `tex/external.ch`, `tex/wide.ch`, `tex/tex.ch`, `tex/names.ch`, `tex/real.ch` |
| `tex_trip` | `tex/wide.ch`, `tex/trip.ch`, `tex/single.ch` |
| `etex` | `etex.ch`, `etex/standalone.ch`, `tex/external.ch`, `tex/wide.ch`, `tex/tex.ch`, `tex/names.ch`, `tex/real.ch` |
| `etex_trip` | `etex.ch`, `etex/standalone.ch`, `tex/wide.ch`, `tex/trip.ch`, `etex/trip.ch`, `tex/single.ch` |
| `etex_etrip` | `etex.ch`, `etex/standalone.ch`, `tex/wide.ch`, `tex/trip.ch`, `etex/trip.ch`, `tex/real.ch` |

`etex.ch` is TeX Live's, fetched at a pinned commit and applied as it is. It
expects one thing from web2c's change file, the limit on nested expansions,
which `engine/etex/standalone.ch` supplies, and it needs more room for
strings than the TRIP test's sizes give, which `engine/etex/trip.ch`
supplies. The others are in `engine/tex`, and each says at its top why it
exists. `//engine/etex:big_test` is the test of the sizes again, by e-TeX.

The test is the one in "A torture test for e-TeX" (`etripman.tex`):

- **TRIP in compatibility mode.** e-TeX has to behave as TeX. Its logs and
  terminal output differ from Knuth's in the program's name and in the string
  statistics, and in nothing else; `tripos.tex` and the DVI listing are the
  same files.
- **TRIP in extended mode.** The manual lists the differences from the first
  run item by item, and those are the differences found, plus one help message
  that TeX Live's `etex.ch` has extended since.
- **e-TRIP.** The master files are the ones TeX Live's e-TeX wrote. Ours
  differ in the name, the date, `./` before file names, and the statistics of
  memory, strings and hyphenation exceptions, which web2c keeps in its own
  way. Every line about what e-TeX typesets is the same, and so is
  `etrip.out`.

"Differs in nothing else" is checked, not claimed: each test writes down every
difference it finds, and that list must be byte for byte the one in
`engine/etex/expected/`. Knuth's logs show glue ratios in single precision and
TeX Live's in double, which is why the test has two versions of the program.

## pdfTeX

`pdftex.web` has e-TeX in it already, and it is written for web2c: it has
arrays whose size is set when the program runs, routines that are only
declared because their bodies are in C, and expressions that mean something
else in C than in Pascal. `PascalH` reads that dialect as web2c does.

| Program | Change files, in order |
| --- | --- |
| `pdftex` | `etex/standalone.ch`, `pdftex/standalone.ch`, `pdftex/newer.ch`, `pdftex/external.ch`, `tex/wide.ch`, `tex/tex.ch`, `tex/names.ch`, `pdftex/everyday.ch`, `tex/real.ch` |
| `pdftex_trip` | `etex/standalone.ch`, `pdftex/standalone.ch`, `pdftex/newer.ch`, `pdftex/external.ch`, `tex/wide.ch`, `tex/trip.ch`, `etex/trip.ch`, `pdftex/trip.ch`, `tex/single.ch` |
| `pdftex_etrip` | the same with `tex/real.ch` for `tex/single.ch` |
| `pdftex_2023` | those of `pdftex` without `pdftex/newer.ch`, on the `pdftex.web` of TeX Live 2023 |

- `engine/pdftex/standalone.ch` supplies what pdftex.web expects from TeX
  Live's change files and C headers. `newer.ch` does so for what is newer than
  TeX Live 2023.
- `engine/pdftex/external.ch` declares the routines that TeX Live writes in C.
  The translator makes a trait of them, `External`. Most of its routines are
  TeX Live's C, translated to Rust, and the others are in
  `rust/programs/pdftex_externals.rs`; see below.
- `engine/pdftex/everyday.ch` is what TeX Live configures for its pdfTeX
  formats.

The tests are e-TeX's, with lists of differences of their own in
`engine/pdftex/expected/` (one line of the e-TRIP list, `\insert0{` for
`\vadjust{`, is a slip of pdfTeX that TeX Live's binary prints too), and `//engine/pdftex:dvimode_test`. That one runs
`engine/pdftex/dvimode/dvimode.tex`, which uses pdfTeX's primitives for
strings, files, random numbers, protruding and expanded fonts, letterspacing,
file names and more. The DVI file and everything the primitives expand to must
be what TeX Live 2023 wrote.

## PDF files

Pages, fonts as TeX sees them, links, outlines and the file itself are in
`pdftex.web`. The rest is about 9,400 lines of C in TeX Live's `pdftexdir`: font
maps, encodings, the four kinds of fonts, images, color stacks, object tables.
It uses libpng, zlib and libmd5, and xpdf, which is C++, for the pages of other PDF
files. All of that is translated too, from TeX Live 2023, by Polyglot's reader of
whole C and C++ programs:

```
19 C files of pdftexdir, 10 of libpng, 8 of zlib, 1 of libmd5,
pdftoepdf.cc and 50 files of xpdf
   │  c_to_rust of rules_lang    Clang's syntax trees, then Polyglot's reader
   ▼
   │  rust/texlive_c/lower.mjs   each C function a method of `Tex`
   ▼
rust/texlive_c/pdftex_c.rs       78,000 lines, 2,016 functions
```

- **It has no `unsafe` either.** What C can point to is in an explicit memory,
  `memory.rs`. A pointer is a block and an offset. A use after
  `free`, a null pointer and an access outside a block stop the program.
- **A class of C++ is a structure, and a method is a function.** Polyglot first
  writes the C that says the same as the C++. A call of a virtual function looks at
  the number of the class.
- **TeX and the C share what they shared before.** The C reads and sets the
  fields of `Tex` and calls its methods, and TeX calls the C through `External`.
- **The build translates it.** `rust/texlive_c/sources.bzl` pins the C and C++ files,
  and nothing translated is checked in. The Clang and the header files of the C library
  come with rules_lang, so every machine makes the same Rust. Checked in are the two
  headers in `rust/texlive_c/web2c` that tell the C what `pdftex.web` has, which TeX
  Live's own translator writes.

By hand are the search for files (`search.rs`, after kpathsea), the clock, POSIX
regular expressions for `\pdfmatch` (`regex.rs`, after the C library), and in
`pdftex_externals.rs` what joins all these.

The C is that of 2023 for both `pdftex` and `pdftex_2023`. TeX Live has since
changed a few details of it, such as the names of keys in PDF 2.0.

`//engine/pdftex:pdf_test` compares whole PDF files with TeX Live 2023's, byte
for byte. `text.tex` has fonts that are slanted, extended, encoded anew,
expanded, letterspaced and virtual; `page.tex` has colors, matrices, links,
outlines, threads, forms and objects, plain and in object streams; `fonts.tex`
has a TrueType and a bitmap font; `images.tex` has JPEG files and 49 PNG files,
one of every kind, and is written with three settings; `pages.tex` includes every
page of all these files, and of one written by hand that has to be repaired. pdfTeX
changed how it places words after 2023, so the test uses `pdftex_2023`, the
same change files and the same C on the `pdftex.web` of that year. The
outline fonts are in `engine/fonts/type1`.

By hand, documents with `hyperref`, TikZ, `microtype`, Times, `memoir` and
`babel` on a TeX Live tree gave the same PDF files too, and so did `beamer` and
`pdfpages`, and pages from 531 PDF files that were on one machine. Of 600 damaged
PDF files TeX Live's pdfTeX crashed on 43; the Rust one stopped with a message.

## LaTeX

The Rust pdfTeX builds LaTeX from its own sources and typesets with it:

```
bazel build //engine/latex              # latex.fmt, and the files LaTeX reads
bazel run   //engine/latex:run -- paper # paper.tex of this directory to paper.dvi
bazel run   //engine/latex:run -- --pdf paper # and to paper.pdf
```

LaTeX is distributed as documented sources and scripts that unpack them.
`engine/latex/sources.bzl` pins the 184 files it takes, by commit and
checksum: LaTeX 2023-11-01 PL1, the LaTeX3 kernel of 2024-01-22, `multicol`,
and the Unicode data the kernel reads. `engine/latex/build.sh` makes the plain
format, runs the scripts with it, and makes `latex.fmt` from what they write.
No other TeX takes part. The font metrics in `engine/fonts` are TeX Live's.

`//engine/latex:documents_test` compares all of this with TeX Live 2023:

- The 194 unpacked files that TeX Live has too are the same files.
- The transcript of making the format differs in the banner, the first line of
  input and the statistics of memory.
- `small2e`, `sample2e` and three of LaTeX's sources, which are documents of
  137 pages in all, give the same DVI files.

`//engine/latex:pdf_test` makes PDF files of `small2e` and `sample2e`, which
must be TeX Live's.

As before, `engine/latex/expected/documents.diff` lists every line of the
transcripts that differs, and `engine/latex/texlive/README.md` says how TeX
Live's files were made.

The pdfTeX here also reads a whole TeX Live tree:

```
T=/usr/share/texlive/texmf-dist
export TEXINPUTS=/var/lib/texmf/tex//:$T/tex/latex//:$T/tex/generic//:$T/tex//
export TEXFONTS=$T/fonts/tfm// VFFONTS=$T/fonts/vf//
export T1FONTS=$T/fonts/type1// ENCFONTS=$T/fonts/enc//     # for PDF files
export TEXFONTMAPS=/var/lib/texmf/fonts/map//
pdftex '*latex.ini'
pdftex '&latex sample2e'
```

Two larger comparisons were run by hand on such a tree, with the same DVI
files as TeX Live's: a document that uses some 25 packages (`amsmath`,
`hyperref`, `babel`, `natbib`, `longtable` and others), and `source2e`, the
1126 pages of LaTeX's own source, with a stand-in for the `alphalph` package.
It takes about as long as TeX Live's. They are not Bazel tests, because their
packages are not pinned here.
