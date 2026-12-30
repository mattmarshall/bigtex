//! Property lists, and the TFM file that they describe.
//!
//! # Property list description of font metric data
//!
//! Part 2 of the book, §5 to §16.
//!
//! ## §5
//!
//! The idea behind `PL` files is that precise details about fonts, i.e., the
//! facts that are needed by typesetting routines like TeX, sometimes have to
//! be supplied by hand. The nested property-list format provides a reasonably
//! convenient way to do this.
//!
//! A good deal of computation is necessary to parse and process a
//! `PL` file, so it would be inappropriate for TeX itself to do this
//! every time it loads a font. TeX deals only with the compact descriptions
//! of font metric data that appear in `TFM` files. Such data is so compact,
//! however, it is almost impossible for anybody but a computer to read it.
//! The purpose of `PLtoTF` is to convert from a human-oriented file of text
//! to a computer-oriented file of binary numbers.
//!
//! ## §7
//!
//! A `PL` file is a list of entries of the form
//!
//! ~~~text
//! (PROPERTYNAME VALUE)
//! ~~~
//!
//! where the property name is one of a finite set of names understood by
//! this program, and the value may itself in turn be a property list.
//! The idea is best understood by looking at an example, so let’s consider
//! a fragment of the `PL` file for a hypothetical font.
//!
//! ~~~text
//! \vbox{\halign{\.{#}\hfil\cr
//! (FAMILY NOVA)\cr
//! (FACE F MIE)\cr
//! (CODINGSCHEME ASCII)\cr
//! (DESIGNSIZE D 10)\cr
//! (DESIGNUNITS D 18)\cr
//! (COMMENT A COMMENT IS IGNORED)\cr
//! (COMMENT (EXCEPT THIS ONE ISN'T))\cr
//! (COMMENT (ACTUALLY IT IS, EVEN THOUGH\cr
//! \qquad\qquad IT SAYS IT ISN'T))\cr
//! (FONTDIMEN\cr
//! \qquad   (SLANT R -.25)\cr
//! \qquad   (SPACE D 6)\cr
//! \qquad   (SHRINK D 2)\cr
//! \qquad   (STRETCH D 3)\cr
//! \qquad   (XHEIGHT R 10.55)\cr
//! \qquad   (QUAD D 18)\cr
//! \qquad   )\cr
//! (LIGTABLE\cr
//! \qquad   (LABEL C f)\cr
//! \qquad   (LIG C f O 200)\cr
//! \qquad   (SKIP D 1)\cr
//! \qquad   (LABEL O 200)\cr
//! \qquad   (LIG C i O 201)\cr
//! \qquad   (KRN O 51 R 1.5)\cr
//! \qquad   (/LIG C ? C f)\cr
//! \qquad   (STOP)\cr
//! \qquad   )\cr
//! (CHARACTER C f\cr
//! \qquad   (CHARWD D 6)\cr
//! \qquad   (CHARHT R 13.5)\cr
//! \qquad   (CHARIC R 1.5)\cr
//! \qquad   )\cr}}
//! ~~~
//!
//! This example says that the font whose metric information is being described
//! belongs to the hypothetical
//! `NOVA` family; its face code is medium italic extended;
//! and the characters appear in ASCII code positions. The design size is 10 points,
//! and all other sizes in this `PL` file are given in units such that 18 units
//! equals the design size. The font is slanted with a slope of `-.25` (hence the
//! letters actually slant backward—perhaps that is why the family name is
//! `NOVA`). The normal space between words is 6 units (i.e., one third of
//! the 18-unit design size), with glue that shrinks by 2 units or stretches by 3.
//! The letters for which accents don’t need to be raised or lowered are 10.55
//! units high, and one em equals 18 units.
//!
//! The example ligature table is a bit trickier. It specifies that the
//! letter `f` followed by another `f` is changed to code 0o200, while
//! code 0o200 followed by `i` is changed to 0o201; presumably codes 0o200
//! and 0o201 represent the ligatures ‘ff’ and ‘ffi’.  Moreover, in both cases
//! `f` and 0o200, if the following character is the code 0o51 (which is a
//! right parenthesis), an additional 1.5 units of space should be inserted
//! before the 0o51.  (The ‘`SKIP` `D` `1`’ skips over one `LIG` or
//! `KRN` command, which in this case is the second `LIG`; in this way
//! two different ligature/kern programs can come together.)
//! Finally, if either `f` or 0o200 is followed by a question mark,
//! the question mark is replaced by `f` and the ligature program is
//! started over. (Thus, the character pair ‘`f?`’ would actually become
//! the ligature ‘ff’, and ‘`ff?`’ or ‘`f?f`’ would become ‘fff’. To
//! avoid this restart procedure, the `/LIG` command could be replaced
//! by `/LIG>`; then ‘`f?` would become ‘ff’ and ‘`f?f`’
//! would become ‘fff’.)
//!
//! Character `f` itself is 6 units wide and 13.5 units tall, in this example.
//! Its depth is zero (since `CHARDP` is not given), and its italic correction
//! is 1.5 units.
//!
//! ## §8
//!
//! The example above illustrates most of the features found in `PL` files.
//! Note that some property names, like `FAMILY` or `COMMENT`, take a
//! string as their value; this string continues until the first unmatched
//! right parenthesis. But most property names, like `DESIGNSIZE` and `SLANT`
//! and `LABEL`, take a number as their value. This number can be expressed in
//! a variety of ways, indicated by a prefixed code; `D` stands for decimal,
//! `H` for hexadecimal, `O` for octal, `R` for real, `C` for character, and
//! `F` for “face.”  Other property names, like `LIG`, take two numbers as
//! their value.  And still other names, like `FONTDIMEN` and `LIGTABLE` and
//! `CHARACTER`, have more complicated values that involve property lists.
//!
//! A property name is supposed to be used only in an appropriate property
//! list.  For example, `CHARWD` shouldn’t occur on the outer level or
//! within `FONTDIMEN`.
//!
//! The individual property-and-value pairs in a property list can appear in
//! any order. For instance, ‘`SHRINK`’ precedes ‘`STRETCH`’ in the above
//! example, although the `TFM` file always puts the stretch parameter first.
//! One could even give the information about characters like ‘`f`’ before
//! specifying the number of units in the design size, or before specifying the
//! ligature and kerning table. However, the `LIGTABLE` itself is an exception
//! to this rule; the individual elements of the `LIGTABLE` property list
//! can be reordered only to a certain extent without changing the meaning
//! of that table.
//!
//! If property-and-value pairs are omitted, a default value is used. For example,
//! we have already noted that the default for `CHARDP` is zero. The default
//! for *every* numeric value is, in fact, zero, unless otherwise stated
//! below.
//!
//! If the same property name is used more than once, `PLtoTF` will not notice
//! the discrepancy; it simply uses the final value given. Once again, however, the
//! `LIGTABLE` is an exception to this rule; `PLtoTF` will complain if there
//! is more than one label for some character. And of course many of the
//! entries in the `LIGTABLE` property list have the same property name.
//!
//! From these rules, you can guess (correctly) that `PLtoTF` operates in four
//! main steps. First it assigns the default values to all properties; then it scans
//! through the `PL` file, changing property values as new ones are seen; then
//! it checks the information and corrects any problems; and finally it outputs
//! the `TFM` file.
//!
//! ## §9
//!
//! Instead of relying on a hypothetical example, let’s consider a complete
//! grammar for `PL` files. At the outer level, the following property names
//! are valid:
//!
//! - `CHECKSUM` (four-byte value). The value, which should be a
//! nonnegative integer less than `2^32`, is used to identify a particular
//! version of a font; it should match the check sum value stored with the font
//! itself. An explicit check sum of zero is used to bypass
//! check sum testing. If no checksum is specified in the `PL` file,
//! `PLtoTF` will compute the checksum that METAFONT would compute from the
//! same data.
//!
//! - `DESIGNSIZE` (numeric value, default is 10). The value, which
//! should be a real number in the range `1.0<=x<2048`, represents the default
//! amount by which all quantities will be scaled if the font is not loaded
//! with an ‘`at`’ specification. For example, if one says
//! ‘`\font\A=cmr10 at 15pt`’ in TeX language, the design size in the `TFM`
//! file is ignored and effectively replaced by 15 points; but if one simply
//! says ‘`\font\A=cmr10`’ the stated design size is used. This quantity is
//! always in units of printer’s points.
//!
//! - `DESIGNUNITS` (numeric value, default is 1). The value
//! should be a positive real number; it says how many units equals the design
//! size (or the eventual ‘`at`’ size, if the font is being scaled). For
//! example, suppose you have a font that has been digitized with 600 pixels per
//! em, and the design size is one em; then you could say ‘`(DESIGNUNITS R 600)`’
//! if you wanted to give all of your measurements in units of pixels.
//!
//! - `CODINGSCHEME` (string value, default is ‘`UNSPECIFIED`’).
//! The string should not contain parentheses, and its length must be less than 40.
//! It identifies the correspondence between the numeric codes and font characters.
//! (TeX ignores this information, but other software programs make use of it.)
//!
//! - `FAMILY` (string value, default is ‘`UNSPECIFIED`’).
//! The string should not contain parentheses, and its length must be less than 20.
//! It identifies the name of the family to which this font belongs, e.g.,
//! ‘`HELVETICA`’.  (TeX ignores this information; but it is needed, for
//! example, when converting `DVI` files to `PRESS` files for Xerox
//! equipment.)
//!
//! - `FACE` (one-byte value). This number, which must lie between
//! 0 and 255 inclusive, is a subsidiary identification of the font within its
//! family. For example, bold italic condensed fonts might have the same family name
//! as light roman extended fonts, differing only in their face byte.  (TeX ignores this information; but it is needed, for example, when converting
//! `DVI` files to `PRESS` files for Xerox equipment.)
//!
//! - `SEVENBITSAFEFLAG` (string value, default is ‘`FALSE`’). The
//! value should start with either ‘`T`’ (true) or ‘`F`’ (false). If true, character
//! codes less than 128 cannot lead to codes of 128 or more via ligatures or
//! charlists or extensible characters. (TeX82 ignores this flag, but older
//! versions of TeX would only accept `TFM` files that were seven-bit safe.)
//! `PLtoTF` computes the correct value of this flag and gives an error message
//! only if a claimed “true” value is incorrect.
//!
//! - `HEADER` (a one-byte value followed by a four-byte value).
//! The one-byte value should be between 18 and a maximum limit that can be
//! raised or lowered depending on the compile-time setting of [`max_header_bytes`].
//! The four-byte value goes into the header word whose index is the one-byte
//! value; for example, to set `header[18]:=1`, one may write
//! ‘`(HEADER D 18 O 1)`’. This notation is used for header information that
//! is presently unnamed. (TeX ignores it.)
//!
//! - `FONTDIMEN` (property list value). See below for the names
//! allowed in this property list.
//!
//! - `LIGTABLE` (property list value). See below for the rules
//! about this special kind of property list.
//!
//! - `BOUNDARYCHAR` (one-byte value). If this character appears in
//! a `LIGTABLE` command, it matches “end of word” as well as itself.
//! If no boundary character is given and no `LABEL` `BOUNDARYCHAR` occurs
//! within `LIGTABLE`, word boundaries will not affect ligatures or kerning.
//!
//! - `CHARACTER`. The value is a one-byte integer followed by
//! a property list. The integer represents the number of a character that is
//! present in the font; the property list of a character is defined below.
//! The default is an empty property list.
//!
//! ## §10
//!
//! Numeric property list values can be given in various forms identified by
//! a prefixed letter.
//!
//! - `C` denotes an ASCII character, which should be a standard visible
//! character that is not a parenthesis. The numeric value will therefore be
//! between 0o41 and 0o176 but not 0o50 or 0o51.
//!
//! - `D` denotes a decimal integer, which must be nonnegative and
//! less than 256. (Use `R` for larger values or for negative values.)
//!
//! - `F` denotes a three-letter Xerox face code; the admissible codes
//! are `MRR`, `MIR`, `BRR`, `BIR`, `LRR`, `LIR`, `MRC`, `MIC`,
//! `BRC`, `BIC`, `LRC`, `LIC`, `MRE`, `MIE`, `BRE`, `BIE`,
//! `LRE`, and `LIE`, denoting the integers 0 to 17, respectively.
//!
//! - `O` denotes an unsigned octal integer, which must be less than
//! `2^32`, i.e., at most ‘`O 37777777777`’.
//!
//! - `H` denotes an unsigned hexadecimal integer, which must be less than
//! `2^32`, i.e., at most ‘`H FFFFFFFF`’.
//!
//! - `R` denotes a real number in decimal notation, optionally preceded
//! by a ‘`+`’ or ‘`-`’ sign, and optionally including a decimal point. The
//! absolute value must be less than 2048.
//!
//! ## §11
//!
//! The property names allowed in a `FONTDIMEN` property list correspond to
//! various TeX parameters, each of which has a (real) numeric value. All
//! of the parameters except `SLANT` are in design units. The admissible
//! names are `SLANT`, `SPACE`, `STRETCH`, `SHRINK`, `XHEIGHT`,
//! `QUAD`, `EXTRASPACE`, `NUM1`, `NUM2`, `NUM3`, `DENOM1`,
//! `DENOM2`, `SUP1`, `SUP2`, `SUP3`, `SUB1`, `SUB2`, `SUPDROP`,
//! `SUBDROP`, `DELIM1`, `DELIM2`, and `AXISHEIGHT`, for parameters
//! 1 to 22. The alternate names `DEFAULTRULETHICKNESS`,
//! `BIGOPSPACING1`, `BIGOPSPACING2`, `BIGOPSPACING3`,
//! `BIGOPSPACING4`, and `BIGOPSPACING5`, may also be used for parameters
//! 8 to 13.
//!
//! The notation ‘`PARAMETER` `n`’ provides another way to specify the
//! `n`th parameter; for example, ‘`(PARAMETER` `D 1 R -.25)`’ is another way
//! to specify that the `SLANT` is `-0.25`. The value of `n` must be positive
//! and less than [`max_param_words`].
//!
//! ## §12
//!
//! The elements of a `CHARACTER` property list can be of six different types.
//!
//! - `CHARWD` (real value) denotes the character’s width in
//! design units.
//!
//! - `CHARHT` (real value) denotes the character’s height in
//! design units.
//!
//! - `CHARDP` (real value) denotes the character’s depth in
//! design units.
//!
//! - `CHARIC` (real value) denotes the character’s italic correction in
//! design units.
//!
//! - `NEXTLARGER` (one-byte value), specifies the character that
//! follows the present one in a “charlist.” The value must be the number of a
//! character in the font, and there must be no infinite cycles of supposedly
//! larger and larger characters.
//!
//! - `VARCHAR` (property list value), specifies an extensible character.
//! This option and `NEXTLARGER` are mutually exclusive; i.e., they cannot
//! both be used within the same `CHARACTER` list.
//!
//! The elements of a `VARCHAR` property list are either `TOP`, `MID`,
//! `BOT`, or `REP`; the values are integers, which must be zero or the number
//! of a character in the font. A zero value for `TOP`, `MID`, or `BOT` means
//! that the corresponding piece of the extensible character is absent. A nonzero
//! value, or a `REP` value of zero, denotes the character code used to make
//! up the top, middle, bottom, or replicated piece of an extensible character.
//!
//! ## §13
//!
//! A `LIGTABLE` property list contains elements of four kinds, specifying a
//! program in a simple command language that TeX uses for ligatures and kerns.
//! If several `LIGTABLE` lists appear, they are effectively concatenated into
//! a single list.
//!
//! - `LABEL` (one-byte value) means that the program for the
//! stated character value starts here. The integer must be the number of a
//! character in the font; its `CHARACTER` property list must not have a
//! `NEXTLARGER` or `VARCHAR` field. At least one `LIG` or `KRN` step
//! must follow.
//!
//! - `LABEL` `BOUNDARYCHAR` means that the program for
//! beginning-of-word ligatures starts here.
//!
//! - `LIG` (two one-byte values). The instruction ‘`(LIG` `c` `r``)`’
//! means, “If the next character is `c`, then insert character `r` and
//! possibly delete the current character and/or `c`;
//! otherwise go on to the next instruction.”
//! Characters `r` and `c` must be present in the font. `LIG` may be immediately
//! preceded or followed by a slash, and then immediately followed by `>`
//! characters not exceeding the number of slashes. Thus there are eight
//! possible forms:
//!
//! ~~~text
//! \hbox to .8\hsize{\.{LIG}\hfil\.{/LIG}\hfil\.{/LIG>}\hfil
//! \.{LIG/}\hfil\.{LIG/>}\hfil\.{/LIG/}\hfil\.{/LIG/>}\hfil\.{/LIG/>>}}
//! ~~~
//!
//! The slashes specify retention of the left or right original character; the
//! `>` signs specify passing over the result without further ligature processing.
//!
//! - `KRN` (a one-byte value and a real value). The instruction
//! ‘`(KRN` `c` `r``)`’ means, “If the next character is `c`, then insert
//! a blank space of width `r` between the current character and `c`;
//! otherwise go on to the next instruction.” The value of `r`, which is in
//! design units, is often negative. Character code `c` must exist
//! in the font.
//!
//! - `STOP` (no value). This instruction ends a ligature/kern program.
//! It must follow either a `LIG` or `KRN` instruction, not a `LABEL`
//! or `STOP` or `SKIP`.
//!
//! - `SKIP` (value in the range `0..127`). This instruction specifies
//! continuation of a ligature/kern program after the specified number of `LIG`
//! or `KRN` steps has been skipped over. The number of subsequent `LIG` and
//! `KRN` instructions must therefore exceed this specified amount.
//!
//! ## §14
//!
//! In addition to all these possibilities, the property name `COMMENT` is
//! allowed in any property list. Such comments are ignored.
//!
//! ## §15
//!
//! So that is what `PL` files hold. The next question is, “What about
//! `TFM` files?” A complete answer to that question appears in the
//! documentation of the companion program, `TFtoPL`, so it will not
//! be repeated here. Suffice it to say that a `TFM` file stores all of the
//! relevant font information in a sequence of 8-bit bytes. The number of
//! bytes is always a multiple of 4, so we could regard the `TFM` file
//! as a sequence of 32-bit words; but TeX uses the byte interpretation,
//! and so does `PLtoTF`. Note that the bytes are considered to be unsigned
//! numbers.
//!
//! ## §16
//!
//! On some systems you may have to do something special to write a
//! packed file of bytes. For example, the following code didn’t work
//! when it was first tried at Stanford, because packed files have to be
//! opened with a special switch setting on the Pascal that was used.
//!
//! [`max_header_bytes`]: crate::config::MAX_HEADER_BYTES
//! [`max_param_words`]: crate::config::MAX_PARAM_WORDS

use pascal_rt::{PascalFile, TextFile, zero};

/// Property lists, and the TFM file that they describe.
pub struct Files {
    /// §5
    pub pl_file: TextFile,
    /// §15
    pub tfm_file: PascalFile<u8>,
}

impl Default for Files {
    fn default() -> Self {
        Files {
            pl_file: zero(),
            tfm_file: zero(),
        }
    }
}
