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
| [`tex/src/part_09_dynamic_memory_allocation.rs`](tex/src/part_09_dynamic_memory_allocation.rs) | One of the 55 parts of `tex.web`. Knuth's commentary is the documentation, and `§` gives the section of the book |
| [`tex/src/part_38_breaking_paragraphs_into_lines.rs`](tex/src/part_38_breaking_paragraphs_into_lines.rs) | Line breaking |
| [`tex/src/main.rs`](tex/src/main.rs) | The structure `Tex`, whose fields are the global variables, and `main` |
| [`mf/src`](mf/src) | METAFONT |
| [`pdftex/src/pdftex_c`](pdftex/src/pdftex_c) | pdfTeX's C, xpdf, libpng and zlib, one Rust file for each C file |
| [`pascal_rt/src`](pascal_rt/src) | The runtime library, written by hand |

`clock.rs`, `search.rs`, `regex.rs`, `args.rs`, `*_externals.rs` and the `main` functions
are written by hand too. `main.rs` includes them with `include!`.

## Build

```sh
cargo build --release
cargo doc --open -p tex --document-private-items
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
