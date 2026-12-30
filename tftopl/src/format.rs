//! The TFM file, and the property list.
//!
//! # Font metric data
//!
//! Part 2 of the book, §6 to §17.
//!
//! ## §6
//!
//! The idea behind `TFM` files is that typesetting routines like TeX need a compact way to store the relevant information about several
//! dozen fonts, and computer centers need a compact way to store the
//! relevant information about several hundred fonts. `TFM` files are
//! compact, and most of the information they contain is highly relevant,
//! so they provide a solution to the problem.
//!
//! The information in a `TFM` file appears in a sequence of 8-bit bytes.
//! Since the number of bytes is always a multiple of 4, we could
//! also regard the file as a sequence of 32-bit words; but TeX uses the
//! byte interpretation, and so does `TFtoPL`. Note that the bytes
//! are considered to be unsigned numbers.
//!
//! ## §7
//!
//! On some systems you may have to do something special to read a
//! packed file of bytes. For example, the following code didn’t work
//! when it was first tried at Stanford, because packed files have to be
//! opened with a special switch setting on the Pascal that was used.
//!
//! ## §8
//!
//! The first 24 bytes (6 words) of a `TFM` file contain twelve 16-bit
//! integers that give the lengths of the various subsequent portions
//! of the file. These twelve integers are, in order:
//!
//! ~~~text
//! \vbox{\halign{\hfil#&$\null=\null$#\hfil\cr
//! |lf|&length of the entire file, in words;\cr
//! |lh|&length of the header data, in words;\cr
//! |bc|&smallest character code in the font;\cr
//! |ec|&largest character code in the font;\cr
//! |nw|&number of words in the width table;\cr
//! |nh|&number of words in the height table;\cr
//! |nd|&number of words in the depth table;\cr
//! |ni|&number of words in the italic correction table;\cr
//! |nl|&number of words in the lig/kern table;\cr
//! |nk|&number of words in the kern table;\cr
//! |ne|&number of words in the extensible character table;\cr
//! |np|&number of font parameter words.\cr}}
//! ~~~
//!
//! They are all nonnegative and less than `2^15`. We must have `bc-1<=ec<=255`,
//! `ne<=256`, and
//!
//! ~~~text
//! lf=6+lh+(ec-bc+1)+nw+nh+nd+ni+nl+nk+ne+np.
//! ~~~
//!
//! Note that a font may contain as many as 256 characters (if `bc=0` and `ec=255`),
//! and as few as 0 characters (if `bc=ec+1`).
//!
//! Incidentally, when two or more 8-bit bytes are combined to form an integer of
//! 16 or more bits, the most significant bytes appear first in the file.
//! This is called BigEndian order.
//!
//! ## §9
//!
//! The rest of the `TFM` file may be regarded as a sequence of ten data
//! arrays having the informal specification
//!
//! ~~~text
//! \def\arr$[#1]#2${\&{array} $[#1]$ \&{of} #2}
//! \vbox{\halign{\hfil\\{#}&$\,:\,$\arr#\hfil\cr
//! header&|[0..lh-1]stuff|\cr
//! char\_info&|[bc..ec]char_info_word|\cr
//! width&|[0..nw-1]fix_word|\cr
//! height&|[0..nh-1]fix_word|\cr
//! depth&|[0..nd-1]fix_word|\cr
//! italic&|[0..ni-1]fix_word|\cr
//! lig\_kern&|[0..nl-1]lig_kern_command|\cr
//! kern&|[0..nk-1]fix_word|\cr
//! exten&|[0..ne-1]extensible_recipe|\cr
//! param&|[1..np]fix_word|\cr}}
//! ~~~
//!
//! The most important data type used here is a `fix_word`, which is
//! a 32-bit representation of a binary fraction. A `fix_word` is a signed
//! quantity, with the two’s complement of the entire word used to represent
//! negation. Of the 32 bits in a `fix_word`, exactly 12 are to the left of the
//! binary point; thus, the largest `fix_word` value is `2048-2^(-20)`, and
//! the smallest is `-2048`. We will see below, however, that all but one of
//! the `fix_word` values will lie between `-16` and `+16`.
//!
//! ## §10
//!
//! The first data array is a block of header information, which contains
//! general facts about the font. The header must contain at least two words,
//! and for `TFM` files to be used with Xerox printing software it must
//! contain at least 18 words, allocated as described below. When different
//! kinds of devices need to be interfaced, it may be necessary to add further
//! words to the header block.
//!
//! - `header[0]` is a 32-bit check sum that TeX will copy into the
//! `DVI` output file whenever it uses the font.  Later on when the `DVI`
//! file is printed, possibly on another computer, the actual font that gets
//! used is supposed to have a check sum that agrees with the one in the
//! `TFM` file used by TeX. In this way, users will be warned about
//! potential incompatibilities. (However, if the check sum is zero in either
//! the font file or the `TFM` file, no check is made.)  The actual relation
//! between this check sum and the rest of the `TFM` file is not important;
//! the check sum is simply an identification number with the property that
//! incompatible fonts almost always have distinct check sums.
//!
//! - `header[1]` is a `fix_word` containing the design size of the
//! font, in units of TeX points (7227 TeX points = 254 cm).  This number
//! must be at least 1.0; it is fairly arbitrary, but usually the design size
//! is 10.0 for a “10 point” font, i.e., a font that was designed to look
//! best at a 10-point size, whatever that really means. When a TeX user
//! asks for a font ‘`at` `δ` `pt`’, the effect is to override the
//! design size and replace it by `δ`, and to multiply the `x` and `y`
//! coordinates of the points in the font image by a factor of `δ`
//! divided by the design size.  *All other dimensions in the `TFM`
//! file are `fix_word` numbers in design-size units.* Thus, for example,
//! the value of `param[6]`, one `em` or `\quad`, is often the `fix_word`
//! value `2^20=1.0`, since many fonts have a design size equal to one em.
//! The other dimensions must be less than 16 design-size units in absolute
//! value; thus, `header[1]` and `param[1]` are the only `fix_word` entries in
//! the whole `TFM` file whose first byte might be something besides 0 or
//! 255\.
//!
//! - `header[2..11]`, if present, contains 40 bytes that identify
//! the character coding scheme. The first byte, which must be between 0 and
//! 39, is the number of subsequent ASCII bytes actually relevant in this
//! string, which is intended to specify what character-code-to-symbol
//! convention is present in the font.  Examples are `ASCII` for standard
//! ASCII, `TeX text` for fonts like `cmr10` and `cmti9`, `TeX math extension` for `cmex10`, `XEROX text` for Xerox fonts, `GRAPHIC` for
//! special-purpose non-alphabetic fonts, `UNSPECIFIED` for the default case
//! when there is no information.  Parentheses should not appear in this name.
//! (Such a string is said to be in BCPL format.)
//!
//! - `header[12..16]`, if present, contains 20 bytes that name the
//! font family (e.g., `CMR` or `HELVETICA`), in BCPL format.
//! This field is also known as the “font identifier.”
//!
//! - `header[17]`, if present, contains a first byte called the
//! `seven_bit_safe_flag`, then two bytes that are ignored, and a fourth byte
//! called the `face`. If the value of the fourth byte is less than 18, it has
//! the following interpretation as a “weight, slope, and expansion”:  Add 0
//! or 2 or 4 (for medium or bold or light) to 0 or 1 (for roman or italic) to
//! 0 or 6 or 12 (for regular or condensed or extended).  For example, 13 is
//! 0+1+12, so it represents medium italic extended.  A three-letter code
//! (e.g., `MIE`) can be used for such `face` data.
//!
//! - `header[18..]` might also be present; the individual
//! words are simply called `header[18]`, `header[19]`, etc., at the moment.
//!
//! ## §11
//!
//! Next comes the `char_info` array, which contains one `char_info_word`
//! per character. Each `char_info_word` contains six fields packed into
//! four bytes as follows.
//!
//! - first byte: [`width_index`] (8 bits)
//!
//! - second byte: [`height_index`] (4 bits) times 16, plus [`depth_index`]
//! (4 bits)
//!
//! - third byte: [`italic_index`] (6 bits) times 4, plus [`tag`]
//! (2 bits)
//!
//! - fourth byte: [`remainder`] (8 bits)
//!
//! The actual width of a character is `width[width_index]`, in design-size
//! units; this is a device for compressing information, since many characters
//! have the same width. Since it is quite common for many characters
//! to have the same height, depth, or italic correction, the `TFM` format
//! imposes a limit of 16 different heights, 16 different depths, and
//! 64 different italic corrections.
//!
//! Incidentally, the relation `width[0]=height[0]=depth[0]=italic[0]=0`
//! should always hold, so that an index of zero implies a value of zero.
//! The [`width_index`] should never be zero unless the character does
//! not exist in the font, since a character is valid if and only if it lies
//! between `bc` and `ec` and has a nonzero [`width_index`].
//!
//! ## §12
//!
//! The [`tag`] field in a `char_info_word` has four values that explain how to
//! interpret the [`remainder`] field.
//!
//! - `tag=0` ([`no_tag`]) means that [`remainder`] is unused.
//!
//! - `tag=1` ([`lig_tag`]) means that this character has a ligature/kerning
//! program starting at `lig_kern[remainder]`.
//!
//! - `tag=2` ([`list_tag`]) means that this character is part of a chain of
//! characters of ascending sizes, and not the largest in the chain.  The
//! [`remainder`] field gives the character code of the next larger character.
//!
//! - `tag=3` ([`ext_tag`]) means that this character code represents an
//! extensible character, i.e., a character that is built up of smaller pieces
//! so that it can be made arbitrarily large. The pieces are specified in
//! `exten[remainder]`.
//!
//! ## §13
//!
//! The `lig_kern` array contains instructions in a simple programming language
//! that explains what to do for special letter pairs. Each word is a
//! `lig_kern_command` of four bytes.
//!
//! - first byte: `skip_byte`, indicates that this is the final program
//! step if the byte is 128 or more, otherwise the next step is obtained by
//! skipping this number of intervening steps.
//!
//! - second byte: `next_char`, “if `next_char` follows the current character,
//! then perform the operation and stop, otherwise continue.”
//!
//! - third byte: `op_byte`, indicates a ligature step if less than 128,
//! a kern step otherwise.
//!
//! - fourth byte: [`remainder`].
//!
//! In a kern step, an
//! additional space equal to `kern[256*(op_byte-128)+remainder]` is inserted
//! between the current character and `next_char`. This amount is
//! often negative, so that the characters are brought closer together
//! by kerning; but it might be positive.
//!
//! There are eight kinds of ligature steps, having `op_byte` codes `4a+2b+c` where
//! `0≤a≤b+c` and `0≤b,c≤1`. The character whose code is
//! [`remainder`] is inserted between the current character and `next_char`;
//! then the current character is deleted if `b=0`, and `next_char` is
//! deleted if `c=0`; then we pass over `a` characters to reach the next
//! current character (which may have a ligature/kerning program of its own).
//!
//! Notice that if `a=0` and `b=1`, the current character is unchanged; if
//! `a=b` and `c=1`, the current character is changed but the next character is
//! unchanged. `TFtoPL` will check to see that infinite loops are avoided.
//!
//! If the very first instruction of the `lig_kern` array has `skip_byte=255`,
//! the `next_char` byte is the so-called right boundary character of this font;
//! the value of `next_char` need not lie between `bc` and `ec`.
//! If the very last instruction of the `lig_kern` array has `skip_byte=255`,
//! there is a special ligature/kerning program for a left boundary character,
//! beginning at location `256*op_byte+remainder`.
//! The interpretation is that TeX puts implicit boundary characters
//! before and after each consecutive string of characters from the same font.
//! These implicit characters do not appear in the output, but they can affect
//! ligatures and kerning.
//!
//! If the very first instruction of a character’s `lig_kern` program has
//! `skip_byte>128`, the program actually begins in location
//! `256*op_byte+remainder`. This feature allows access to large `lig_kern`
//! arrays, because the first instruction must otherwise
//! appear in a location `<=255`.
//!
//! Any instruction with `skip_byte>128` in the `lig_kern` array must have
//! `256*op_byte+remainder<nl`. If such an instruction is encountered during
//! normal program execution, it denotes an unconditional halt; no ligature
//! command is performed.
//!
//! ## §14
//!
//! Extensible characters are specified by an `extensible_recipe`,
//! which consists of four bytes called `top`, `mid`,
//! `bot`, and `rep` (in this order). These bytes are the character codes
//! of individual pieces used to build up a large symbol.
//! If `top`, `mid`, or `bot` are zero,
//! they are not present in the built-up result. For example, an extensible
//! vertical line is like an extensible bracket, except that the top and
//! bottom pieces are missing.
//!
//! ## §15
//!
//! The final portion of a `TFM` file is the `param` array, which is another
//! sequence of `fix_word` values.
//!
//! - `param[1]=slant` is the amount of italic slant, which is used
//! to help position accents. For example, `slant=.25` means that when you go
//! up one unit, you also go .25 units to the right. The `slant` is a pure
//! number; it’s the only `fix_word` other than the design size itself that is
//! not scaled by the design size.
//!
//! - `param[2]=space` is the normal spacing between words in text.
//! Note that character `" "` in the font need not have anything to do with
//! blank spaces.
//!
//! - `param[3]=space_stretch` is the amount of glue stretching between words.
//!
//! - `param[4]=space_shrink` is the amount of glue shrinking between words.
//!
//! - `param[5]=x_height` is the height of letters for which accents don’t
//! have to be raised or lowered.
//!
//! - `param[6]=quad` is the size of one em in the font.
//!
//! - `param[7]=extra_space` is the amount added to `param[2]` at the
//! ends of sentences.
//!
//! When the character coding scheme is `TeX math symbols`, the font is
//! supposed to have 15 additional parameters called `num1`, `num2`, `num3`,
//! `denom1`, `denom2`, `sup1`, `sup2`, `sup3`, `sub1`, `sub2`, `supdrop`,
//! `subdrop`, `delim1`, `delim2`, and `axis_height`, respectively. When the
//! character coding scheme is `TeX math extension`, the font is supposed to
//! have six additional parameters called `default_rule_thickness` and
//! `big_op_spacing1` through `big_op_spacing5`.
//!
//! ## §16
//!
//! So that is what `TFM` files hold. The next question is, “What about
//! `PL` files?” A complete answer to that question appears in the
//! documentation of the companion program, `PLtoTF`, so it will not
//! be repeated here. Suffice it to say that a `PL` file is an ordinary
//! Pascal text file, and that the output of `TFtoPL` uses only a
//! subset of the possible constructions that might appear in a `PL` file.
//! Furthermore, hardly anybody really wants to look at the formal
//! definition of `PL` format, because it is almost self-explanatory when
//! you see an example or two.
//!
//! [`depth_index`]: crate::metrics::Metrics::depth_index
//! [`ext_tag`]: crate::format::EXT_TAG
//! [`height_index`]: crate::metrics::Metrics::height_index
//! [`italic_index`]: crate::metrics::Metrics::italic_index
//! [`lig_tag`]: crate::format::LIG_TAG
//! [`list_tag`]: crate::format::LIST_TAG
//! [`no_tag`]: crate::format::NO_TAG
//! [`remainder`]: crate::metrics::Metrics::remainder
//! [`tag`]: crate::metrics::Metrics::tag
//! [`width_index`]: crate::metrics::Metrics::width_index

