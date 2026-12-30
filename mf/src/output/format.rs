//! The generic font file format.
//!
//! # Generic font file format
//!
//! Part 46 of the book, §1142 to §1148.
//!
//! ## §1142
//!
//! The most important output produced by a typical run of METAFONT is the
//! “generic font” (`GF`) file that specifies the bit patterns of the
//! characters that have been drawn. The term *generic* indicates that
//! this file format doesn’t match the conventions of any name-brand manufacturer;
//! but it is easy to convert `GF` files to the special format required by
//! almost all digital phototypesetting equipment. There’s a strong analogy
//! between the `DVI` files written by TeX and the `GF` files written
//! by METAFONT; and, in fact, the file formats have a lot in common.
//!
//! A `GF` file is a stream of 8-bit bytes that may be
//! regarded as a series of commands in a machine-like language. The first
//! byte of each command is the operation code, and this code is followed by
//! zero or more bytes that provide parameters to the command. The parameters
//! themselves may consist of several consecutive bytes; for example, the
//! ‘[`boc`]’ (beginning of character) command has six parameters, each of
//! which is four bytes long. Parameters are usually regarded as nonnegative
//! integers; but four-byte-long parameters can be either positive or
//! negative, hence they range in value from `-2^31` to `2^31-1`.
//! As in `TFM` files, numbers that occupy
//! more than one byte position appear in BigEndian order,
//! and negative numbers appear in two’s complement notation.
//!
//! A `GF` file consists of a “preamble,” followed by a sequence of one or
//! more “characters,” followed by a “postamble.” The preamble is simply a
//! [`pre`] command, with its parameters that introduce the file; this must come
//! first.  Each “character” consists of a [`boc`] command, followed by any
//! number of other commands that specify “black” pixels,
//! followed by an [`eoc`] command. The characters appear in the order that METAFONT generated them. If we ignore no-op commands (which are allowed between any
//! two commands in the file), each [`eoc`] command is immediately followed by a
//! [`boc`] command, or by a [`post`] command; in the latter case, there are no
//! more characters in the file, and the remaining bytes form the postamble.
//! Further details about the postamble will be explained later.
//!
//! Some parameters in `GF` commands are “pointers.” These are four-byte
//! quantities that give the location number of some other byte in the file;
//! the first file byte is number 0, then comes number 1, and so on.
//!
//! ## §1143
//!
//! The `GF` format is intended to be both compact and easily interpreted
//! by a machine. Compactness is achieved by making most of the information
//! relative instead of absolute. When a `GF`-reading program reads the
//! commands for a character, it keeps track of two quantities: (a) the current
//! column number, `m`; and (b) the current row number, `n`.  These are 32-bit
//! signed integers, although most actual font formats produced from `GF`
//! files will need to curtail this vast range because of practical
//! limitations. (METAFONT output will never allow `|m|` or `|n|` to get extremely large, but the `GF` format tries to be more general.)
//!
//! How do `GF`’s row and column numbers correspond to the conventions
//! of TeX and METAFONT? Well, the “reference point” of a character, in TeX’s
//! view, is considered to be at the lower left corner of the pixel in row 0
//! and column 0. This point is the intersection of the baseline with the left
//! edge of the type; it corresponds to location `(0,0)` in METAFONT programs.
//! Thus the pixel in `GF` row 0 and column 0 is METAFONT’s unit square, comprising the
//! region of the plane whose coordinates both lie between 0 and 1. The
//! pixel in `GF` row `n` and column `m` consists of the points whose METAFONT coordinates `(x,y)` satisfy `m<=x<=m+1` and `n<=y<=n+1`.  Negative values of
//! `m` and `x` correspond to columns of pixels *left* of the reference
//! point; negative values of `n` and `y` correspond to rows of pixels *below* the baseline.
//!
//! Besides `m` and `n`, there’s also a third aspect of the current
//! state, namely the `paint_switch`, which is always either [`black`] or
//! [`white`]. Each `paint` command advances `m` by a specified amount `d`,
//! and blackens the intervening pixels if `paint_switch=black`; then
//! the `paint_switch` changes to the opposite state. `GF`’s commands are
//! designed so that `m` will never decrease within a row, and `n` will never
//! increase within a character; hence there is no way to whiten a pixel that
//! has been blackened.
//!
//! ## §1144
//!
//! Here is a list of all the commands that may appear in a `GF` file. Each
//! command is specified by its symbolic name (e.g., [`boc`]), its opcode byte
//! (e.g., 67), and its parameters (if any). The parameters are followed
//! by a bracketed number telling how many bytes they occupy; for example,
//! ‘`d[2]`’ means that parameter `d` is two bytes long.
//!
//! - [`paint_0`] 0. This is a `paint` command with `d=0`; it does
//! nothing but change the `paint_switch` from [`black`] to [`white`] or vice versa.
//!
//! - `paint_1` through `paint_63` (opcodes 1 to 63).
//! These are `paint` commands with `d=1` to 63, defined as follows: If
//! `paint_switch=black`, blacken `d` pixels of the current row `n`,
//! in columns `m` through `m+d-1` inclusive. Then, in any case,
//! complement the `paint_switch` and advance `m` by `d`.
//!
//! - [`paint1`] 64 `d[1]`. This is a `paint` command with a specified
//! value of `d`; METAFONT uses it to paint when `64<=d<256`.
//!
//! - `paint2` 65 `d[2]`. Same as [`paint1`], but `d` can be as high
//! as 65535.
//!
//! - `paint3` 66 `d[3]`. Same as [`paint1`], but `d` can be as high
//! as `2^24-1`. METAFONT never needs this command, and it is hard to imagine
//! anybody making practical use of it; surely a more compact encoding will be
//! desirable when characters can be this large. But the command is there,
//! anyway, just in case.
//!
//! - [`boc`] 67 `c[4]` `p[4]` `min_m[4]` `max_m[4]` `min_n[4]`
//! `max_n[4]`. Beginning of a character:  Here `c` is the character code, and
//! `p` points to the previous character beginning (if any) for characters having
//! this code number modulo 256.  (The pointer `p` is `-1` if there was no
//! prior character with an equivalent code.) The values of registers `m` and `n`
//! defined by the instructions that follow for this character must
//! satisfy `min_m<=m<=max_m` and `min_n<=n<=max_n`.  (The values of `max_m` and
//! `min_n` need not be the tightest bounds possible.)  When a `GF`-reading
//! program sees a [`boc`], it can use `min_m`, `max_m`, `min_n`, and `max_n` to
//! initialize the bounds of an array. Then it sets `m:=min_m`, `n:=max_n`, and
//! `paint_switch:=white`.
//!
//! - [`boc1`] 68 `c[1]` `del_m[1]` `max_m[1]` `del_n[1]` `max_n[1]`.
//! Same as [`boc`], but `p` is assumed to be `-1`; also `del_m=max_m-min_m`
//! and `del_n=max_n-min_n` are given instead of `min_m` and `min_n`.
//! The one-byte parameters must be between 0 and 255, inclusive.
//! (This abbreviated [`boc`] saves 19 bytes per character, in common cases.)
//!
//! - [`eoc`] 69. End of character: All pixels blackened so far
//! constitute the pattern for this character. In particular, a completely
//! blank character might have [`eoc`] immediately following [`boc`].
//!
//! - [`skip0`] 70. Decrease `n` by 1 and set `m:=min_m`,
//! `paint_switch:=white`.  (This finishes one row and begins another,
//! ready to whiten the leftmost pixel in the new row.)
//!
//! - [`skip1`] 71 `d[1]`. Decrease `n` by `d+1`, set `m:=min_m`, and set
//! `paint_switch:=white`. This is a way to produce `d` all-white rows.
//!
//! - `skip2` 72 `d[2]`. Same as [`skip1`], but `d` can be as large
//! as 65535.
//!
//! - `skip3` 73 `d[3]`. Same as [`skip1`], but `d` can be as large
//! as `2^24-1`. METAFONT obviously never needs this command.
//!
//! - [`new_row_0`] 74. Decrease `n` by 1 and set `m:=min_m`,
//! `paint_switch:=black`.  (This finishes one row and begins another,
//! ready to *blacken* the leftmost pixel in the new row.)
//!
//! - `new_row_1` through `new_row_164` (opcodes 75 to 238). Same as
//! [`new_row_0`], but with `m:=min_m+1` through `min_m+164`, respectively.
//!
//! - [`xxx1`] 239 `k[1]` `x[k]`. This command is undefined in
//! general; it functions as a `(k+2)`-byte `no_op` unless special `GF`-reading
//! programs are being used. METAFONT generates `xxx` commands when encountering
//! a `special` string; this occurs in the `GF` file only between
//! characters, after the preamble, and before the postamble. However,
//! `xxx` commands might appear within characters,
//! in `GF` files generated by other
//! processors. It is recommended that `x` be a string having the form of a
//! keyword followed by possible parameters relevant to that keyword.
//!
//! - `xxx2` 240 `k[2]` `x[k]`. Like [`xxx1`], but `0<=k<65536`.
//!
//! - [`xxx3`] 241 `k[3]` `x[k]`. Like [`xxx1`], but `0<=k<`.
//! METAFONT uses this when sending a `special` string whose length exceeds 255.
//!
//! - `xxx4` 242 `k[4]` `x[k]`. Like [`xxx1`], but `k` can be
//! ridiculously large; `k` mustn’t be negative.
//!
//! - [`yyy`] 243 `y[4]`. This command is undefined in general;
//! it functions as a 5-byte `no_op` unless special `GF`-reading programs
//! are being used. METAFONT puts [`scaled`] numbers into [`yyy`]’s, as a
//! result of `numspecial` commands; the intent is to provide numeric
//! parameters to `xxx` commands that immediately precede.
//!
//! - `no_op` 244. No operation, do nothing. Any number of `no_op`’s
//! may occur between `GF` commands, but a `no_op` cannot be inserted between
//! a command and its parameters or between two parameters.
//!
//! - [`char_loc`] 245 `c[1]` `dx[4]` `dy[4]` `w[4]` `p[4]`.
//! This command will appear only in the postamble, which will be explained shortly.
//!
//! - `char_loc0` 246 `c[1]` `dm[1]` `w[4]` `p[4]`.
//! Same as [`char_loc`], except that `dy` is assumed to be zero, and the value
//! of `dx` is taken to be `65536*dm`, where `0<=dm<256`.
//!
//! - [`pre`] 247 `i[1]` `k[1]` `x[k]`.
//! Beginning of the preamble; this must come at the very beginning of the
//! file. Parameter `i` is an identifying number for `GF` format, currently
//! 131\. The other information is merely commentary; it is not given
//! special interpretation like `xxx` commands are. (Note that `xxx`
//! commands may immediately follow the preamble, before the first [`boc`].)
//!
//! - [`post`] 248. Beginning of the postamble, see below.
//!
//! - [`post_post`] 249. Ending of the postamble, see below.
//!
//! Commands 250–255 are undefined at the present time.
//!
//! ## §1145
//!
//! METAFONT refers to the following opcodes explicitly.
//!
//! ## §1146
//!
//! The last character in a `GF` file is followed by ‘[`post`]’; this command
//! introduces the postamble, which summarizes important facts that METAFONT has
//! accumulated. The postamble has the form
//!
//! ~~~text
//! \vbox{\halign{\hbox{#\hfil}\cr
//!   |post| |p[4]| |ds[4]| |cs[4]| |hppp[4]| |vppp[4]|
//!    |min_m[4]| |max_m[4]| |min_n[4]| |max_n[4]|\cr
//!   $\langle\,$character locators$\,\rangle$\cr
//!   |post_post| |q[4]| |i[1]| 223's$[{\G}4]$\cr}}
//! ~~~
//!
//! Here `p` is a pointer to the byte following the final [`eoc`] in the file
//! (or to the byte following the preamble, if there are no characters);
//! it can be used to locate the beginning of `xxx` commands
//! that might have preceded the postamble. The `ds` and `cs` parameters
//! give the design size and check sum, respectively, which are exactly the
//! values put into the header of the `TFM` file that METAFONT produces (or
//! would produce) on this run. Parameters [`hppp`] and [`vppp`] are the ratios of
//! pixels per point, horizontally and vertically, expressed as [`scaled`] integers
//! (i.e., multiplied by `2^16`); they can be used to correlate the font
//! with specific device resolutions, magnifications, and “at sizes.”  Then
//! come `min_m`, `max_m`, `min_n`, and `max_n`, which bound the values that
//! registers `m` and `n` assume in all characters in this `GF` file.
//! (These bounds need not be the best possible; `max_m` and `min_n` may, on the
//! other hand, be tighter than the similar bounds in [`boc`] commands. For
//! example, some character may have `min_n=-100` in its [`boc`], but it might
//! turn out that `n` never gets lower than `-50` in any character; then
//! `min_n` can have any value `<=-50`. If there are no characters in the file,
//! it’s possible to have `min_m>max_m` and/or `min_n>max_n`.)
//!
//! ## §1147
//!
//! Character locators are introduced by [`char_loc`] commands,
//! which specify a character residue `c`, character escapements (`dx,dy`),
//! a character width `w`, and a pointer `p`
//! to the beginning of that character. (If two or more characters have the
//! same code `c` modulo 256, only the last will be indicated; the others can be
//! located by following backpointers. Characters whose codes differ by a
//! multiple of 256 are assumed to share the same font metric information,
//! hence the `TFM` file contains only residues of character codes modulo 256.
//! This convention is intended for oriental languages, when there are many
//! character shapes but few distinct widths.)
//!
//! The character escapements (`dx,dy`) are the values of METAFONT’s `chardx`
//! and `chardy` parameters; they are in units of [`scaled`] pixels;
//! i.e., `dx` is in horizontal pixel units times `2^16`, and `dy` is in
//! vertical pixel units times `2^16`.  This is the intended amount of
//! displacement after typesetting the character; for `DVI` files, `dy`
//! should be zero, but other document file formats allow nonzero vertical
//! escapement.
//!
//! The character width `w` duplicates the information in the `TFM` file; it
//! is a `fix_word` value relative to the design size, and it should be
//! independent of magnification.
//!
//! The backpointer `p` points to the character’s [`boc`], or to the first of
//! a sequence of consecutive `xxx` or [`yyy`] or `no_op` commands that
//! immediately precede the [`boc`], if such commands exist; such “special”
//! commands essentially belong to the characters, while the special commands
//! after the final character belong to the postamble (i.e., to the font
//! as a whole). This convention about `p` applies also to the backpointers
//! in [`boc`] commands, even though it wasn’t explained in the description
//! of [`boc`].
//!
//! Pointer `p` might be `-1` if the character exists in the `TFM` file
//! but not in the `GF` file. This unusual situation can arise in METAFONT output
//! if the user had `proofing<0` when the character was being shipped out,
//! but then made `proofing>=0` in order to get a `GF` file.
//!
//! ## §1148
//!
//! The last part of the postamble, following the [`post_post`] byte that
//! signifies the end of the character locators, contains `q`, a pointer to the
//! [`post`] command that started the postamble.  An identification byte, `i`,
//! comes next; this currently equals 131, as in the preamble.
//!
//! The `i` byte is followed by four or more bytes that are all equal to
//! the decimal number 223 (i.e., 0o337 in octal). METAFONT puts out four to seven of
//! these trailing bytes, until the total length of the file is a multiple of
//! four bytes, since this works out best on machines that pack four bytes per
//! word; but any number of 223’s is allowed, as long as there are at least four
//! of them. In effect, 223 is a sort of signature that is added at the very end.
//!
//! This curious way to finish off a `GF` file makes it feasible for
//! `GF`-reading programs to find the postamble first, on most computers,
//! even though METAFONT wants to write the postamble last. Most operating
//! systems permit random access to individual words or bytes of a file, so
//! the `GF` reader can start at the end and skip backwards over the 223’s
//! until finding the identification byte. Then it can back up four bytes, read
//! `q`, and move to byte `q` of the file. This byte should, of course,
//! contain the value 248 ([`post`]); now the postamble can be read, so the
//! `GF` reader can discover all the information needed for individual characters.
//!
//! Unfortunately, however, standard Pascal does not include the ability to
//! access a random position in a file, or even to determine the length of a file.
//! Almost all systems nowadays provide the necessary capabilities, so `GF`
//! format has been designed to work most efficiently with modern operating systems.
//! But if `GF` files have to be processed under the restrictions of standard
//! Pascal, one can simply read them from front to back. This will
//! be adequate for most applications. However, the postamble-first approach
//! would facilitate a program that merges two `GF` files, replacing data
//! from one that is overridden by corresponding data in the other.
//!
//! [`black`]: crate::edges::display::BLACK
//! [`boc`]: crate::output::format::BOC
//! [`boc1`]: crate::output::format::BOC1
//! [`char_loc`]: crate::output::format::CHAR_LOC
//! [`eoc`]: crate::output::format::EOC
//! [`hppp`]: crate::symbols::commands::HPPP
//! [`new_row_0`]: crate::output::format::NEW_ROW_0
//! [`paint1`]: crate::output::format::PAINT1
//! [`paint_0`]: crate::output::format::PAINT_0
//! [`post`]: crate::output::format::POST
//! [`post_post`]: crate::output::format::POST_POST
//! [`pre`]: crate::output::format::PRE
//! [`scaled`]: crate::arith::Scaled
//! [`skip0`]: crate::output::format::SKIP0
//! [`skip1`]: crate::output::format::SKIP1
//! [`vppp`]: crate::symbols::commands::VPPP
//! [`white`]: crate::edges::display::WHITE
//! [`xxx1`]: crate::output::format::XXX1
//! [`xxx3`]: crate::output::format::XXX3
//! [`yyy`]: crate::output::format::YYY

