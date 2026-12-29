# Files with terms of their own

bigtex is under the [GNU General Public License](LICENSE), version 2 or any later
version. These files in the repository come from others, unchanged, under their own
terms:

| Files | From | Terms |
| --- | --- | --- |
| `lean/testdata/pdftex.web` | pdfTeX, Hàn Thế Thành | GPL, version 2 or later. The e-TeX notice in it asks that `etex.ch` stay unchanged |
| `lean/testdata/tangle.web` | Donald E. Knuth | Not copyrighted |
| `lean/testdata/tangle.ch`, `rust/texlive_c/web2c/*.h` | TeX Live's web2c | See TeX Live |
| `engine/plain/*.tex` | Donald E. Knuth | Free to copy, as long as a changed file gets another name |
| `engine/fonts/*.tfm`, `engine/pdftex/pdf/fonts/dpi600` | Metrics and letters of Computer Modern and related fonts, as in TeX Live | The fonts' own |
| `engine/fonts/type1/*.pfb`, except the two below | American Mathematical Society | [SIL Open Font License 1.1](LICENSES/OFL-1.1.txt) |
| `engine/fonts/type1/lmr10.pfb`, `lm-*.enc` | Latin Modern, B. Jackowski and J. M. Nowacki | [GUST Font License](http://tug.org/fonts/licenses/GUST-FONT-LICENSE.txt) |
| `engine/fonts/type1/pdftexspace.pfb` | pdfTeX | Public domain |
| `engine/pdftex/pdf/fonts/LiberationSerif-Italic.ttf` | Liberation Fonts, Google and Red Hat | [SIL Open Font License 1.1](LICENSES/OFL-1.1.txt) |

The build fetches more, also unchanged: Knuth's programs, e-TeX's change file,
LaTeX, and the C and C++ of pdfTeX, libpng, zlib, libmd5 and xpdf. The `pdftex`
program has all of that C in it. xpdf 4.04 may be used under version 2 or
version 3 of the GPL and no other, so the same holds for a `pdftex` that you
pass on. The notices of [libpng](LICENSES/libpng.txt), [zlib](LICENSES/zlib.txt) and
[libmd5](LICENSES/libmd5.txt) go with it.
