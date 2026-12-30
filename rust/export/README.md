# The Rust that bigtex generates

TeX, pdfTeX with e-TeX in it, and METAFONT in Rust without `unsafe`, and TANGLE, WEAVE,
PLtoTF, TFtoPL and DVItype. Nobody wrote this code: [bigtex](https://github.com/mattmarshall/bigtex)
translates it during its build, from Knuth's WEB programs and from the C and C++ of
TeX Live's pdfTeX. This branch has only the result, so that you can read it here.

**Don't change it here.** The branch is written by bigtex's CI, one commit for each change
of the generated code. The commit messages name the commit of `main` they come from.

## Where to start

| | |
| --- | --- |
| [`tex/src/lib.rs`](tex/src/lib.rs) | The list of TeX's modules, and the structure `Tex`, which has one structure for each topic |
| [`tex/src/memory.rs`](tex/src/memory.rs) | Dynamic memory. Knuth's commentary is the documentation, and `§` gives the section of the book |
| [`tex/src/paragraph.rs`](tex/src/paragraph.rs) | Line breaking |
| [`mf/src`](mf/src) | METAFONT |
| [`pdftex/src/c`](pdftex/src/c) | pdfTeX's C, xpdf, libpng and zlib, one Rust file for each C file |
| [`pascal_rt/src`](pascal_rt/src) | The runtime library, written by hand |

The same documentation is at <https://mattmarshall.github.io/bigtex/>. The branch
[`rust/v0.0.1`](https://github.com/mattmarshall/bigtex/tree/rust/v0.0.1) has the programs in
the order of the books, with a file for each part, and
[`rust/v0.1.0`](https://github.com/mattmarshall/bigtex/tree/rust/v0.1.0) has them by topic, but
with `i32` for every integer. In
[`rust/v0.2.0`](https://github.com/mattmarshall/bigtex/tree/rust/v0.2.0) `jump_out` still
unwinds, and a routine that needs two structures is a method of the whole program.

In `tex` and `pdftex` the modules `system::clock`, `system::search` and `system::regex`, and
what joins the C to TeX, are written by hand too, and so are `args.rs` and the `main`
functions.

## Build

```sh
cargo build --release
cargo doc --open --no-deps -p tex
```

It needs only Rust's standard library; with `cargo run`, add `--release`. bigtex's
[README](https://github.com/mattmarshall/bigtex#readme) says how it is tested, and how to
make a format file and typeset with it.

## Terms

The whole is under the [GNU General Public License](LICENSE), version 2 or later, except
that `pdftex` contains xpdf 4.04, which allows only version 2 or version 3. All of it is
an altered version of the original programs and must not be taken for them:

- `tex.web` is copyright (C) 1982 and `mf.web` copyright (C) 1984 by D. E. Knuth. Both may be
  modified as long as the result has another name. TANGLE, WEAVE, PLtoTF, TFtoPL and
  DVItype are not copyrighted. TeX is a trademark of the American Mathematical Society.
- pdfTeX is copyright 1996-2026 Hàn Thế Thành. The e-TeX in it is copyright (C) 1999-2015
  by P. Breitenlohner (1994, 98 by the NTS team).
- xpdf is copyright 1996-2022 Glyph & Cog, LLC.
- [libpng](LICENSES/libpng.txt), [zlib](LICENSES/zlib.txt) and [libmd5](LICENSES/libmd5.txt) have
  notices of their own.