/// Beginning of a character.
///
/// §1145
pub const BOC: i32 = 67;

/// Short form of [`boc`].
///
/// §1145
///
/// [`boc`]: crate::output::format::BOC
pub const BOC1: i32 = 68;

/// Character locators in the postamble.
///
/// §1145
pub const CHAR_LOC: i32 = 245;

/// End of a character.
///
/// §1145
pub const EOC: i32 = 69;

/// Identifies the kind of `GF` files described here.
///
/// §1144
pub const GF_ID_BYTE: i32 = 131;

/// The largest `new_row` command is `new_row_164`.
///
/// §1145
pub const MAX_NEW_ROW: i32 = 164;

/// Move down one row and then right.
///
/// §1145
pub const NEW_ROW_0: i32 = 74;

/// Move right a given number of columns, then black`↔`white.
///
/// §1145
pub const PAINT1: i32 = 64;

/// Beginning of the `paint` commands.
///
/// §1145
pub const PAINT_0: i32 = 0;

/// Postamble beginning.
///
/// §1145
pub const POST: i32 = 248;

/// Postamble ending.
///
/// §1145
pub const POST_POST: i32 = 249;

/// Preamble.
///
/// §1145
pub const PRE: i32 = 247;

/// Skip no blank rows.
///
/// §1145
pub const SKIP0: i32 = 70;

/// Skip over blank rows.
///
/// §1145
pub const SKIP1: i32 = 71;

/// For `special` strings.
///
/// §1145
pub const XXX1: i32 = 239;

/// For long `special` strings.
///
/// §1145
pub const XXX3: i32 = 241;

/// For `numspecial` numbers.
///
/// §1145
pub const YYY: i32 = 243;