use crate::metrics::Tag;
use pascal_rt::{PascalFile, TextFile, stdout, zero};

/// Character is extensible.
///
/// §12
pub const EXT_TAG: Tag = Tag(3);

/// Op code for a kern step.
///
/// §13
pub const KERN_FLAG: i32 = 128;

/// Character has a ligature/kerning program.
///
/// §12
pub const LIG_TAG: Tag = Tag(1);

/// Character has a successor in a charlist.
///
/// §12
pub const LIST_TAG: Tag = Tag(2);

/// Vanilla character.
///
/// §12
pub const NO_TAG: Tag = Tag(0);

/// Value indicating ‘`STOP`’ in a lig/kern program.
///
/// §13
pub const STOP_FLAG: i32 = 128;

/// The TFM file, and the property list.
pub struct Files {
    pub output: TextFile,
    /// §6
    pub tfm_file: PascalFile<u8>,
    /// Subfile sizes.
    ///
    /// §8
    pub lf: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub lh: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub bc: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub ec: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nw: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nh: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nd: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub ni: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nl: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub nk: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub ne: i32,
    /// Subfile sizes.
    ///
    /// §8
    pub np: i32,
    /// §16
    pub pl_file: TextFile,
}

impl Default for Files {
    fn default() -> Self {
        Files {
            output: stdout(),
            tfm_file: zero(),
            lf: 0,
            lh: 0,
            bc: 0,
            ec: 0,
            nw: 0,
            nh: 0,
            nd: 0,
            ni: 0,
            nl: 0,
            nk: 0,
            ne: 0,
            np: 0,
            pl_file: zero(),
        }
    }
}
