//! Font metric data.
//!
//! Methods of [`Tex`]:
//!
//! - [`scan_font_ident`](crate::Tex::scan_font_ident)
//! - [`find_font_dimen`](crate::Tex::find_font_dimen): Sets `cur_val` to `font_info` location.
//! - [`read_font_info`](crate::Tex::read_font_info): Input a `TFM` file.
//! - [`char_warning`](crate::Tex::char_warning): When TeX wants to typeset a character that doesn’t exist, the character node is not created; thus the output routine can assume that characters exist when it sees them.
//! - [`new_character`](crate::Tex::new_character): Here is a function that returns a pointer to a character node for a given character in a given font.
//!
//! # Font metric data
//!
//! Part 30 of the book, §571 to §615.
//!
//! ## §571
//!
//! TeX gets its knowledge about fonts from font metric files, also called
//! `TFM` files; the ‘`T`’ in ‘`TFM`’ stands for TeX,
//! but other programs know about them too.
//!
//! The information in a `TFM` file appears in a sequence of 8-bit bytes.
//! Since the number of bytes is always a multiple of 4, we could
//! also regard the file as a sequence of 32-bit words, but TeX uses the
//! byte interpretation. The format of `TFM` files was designed by
//! Lyle Ramshaw in 1980. The intent is to convey a lot of different kinds
//! of information in a compact but useful form.
//!
//! ## §572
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
//! and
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
//! ## §573
//!
//! The rest of the `TFM` file may be regarded as a sequence of ten data
//! arrays having the informal specification
//!
//! ~~~text
//! \def\arr$[#1]#2${\&{array} $[#1]$ \&{of} #2}
//! \vbox{\halign{\hfil\\{#}&$\,:\,$\arr#\hfil\cr
//! header&|[0..lh-1]|\cr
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
//! the smallest is `-2048`. We will see below, however, that all but two of
//! the `fix_word` values must lie between `-16` and `+16`.
//!
//! ## §574
//!
//! The first data array is a block of header information, which contains
//! general facts about the font. The header must contain at least two words,
//! `header[0]` and `header[1]`, whose meaning is explained below.
//! Additional header information of use to other software routines might
//! also be included, but TeX82 does not need to know about such details.
//! For example, 16 more words of header information are in use at the Xerox
//! Palo Alto Research Center; the first ten specify the character coding
//! scheme used (e.g., ‘`XEROX text`’ or ‘`TeX math symbols`’), the next five
//! give the font identifier (e.g., ‘`HELVETICA`’ or ‘`CMSY`’), and the
//! last gives the “face byte.” The program that converts `DVI` files
//! to Xerox printing format gets this information by looking at the `TFM`
//! file, which it needs to read anyway because of other information that
//! is not explicitly repeated in `DVI` format.
//!
//! - `header[0]` is a 32-bit check sum that TeX will copy into
//! the `DVI` output file. Later on when the `DVI` file is printed,
//! possibly on another computer, the actual font that gets used is supposed
//! to have a check sum that agrees with the one in the `TFM` file used by
//! TeX. In this way, users will be warned about potential incompatibilities.
//! (However, if the check sum is zero in either the font file or the `TFM`
//! file, no check is made.)  The actual relation between this check sum and
//! the rest of the `TFM` file is not important; the check sum is simply an
//! identification number with the property that incompatible fonts almost
//! always have distinct check sums.
//!
//! - `header[1]` is a `fix_word` containing the design size of
//! the font, in units of TeX points. This number must be at least 1.0; it is
//! fairly arbitrary, but usually the design size is 10.0 for a “10 point”
//! font, i.e., a font that was designed to look best at a 10-point size,
//! whatever that really means. When a TeX user asks for a font
//! ‘`at` `δ` `pt`’, the effect is to override the design size
//! and replace it by `δ`, and to multiply the `x` and `y` coordinates
//! of the points in the font image by a factor of `δ` divided by the
//! design size.  *All other dimensions in the `TFM` file are
//! `fix_word` numbers in design-size units*, with the exception of
//! `param[1]` (which denotes the slant ratio). Thus, for example, the value
//! of `param[6]`, which defines the `em` unit, is often the `fix_word` value
//! `2^20=1.0`, since many fonts have a design size equal to one em.
//! The other dimensions must be less than 16 design-size units in absolute
//! value; thus, `header[1]` and `param[1]` are the only `fix_word`
//! entries in the whole `TFM` file whose first byte might be something
//! besides 0 or 255.
//!
//! ## §575
//!
//! Next comes the `char_info` array, which contains one `char_info_word`
//! per character. Each word in this part of the file contains six fields
//! packed into four bytes as follows.
//!
//! - first byte: `width_index` (8 bits)
//!
//! - second byte: `height_index` (4 bits) times 16, plus `depth_index`
//! (4 bits)
//!
//! - third byte: `italic_index` (6 bits) times 4, plus `tag`
//! (2 bits)
//!
//! - fourth byte: [`remainder`] (8 bits)
//!
//! The actual width of a character is [`width`]`[width_index]`, in design-size
//! units; this is a device for compressing information, since many characters
//! have the same width. Since it is quite common for many characters
//! to have the same height, depth, or italic correction, the `TFM` format
//! imposes a limit of 16 different heights, 16 different depths, and
//! 64 different italic corrections.
//!
//! The italic correction of a character has two different uses.
//! (a) In ordinary text, the italic correction is added to the width only if
//! the TeX user specifies ‘`\/`’ after the character.
//! (b) In math formulas, the italic correction is always added to the width,
//! except with respect to the positioning of subscripts.
//!
//! Incidentally, the relation `width[0]=height[0]=depth[0]= italic[0]=0` should always hold, so that an index of zero implies a
//! value of zero.  The `width_index` should never be zero unless the
//! character does not exist in the font, since a character is valid if and
//! only if it lies between `bc` and `ec` and has a nonzero `width_index`.
//!
//! ## §576
//!
//! The `tag` field in a `char_info_word` has four values that explain how to
//! interpret the [`remainder`] field.
//!
//! - `tag=0` (`no_tag`) means that [`remainder`] is unused.
//!
//! - `tag=1` ([`lig_tag`]) means that this character has a ligature/kerning
//! program starting at position [`remainder`] in the `lig_kern` array.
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
//! Characters with `tag=2` and `tag=3` are treated as characters with `tag=0`
//! unless they are used in special circumstances in math formulas. For example,
//! the `\sum` operation looks for a [`list_tag`], and the `\left`
//! operation looks for both [`list_tag`] and [`ext_tag`].
//!
//! ## §577
//!
//! The `lig_kern` array contains instructions in a simple programming language
//! that explains what to do for special letter pairs. Each word in this array is a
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
//! If the very first instruction of the `lig_kern` array has `skip_byte=255`,
//! the `next_char` byte is the so-called boundary character of this font;
//! the value of `next_char` need not lie between `bc` and `ec`.
//! If the very last instruction of the `lig_kern` array has `skip_byte=255`,
//! there is a special ligature/kerning program for a boundary character at the
//! left, beginning at location `256*op_byte+remainder`.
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
//! Any instruction with `skip_byte>128` in the `lig_kern` array must satisfy
//! the condition
//!
//! ~~~text
//! 256*op_byte+remainder<nl.
//! ~~~
//!
//! If such an instruction is encountered during
//! normal program execution, it denotes an unconditional halt; no ligature
//! or kerning command is performed.
//!
//! ## §578
//!
//! Extensible characters are specified by an `extensible_recipe`, which
//! consists of four bytes called `top`, `mid`, `bot`, and `rep` (in this
//! order). These bytes are the character codes of individual pieces used to
//! build up a large symbol.  If `top`, `mid`, or `bot` are zero, they are not
//! present in the built-up result. For example, an extensible vertical line is
//! like an extensible bracket, except that the top and bottom pieces are missing.
//!
//! Let `T`, `M`, `B`, and `R` denote the respective pieces, or an empty box
//! if the piece isn’t present. Then the extensible characters have the form
//! `TR^kMR^kB` from top to bottom, for some `k>=0`, unless `M` is absent;
//! in the latter case we can have `TR^kB` for both even and odd values of `k`.
//! The width of the extensible character is the width of `R`; and the
//! height-plus-depth is the sum of the individual height-plus-depths of the
//! components used, since the pieces are butted together in a vertical list.
//!
//! ## §579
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
//! - `param[5]=x_height` is the size of one ex in the font; it is also
//! the height of letters for which accents don’t have to be raised or lowered.
//!
//! - `param[6]=quad` is the size of one em in the font.
//!
//! - `param[7]=extra_space` is the amount added to `param[2]` at the
//! ends of sentences.
//!
//! If fewer than seven parameters are present, TeX sets the missing parameters
//! to zero. Fonts used for math symbols are required to have
//! additional parameter information, which is explained later.
//!
//! ## §580
//!
//! So that is what `TFM` files hold. Since TeX has to absorb such information
//! about lots of fonts, it stores most of the data in a large array called
//! [`font_info`]. Each item of [`font_info`] is a `memory_word`; the `fix_word`
//! data gets converted into [`scaled`] entries, while everything else goes into
//! words of type `four_quarters`.
//!
//! When the user defines `\font\f`, say, TeX assigns an internal number
//! to the user’s font `\f`. Adding this number to [`font_id_base`] gives the
//! [`eqtb`] location of a “frozen” control sequence that will always select
//! the font.
//!
//! ## §581
//!
//! Here now is the (rather formidable) array of font arrays.
//!
//! ## §582
//!
//! Besides the arrays just enumerated, we have directory arrays that make it
//! easy to get at the individual entries in [`font_info`]. For example, the
//! `char_info` data for character `c` in font `f` will be in
//! `font_info[char_base[f]+c].qqqq`; and if `w` is the `width_index`
//! part of this word (the `b0` field), the width of the character is
//! `font_info[width_base[f]+w].sc`. (These formulas assume that
//! [`min_quarterword`] has already been added to `c` and to `w`, since TeX stores its quarterwords that way.)
//!
//! ## §584
//!
//! TeX always knows at least one font, namely the null font. It has no
//! characters, and its seven parameters are all equal to zero.
//!
//! ## §586
//!
//! Of course we want to define macros that suppress the detail of how font
//! information is actually packed, so that we don’t have to write things like
//!
//! ~~~text
//! font_info[width_base[f]+font_info[char_base[f]+c].qqqq.b0].sc
//! ~~~
//!
//! too often. The `WEB` definitions here make `char_info(f)(c)` the
//! `four_quarters` word of font information corresponding to character
//! `c` of font `f`. If `q` is such a word, `char_width(f)(q)` will be
//! the character’s width; hence the long formula above is at least
//! abbreviated to
//!
//! ~~~text
//! char_width(f)(char_info(f)(c)).
//! ~~~
//!
//! Usually, of course, we will fetch `q` first and look at several of its
//! fields at the same time.
//!
//! The italic correction of a character will be denoted by
//! `char_italic(f)(q)`, so it is analogous to `char_width`.  But we will get
//! at the height and depth in a slightly different way, since we usually want
//! to compute both height and depth if we want either one.  The value of
//! `height_depth(q)` will be the 8-bit quantity
//!
//! ~~~text
//! b=height_index×16+depth_index,
//! ~~~
//!
//! and if `b` is such a byte we
//! will write `char_height(f)(b)` and `char_depth(f)(b)` for the height and
//! depth of the character `c` for which `q=char_info(f)(c)`. Got that?
//!
//! The tag field will be called `char_tag(q)`; the remainder byte will be
//! called `rem_byte(q)`, using a macro that we have already defined above.
//!
//! Access to a character’s [`width`], [`height`], [`depth`], and `tag` fields is
//! part of TeX’s inner loop, so we want these macros to produce code that is
//! as fast as possible under the circumstances.
//!
//! ## §587
//!
//! The global variable [`null_character`] is set up to be a word of
//! `char_info` for a character that doesn’t exist. Such a word provides a
//! convenient way to deal with erroneous situations.
//!
//! ## §589
//!
//! Here are some macros that help process ligatures and kerns.
//! We write `char_kern(f)(j)` to find the amount of kerning specified by
//! kerning command `j` in font `f`. If `j` is the `char_info` for a character
//! with a ligature/kern program, the first instruction of that program is either
//! `i=font_info[lig_kern_start(f)(j)]` or `font_info[lig_kern_restart(f)(i)]`,
//! depending on whether or not `skip_byte(i)<=stop_flag`.
//!
//! The constant `kern_base_offset` should be simplified, for Pascal compilers
//! that do not do local optimization.
//!
//! ## §590
//!
//! Font parameters are referred to as `slant(f)`, `space(f)`, etc.
//!
//! ## §593
//!
//! There are programs called `TFtoPL` and `PLtoTF` that convert
//! between the `TFM` format and a symbolic property-list format
//! that can be easily edited. These programs contain extensive
//! diagnostic information, so TeX does not have to bother giving
//! precise details about why it rejects a particular `TFM` file.
//!
//! ## §596
//!
//! Note: A malformed `TFM` file might be shorter than it claims to be;
//! thus `eof(tfm_file)` might be true when [`read_font_info`] refers to
//! `tfm_file^` or when it says `get(tfm_file)`. If such circumstances
//! cause system error messages, you will have to defeat them somehow,
//! for example by defining `fget` to be ‘`begin get(tfm_file);`
//! `if eof(tfm_file) then abort; end`’.
//!
//! ## §598
//!
//! The preliminary settings of the index-offset variables [`char_base`],
//! [`width_base`], [`lig_kern_base`], [`kern_base`], and [`exten_base`] will be
//! corrected later by subtracting [`min_quarterword`] from them; and we will
//! subtract 1 from [`param_base`] too. It’s best to forget about such anomalies
//! until later.
//!
//! ## §600
//!
//! Only the first two words of the header are needed by TeX82.
//!
//! ## §602
//!
//! We want to make sure that there is no cycle of characters linked together
//! by [`list_tag`] entries, since such a cycle would get TeX into an endless
//! loop. If such a cycle exists, the routine here detects it when processing
//! the largest character code in the cycle.
//!
//! ## §608
//!
//! We check to see that the `TFM` file doesn’t end prematurely; but
//! no error message is given for files having more than `lf` words.
//!
//! ## §609
//!
//! Now to wrap it up, we have checked all the necessary things about the `TFM`
//! file, and all we need to do is put the finishing touches on the data for
//! the new font.
//!
//! [`char_base`]: field@crate::fonts::Fonts::char_base
//! [`depth`]: crate::memory::Memory::depth
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`ext_tag`]: crate::fonts::EXT_TAG
//! [`exten_base`]: field@crate::fonts::Fonts::exten_base
//! [`font_id_base`]: crate::equivalents::FONT_ID_BASE
//! [`font_info`]: field@crate::fonts::Fonts::font_info
//! [`height`]: crate::memory::Memory::height
//! [`kern_base`]: field@crate::fonts::Fonts::kern_base
//! [`lig_kern_base`]: field@crate::fonts::Fonts::lig_kern_base
//! [`lig_tag`]: crate::fonts::LIG_TAG
//! [`list_tag`]: crate::fonts::LIST_TAG
//! [`min_quarterword`]: crate::memory::word::MIN_QUARTERWORD
//! [`null_character`]: field@crate::fonts::Fonts::null_character
//! [`param_base`]: field@crate::fonts::Fonts::param_base
//! [`read_font_info`]: crate::Tex::read_font_info
//! [`remainder`]: field@crate::arith::Arithmetic::remainder
//! [`scaled`]: crate::arith::Scaled
//! [`width`]: crate::memory::Memory::width
//! [`width_base`]: field@crate::fonts::Fonts::width_base

use crate::Tex;
use crate::config::{FONT_BASE, FONT_MAX, FONT_MEM_SIZE};
use crate::system::External;
use crate::strings::StrNumber;
use crate::arith::Scaled;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::word::{FourQuarters, MIN_QUARTERWORD, MemoryWord};
use crate::memory::nodes::Type;
use crate::commands::{DEF_FAMILY, DEF_FONT, LETTERSPACE_FONT, PDF_COPY_FONT, SET_FONT, SPACER};
use crate::input::files::b_close;
use pascal_rt::{PascalFile, boxed, index, odd, take, zero};

/// §579
pub const EXTRA_SPACE_CODE: i32 = 7;

/// Character is extensible.
///
/// §576
pub const EXT_TAG: i32 = 3;

/// Character has a ligature/kerning program.
///
/// §576
pub const LIG_TAG: i32 = 1;

/// Character has a successor in a charlist.
///
/// §576
pub const LIST_TAG: i32 = 2;

/// A spurious [`bchar_label`].
///
/// §581
///
/// [`bchar_label`]: field@crate::fonts::Fonts::bchar_label
pub const NON_ADDRESS: i32 = 0;

/// §579
pub const QUAD_CODE: i32 = 6;

/// §579
pub const SLANT_CODE: i32 = 1;

/// §579
pub const SPACE_CODE: i32 = 2;

/// §579
pub const SPACE_SHRINK_CODE: i32 = 4;

/// §579
pub const X_HEIGHT_CODE: i32 = 5;

/// `font` in a `char_node`.
///
/// §580
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InternalFontNumber(pub i32);

index!(InternalFontNumber);

/// Font metric data.
pub struct Fonts {
    /// §571
    pub tfm_file: PascalFile<u8>,
    /// The big collection of font data.
    ///
    /// §581
    pub font_info: Box<[MemoryWord]>,
    /// First unused word of [`font_info`].
    ///
    /// §581
    ///
    /// [`font_info`]: field@crate::fonts::Fonts::font_info
    pub fmem_ptr: i32,
    /// Largest internal font number in use.
    ///
    /// §581
    pub font_ptr: InternalFontNumber,
    /// Check sum.
    ///
    /// §581
    pub font_check: Box<[FourQuarters]>,
    /// “at” size.
    ///
    /// §581
    pub font_size: Box<[Scaled]>,
    /// “design” size.
    ///
    /// §581
    pub font_dsize: Box<[Scaled]>,
    /// How many font parameters are present.
    ///
    /// §581
    pub font_params: Box<[i32]>,
    /// Name of the font.
    ///
    /// §581
    pub font_name: Box<[StrNumber]>,
    /// Area of the font.
    ///
    /// §581
    pub font_area: Box<[StrNumber]>,
    /// Beginning (smallest) character code.
    ///
    /// §581
    pub font_bc: Box<[u8]>,
    /// Ending (largest) character code.
    ///
    /// §581
    pub font_ec: Box<[u8]>,
    /// Glue specification for interword space, `null` if not allocated.
    ///
    /// §581
    pub font_glue: Box<[Pointer]>,
    /// Has a character from this font actually appeared in the output?
    ///
    /// §581
    pub font_used: Box<[bool]>,
    /// Current `\hyphenchar` values.
    ///
    /// §581
    pub hyphen_char: Box<[i32]>,
    /// Current `\skewchar` values.
    ///
    /// §581
    pub skew_char: Box<[i32]>,
    /// Start of `lig_kern` program for left boundary character, [`non_address`] if there is none.
    ///
    /// §581
    ///
    /// [`non_address`]: crate::fonts::NON_ADDRESS
    pub bchar_label: Box<[i32]>,
    /// Boundary character, `non_char` if there is none.
    ///
    /// §581
    pub font_bchar: Box<[u16]>,
    /// [`font_bchar`] if it doesn’t exist in the font, otherwise `non_char`.
    ///
    /// §581
    ///
    /// [`font_bchar`]: field@crate::fonts::Fonts::font_bchar
    pub font_false_bchar: Box<[u16]>,
    /// Base addresses for `char_info`.
    ///
    /// §582
    pub char_base: Box<[i32]>,
    /// Base addresses for widths.
    ///
    /// §582
    pub width_base: Box<[i32]>,
    /// Base addresses for heights.
    ///
    /// §582
    pub height_base: Box<[i32]>,
    /// Base addresses for depths.
    ///
    /// §582
    pub depth_base: Box<[i32]>,
    /// Base addresses for italic corrections.
    ///
    /// §582
    pub italic_base: Box<[i32]>,
    /// Base addresses for ligature/kerning programs.
    ///
    /// §582
    pub lig_kern_base: Box<[i32]>,
    /// Base addresses for kerns.
    ///
    /// §582
    pub kern_base: Box<[i32]>,
    /// Base addresses for extensible recipes.
    ///
    /// §582
    pub exten_base: Box<[i32]>,
    /// Base addresses for font parameters.
    ///
    /// §582
    pub param_base: Box<[i32]>,
    /// Nonexistent character information.
    ///
    /// §587
    pub null_character: FourQuarters,
}

impl Default for Fonts {
    fn default() -> Self {
        Fonts {
            tfm_file: zero(),
            font_info: boxed(8000001),
            fmem_ptr: 0,
            font_ptr: InternalFontNumber(0),
            font_check: boxed(9001),
            font_size: boxed(9001),
            font_dsize: boxed(9001),
            font_params: boxed(9001),
            font_name: boxed(9001),
            font_area: boxed(9001),
            font_bc: boxed(9001),
            font_ec: boxed(9001),
            font_glue: boxed(9001),
            font_used: boxed(9001),
            hyphen_char: boxed(9001),
            skew_char: boxed(9001),
            bchar_label: boxed(9001),
            font_bchar: boxed(9001),
            font_false_bchar: boxed(9001),
            char_base: boxed(9001),
            width_base: boxed(9001),
            height_base: boxed(9001),
            depth_base: boxed(9001),
            italic_base: boxed(9001),
            lig_kern_base: boxed(9001),
            kern_base: boxed(9001),
            exten_base: boxed(9001),
            param_base: boxed(9001),
            null_character: zero(),
        }
    }
}

impl Fonts {
    /// Before we forget about the format of these tables, let’s deal with two
    /// of TeX’s basic scanning routines related to font information.
    ///
    /// §610
    pub fn test_no_ligatures(&mut self, mut f: InternalFontNumber) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        ret = 1;
        for i0 in self.font_bc[f.index()] as i32..=self.font_ec[f.index()] as i32 {
            c = i0;
            if self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
            {
                if odd(
                    self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b2()
                        % 4,
                ) {
                    ret = 0;
                    return ret;
                }
            }
        }
        ret
    }

    /// §610
    pub fn get_tag_code(&mut self, mut f: InternalFontNumber, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut i: i32 = 0;
        if self.font_bc[f.index()] as i32 <= c && c <= self.font_ec[f.index()] as i32
            && self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b0()
                > MIN_QUARTERWORD
        {
            i = self.font_info[(self.char_base[f.index()] + c) as usize].qqqq_b2() % 4;
            if i == LIG_TAG {
                ret = 1;
            } else if i == LIST_TAG {
                ret = 2;
            } else if i == EXT_TAG {
                ret = 4;
            } else {
                ret = 0;
            };
        } else {
            ret = -1;
        };
        ret
    }
}

/// A `fix_word` whose four bytes are `(a,b,c,d)` from left to right represents
/// the number
///
/// ~~~text
/// x=\left\{\vcenter{\halign{$#$,\hfil\qquad&if $#$\hfil\cr
/// b\cdot2^{-4}+c\cdot2^{-12}+d\cdot2^{-20}&a=0;\cr
/// -16+b\cdot2^{-4}+c\cdot2^{-12}+d\cdot2^{-20}&a=255.\cr}}\right.
/// ~~~
///
/// (No other choices of `a` are allowed, since the magnitude of a number in
/// design-size units must be less than 16.)  We want to multiply this
/// quantity by the integer `z`, which is known to be less than `2^27`.
/// If `z<2^23`, the individual multiplications `b·z`,
/// `c·z`, `d·z` cannot overflow; otherwise we will divide `z` by 2,
/// 4, 8, or 16, to obtain a multiplier less than `2^23`, and we can
/// compensate for this later. If `z` has thereby been replaced by
/// `z^′=z/2^e`, let `β=2^(4-e)`; we shall compute
///
/// ~~~text
/// ⌊(b+c·2^(-8)+d·2^(-16)) z^′/β⌋
/// ~~~
///
/// if `a=0`, or the same quantity minus `α=2^(4+e)z^′` if `a=255`.
/// This calculation must be done exactly, in order to guarantee portability
/// of TeX between computers.
///
/// §603
pub fn store_scaled_f(mut sq: Scaled, mut z: Scaled) -> Result<Scaled, Exit> {
    let mut ret: Scaled = Scaled(0);
    let mut a: i32 = 0;
    let mut b: i32 = 0;
    let mut c: i32 = 0;
    let mut d: i32 = 0;
    let mut sw: Scaled = Scaled(0);
    let mut alpha: i32 = 0;
    let mut beta: i32 = 0;
    alpha = 16;
    if z >= 134217728 {
        return Err(Exit::PdfError(StrNumber(586), StrNumber(965)));
    }
    while z >= 8388608 {
        z = z / 2;
        alpha += alpha;
    }
    beta = 256 / alpha;
    alpha = (alpha * z).0;
    if sq >= 0 {
        d = sq.0 % 256;
        sq = sq / 256;
        c = sq.0 % 256;
        sq = sq / 256;
        b = sq.0 % 256;
        sq = sq / 256;
        a = sq.0 % 256;
    } else {
        sq = sq + 1073741824 + 1073741824;
        d = sq.0 % 256;
        sq = sq / 256;
        c = sq.0 % 256;
        sq = sq / 256;
        b = sq.0 % 256;
        sq = sq / 256;
        a = (sq + 128).0 % 256;
    };
    sw = ((d * z / 256 + c * z) / 256 + b * z) / beta;
    if a == 0 {
        ret = sw;
    } else if a == 255 {
        ret = sw - Scaled(alpha);
    } else {
        return Err(Exit::PdfError(StrNumber(966), StrNumber(967)));
    };
    Ok(ret)
}

/// # Font metric data
///
/// See [`fonts`](crate::fonts).
impl Tex {
    /// §610
    pub fn scan_font_ident(&mut self) -> Result<(), Exit> {
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut m: i32 = 0;
        loop {
            self.get_x_token()?;
            if self.input.cur_cmd != SPACER {
                break;
            }
        };
        if self.input.cur_cmd == DEF_FONT || self.input.cur_cmd == LETTERSPACE_FONT
            || self.input.cur_cmd == PDF_COPY_FONT
        {
            f = self.equivalents.cur_font();
        } else if self.input.cur_cmd == SET_FONT {
            f = InternalFontNumber(self.input.cur_chr);
        } else if self.input.cur_cmd == DEF_FAMILY {
            m = self.input.cur_chr;
            self.scan_four_bit_int()?;
            f = InternalFontNumber(self.equivalents.equiv(m + self.scanner.cur_val));
        } else {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(968, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(969);
            self.errors.help_line[0] = StrNumber(970);
            self.back_error()?;
            f = InternalFontNumber(FONT_BASE);
        };
        self.scanner.cur_val = f.0;
        Ok(())
    }

    /// Sets [`cur_val`] to [`font_info`] location.
    ///
    /// The following routine is used to implement ‘`\fontdimen` `n` `f`’.
    /// The boolean parameter `writing` is set `true` if the calling program
    /// intends to change the parameter value.
    ///
    /// §611
    ///
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    /// [`font_info`]: field@crate::fonts::Fonts::font_info
    pub fn find_font_dimen(&mut self, mut writing: bool) -> Result<(), Exit> {
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut n: i32 = 0;
        self.scan_int()?;
        n = self.scanner.cur_val;
        self.scan_font_ident()?;
        f = InternalFontNumber(self.scanner.cur_val);
        if n <= 0 {
            self.scanner.cur_val = self.fonts.fmem_ptr;
        } else {
            if writing && n <= SPACE_SHRINK_CODE && n >= SPACE_CODE
                && self.fonts.font_glue[f.index()] != 0
            {
                self.memory.delete_glue_ref(self.fonts.font_glue[f.index()]);
                self.fonts.font_glue[f.index()] = Pointer(0);
            }
            if n > self.fonts.font_params[f.index()] {
                if f < self.fonts.font_ptr {
                    self.scanner.cur_val = self.fonts.fmem_ptr;
                } else {
                    loop {
                        if self.fonts.fmem_ptr == FONT_MEM_SIZE {
                            return Err(Exit::Overflow(StrNumber(975), FONT_MEM_SIZE));
                        }
                        self.fonts.font_info[self.fonts.fmem_ptr as usize].set_int(0);
                        self.fonts.fmem_ptr += 1;
                        self.fonts.font_params[f.index()] = self
                            .fonts
                            .font_params[f.index()] + 1;
                        if n == self.fonts.font_params[f.index()] {
                            break;
                        }
                    };
                    self.scanner.cur_val = self.fonts.fmem_ptr - 1;
                };
            } else {
                self.scanner.cur_val = n + self.fonts.param_base[f.index()];
            };
        };
        if self.scanner.cur_val == self.fonts.fmem_ptr {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(950, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(
                    self.equivalents.font_id_text(f),
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(971, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.fonts.font_params[f.index()],
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(972, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(973);
            self.errors.help_line[0] = StrNumber(974);
            self.error()?;
        }
        Ok(())
    }

    /// Input a `TFM` file.
    ///
    /// TeX checks the information of a `TFM` file for validity as the
    /// file is being read in, so that no further checks will be needed when
    /// typesetting is going on. The somewhat tedious subroutine that does this
    /// is called `read_font_info`. It has four parameters: the user font
    /// identifier `u`, the file name and area strings `nom` and `aire`, and the
    /// “at” size `s`. If `s` is negative, it’s the negative of a scale factor
    /// to be applied to the design size; `s=-1000` is the normal case.
    /// Otherwise `s` will be substituted for the design size; in this
    /// case, `s` must be positive and less than `2048 pt`
    /// (i.e., it must be less than `2^27` when considered as an integer).
    ///
    /// The subroutine opens and closes a global file variable called [`tfm_file`].
    /// It returns the value of the internal font number that was just loaded.
    /// If an error is detected, an error message is issued and no font
    /// information is stored; `null_font` is returned in this case.
    ///
    /// §592
    ///
    /// [`tfm_file`]: field@crate::fonts::Fonts::tfm_file
    pub fn read_font_info(
        &mut self,
        mut u: Pointer,
        mut nom: StrNumber,
        mut aire: StrNumber,
        mut s: Scaled,
    ) -> Result<InternalFontNumber, Exit> {
        let mut ret: InternalFontNumber = InternalFontNumber(0);
        let mut k: i32 = 0;
        let mut file_opened: bool = false;
        let mut lf: i32 = 0;
        let mut lh: i32 = 0;
        let mut bc: i32 = 0;
        let mut ec: i32 = 0;
        let mut nw: i32 = 0;
        let mut nh: i32 = 0;
        let mut nd: i32 = 0;
        let mut ni: i32 = 0;
        let mut nl: i32 = 0;
        let mut nk: i32 = 0;
        let mut ne: i32 = 0;
        let mut np: i32 = 0;
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut g: InternalFontNumber = InternalFontNumber(0);
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        let mut d: i32 = 0;
        let mut qw: FourQuarters = zero();
        let mut sw: Scaled = Scaled(0);
        let mut bch_label: i32 = 0;
        let mut bchar: i32 = 0;
        let mut z: Scaled = Scaled(0);
        let mut alpha: i32 = 0;
        let mut beta: i32 = 0;
        'l30: {
            'l11: {
                g = InternalFontNumber(FONT_BASE);
                file_opened = false;
                self.files.pack_file_name(nom, aire, StrNumber(959), &mut self.strings);
                if !self.find_font() {
                    break 'l11;
                }
                if !{
                    let mut t2 = take(&mut self.fonts.tfm_file);
                    let r3 = self.files.b_open_in(&mut t2);
                    self.fonts.tfm_file = t2;
                    r3
                } {
                    break 'l11;
                }
                file_opened = true;
                lf = self.fonts.tfm_file.cur as i32;
                if lf > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                lf = lf * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                lh = self.fonts.tfm_file.cur as i32;
                if lh > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                lh = lh * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                bc = self.fonts.tfm_file.cur as i32;
                if bc > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                bc = bc * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                ec = self.fonts.tfm_file.cur as i32;
                if ec > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                ec = ec * 256 + self.fonts.tfm_file.cur as i32;
                if bc > ec + 1 || ec > 255 {
                    break 'l11;
                }
                if bc > 255 {
                    bc = 1;
                    ec = 0;
                }
                self.fonts.tfm_file.get();
                nw = self.fonts.tfm_file.cur as i32;
                if nw > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                nw = nw * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                nh = self.fonts.tfm_file.cur as i32;
                if nh > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                nh = nh * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                nd = self.fonts.tfm_file.cur as i32;
                if nd > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                nd = nd * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                ni = self.fonts.tfm_file.cur as i32;
                if ni > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                ni = ni * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                nl = self.fonts.tfm_file.cur as i32;
                if nl > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                nl = nl * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                nk = self.fonts.tfm_file.cur as i32;
                if nk > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                nk = nk * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                ne = self.fonts.tfm_file.cur as i32;
                if ne > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                ne = ne * 256 + self.fonts.tfm_file.cur as i32;
                self.fonts.tfm_file.get();
                np = self.fonts.tfm_file.cur as i32;
                if np > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                np = np * 256 + self.fonts.tfm_file.cur as i32;
                if lf != 6 + lh + (ec - bc + 1) + nw + nh + nd + ni + nl + nk + ne + np {
                    break 'l11;
                }
                if nw == 0 || nh == 0 || nd == 0 || ni == 0 {
                    break 'l11;
                }
                lf = lf - 6 - lh;
                if np < 7 {
                    lf = lf + 7 - np;
                }
                if self.fonts.font_ptr == FONT_MAX
                    || self.fonts.fmem_ptr + lf > FONT_MEM_SIZE
                {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(950, &mut self.equivalents, &mut self.strings);
                    self.equivalents.sprint_cs(u, &mut self.printer, &mut self.strings);
                    self.printer
                        .print_char(61, &mut self.equivalents, &mut self.strings);
                    self.equivalents
                        .print_file_name(
                            nom.0,
                            aire.0,
                            347,
                            &mut self.printer,
                            &mut self.strings,
                        );
                    if s >= 0 {
                        self.printer
                            .print(884, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_scaled(s, &mut self.printer, &mut self.strings);
                        self.printer
                            .print(314, &mut self.equivalents, &mut self.strings);
                    } else if s != -1000 {
                        self.printer
                            .print(951, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_int((-s).0, &mut self.equivalents, &mut self.strings);
                    }
                    self.printer.print(960, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 4;
                    self.errors.help_line[3] = StrNumber(961);
                    self.errors.help_line[2] = StrNumber(962);
                    self.errors.help_line[1] = StrNumber(963);
                    self.errors.help_line[0] = StrNumber(964);
                    self.error()?;
                    break 'l30;
                }
                f = self.fonts.font_ptr + 1;
                self.fonts.char_base[f.index()] = self.fonts.fmem_ptr - bc;
                self.fonts.width_base[f.index()] = self.fonts.char_base[f.index()] + ec
                    + 1;
                self.fonts.height_base[f.index()] = self.fonts.width_base[f.index()]
                    + nw;
                self.fonts.depth_base[f.index()] = self.fonts.height_base[f.index()]
                    + nh;
                self.fonts.italic_base[f.index()] = self.fonts.depth_base[f.index()]
                    + nd;
                self.fonts.lig_kern_base[f.index()] = self.fonts.italic_base[f.index()]
                    + ni;
                self.fonts.kern_base[f.index()] = self.fonts.lig_kern_base[f.index()]
                    + nl - 32768;
                self.fonts.exten_base[f.index()] = self.fonts.kern_base[f.index()]
                    + 32768 + nk;
                self.fonts.param_base[f.index()] = self.fonts.exten_base[f.index()] + ne;
                if lh < 2 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                a = self.fonts.tfm_file.cur as i32;
                qw.b0 = a as u16;
                self.fonts.tfm_file.get();
                b = self.fonts.tfm_file.cur as i32;
                qw.b1 = b as u16;
                self.fonts.tfm_file.get();
                c = self.fonts.tfm_file.cur as i32;
                qw.b2 = c as u16;
                self.fonts.tfm_file.get();
                d = self.fonts.tfm_file.cur as i32;
                qw.b3 = d as u16;
                self.fonts.font_check[f.index()] = qw;
                self.fonts.tfm_file.get();
                z = Scaled(self.fonts.tfm_file.cur as i32);
                if z > 127 {
                    break 'l11;
                }
                self.fonts.tfm_file.get();
                z = z * 256 + Scaled(self.fonts.tfm_file.cur as i32);
                self.fonts.tfm_file.get();
                z = z * 256 + Scaled(self.fonts.tfm_file.cur as i32);
                self.fonts.tfm_file.get();
                z = z * 16 + Scaled(self.fonts.tfm_file.cur as i32 / 16);
                if z < 65536 {
                    break 'l11;
                }
                while lh > 2 {
                    self.fonts.tfm_file.get();
                    self.fonts.tfm_file.get();
                    self.fonts.tfm_file.get();
                    self.fonts.tfm_file.get();
                    lh -= 1;
                }
                self.fonts.font_dsize[f.index()] = z;
                if s != -1000 {
                    if s >= 0 {
                        z = s;
                    } else {
                        z = self.arith.xn_over_d(z, (-s).0, 1000);
                    };
                }
                self.fonts.font_size[f.index()] = z;
                for i4 in self.fonts.fmem_ptr..=self.fonts.width_base[f.index()] - 1 {
                    k = i4;
                    self.fonts.tfm_file.get();
                    a = self.fonts.tfm_file.cur as i32;
                    qw.b0 = a as u16;
                    self.fonts.tfm_file.get();
                    b = self.fonts.tfm_file.cur as i32;
                    qw.b1 = b as u16;
                    self.fonts.tfm_file.get();
                    c = self.fonts.tfm_file.cur as i32;
                    qw.b2 = c as u16;
                    self.fonts.tfm_file.get();
                    d = self.fonts.tfm_file.cur as i32;
                    qw.b3 = d as u16;
                    self.fonts.font_info[k as usize].set_qqqq(qw);
                    if a >= nw || b / 16 >= nh || b % 16 >= nd || c / 4 >= ni {
                        break 'l11;
                    }
                    match c % 4 {
                        LIG_TAG => {
                            if d >= nl {
                                break 'l11;
                            }
                        }
                        EXT_TAG => {
                            if d >= ne {
                                break 'l11;
                            }
                        }
                        LIST_TAG => {
                            'l45: {
                                if d < bc || d > ec {
                                    break 'l11;
                                }
                                while d < k + bc - self.fonts.fmem_ptr {
                                    qw = self
                                        .fonts
                                        .font_info[(self.fonts.char_base[f.index()] + d) as usize]
                                        .qqqq();
                                    if qw.b2 as i32 % 4 != LIST_TAG {
                                        break 'l45;
                                    }
                                    d = qw.b3 as i32;
                                }
                                if d == k + bc - self.fonts.fmem_ptr {
                                    break 'l11;
                                }
                            };
                        }
                        _ => {}
                    };
                }
                alpha = 16;
                if z >= 134217728 {
                    return Err(Exit::PdfError(StrNumber(586), StrNumber(965)));
                }
                while z >= 8388608 {
                    z = z / 2;
                    alpha += alpha;
                }
                beta = 256 / alpha;
                alpha = (alpha * z).0;
                for i5 in self
                    .fonts
                    .width_base[f.index()]..=self.fonts.lig_kern_base[f.index()] - 1
                {
                    k = i5;
                    self.fonts.tfm_file.get();
                    a = self.fonts.tfm_file.cur as i32;
                    self.fonts.tfm_file.get();
                    b = self.fonts.tfm_file.cur as i32;
                    self.fonts.tfm_file.get();
                    c = self.fonts.tfm_file.cur as i32;
                    self.fonts.tfm_file.get();
                    d = self.fonts.tfm_file.cur as i32;
                    sw = ((d * z / 256 + c * z) / 256 + b * z) / beta;
                    if a == 0 {
                        self.fonts.font_info[k as usize].set_int(sw.0);
                    } else if a == 255 {
                        self.fonts.font_info[k as usize].set_int((sw - Scaled(alpha)).0);
                    } else {
                        break 'l11;
                    };
                }
                if self.fonts.font_info[self.fonts.width_base[f.index()] as usize].int()
                    != 0
                {
                    break 'l11;
                }
                if self.fonts.font_info[self.fonts.height_base[f.index()] as usize].int()
                    != 0
                {
                    break 'l11;
                }
                if self.fonts.font_info[self.fonts.depth_base[f.index()] as usize].int()
                    != 0
                {
                    break 'l11;
                }
                if self.fonts.font_info[self.fonts.italic_base[f.index()] as usize].int()
                    != 0
                {
                    break 'l11;
                }
                bch_label = 32767;
                bchar = 256;
                if nl > 0 {
                    for i6 in self
                        .fonts
                        .lig_kern_base[f
                        .index()]..=self.fonts.kern_base[f.index()] + 32767
                    {
                        k = i6;
                        self.fonts.tfm_file.get();
                        a = self.fonts.tfm_file.cur as i32;
                        qw.b0 = a as u16;
                        self.fonts.tfm_file.get();
                        b = self.fonts.tfm_file.cur as i32;
                        qw.b1 = b as u16;
                        self.fonts.tfm_file.get();
                        c = self.fonts.tfm_file.cur as i32;
                        qw.b2 = c as u16;
                        self.fonts.tfm_file.get();
                        d = self.fonts.tfm_file.cur as i32;
                        qw.b3 = d as u16;
                        self.fonts.font_info[k as usize].set_qqqq(qw);
                        if a > 128 {
                            if 256 * c + d >= nl {
                                break 'l11;
                            }
                            if a == 255 {
                                if k == self.fonts.lig_kern_base[f.index()] {
                                    bchar = b;
                                }
                            }
                        } else {
                            if b != bchar {
                                if b < bc || b > ec {
                                    break 'l11;
                                }
                                qw = self
                                    .fonts
                                    .font_info[(self.fonts.char_base[f.index()] + b) as usize]
                                    .qqqq();
                                if !(qw.b0 as i32 > MIN_QUARTERWORD) {
                                    break 'l11;
                                }
                            }
                            if c < 128 {
                                if d < bc || d > ec {
                                    break 'l11;
                                }
                                qw = self
                                    .fonts
                                    .font_info[(self.fonts.char_base[f.index()] + d) as usize]
                                    .qqqq();
                                if !(qw.b0 as i32 > MIN_QUARTERWORD) {
                                    break 'l11;
                                }
                            } else if 256 * (c - 128) + d >= nk {
                                break 'l11;
                            }
                            if a < 128 {
                                if k - self.fonts.lig_kern_base[f.index()] + a + 1 >= nl {
                                    break 'l11;
                                }
                            }
                        };
                    }
                    if a == 255 {
                        bch_label = 256 * c + d;
                    }
                }
                for i7 in self.fonts.kern_base[f.index()]
                    + 32768..=self.fonts.exten_base[f.index()] - 1
                {
                    k = i7;
                    self.fonts.tfm_file.get();
                    a = self.fonts.tfm_file.cur as i32;
                    self.fonts.tfm_file.get();
                    b = self.fonts.tfm_file.cur as i32;
                    self.fonts.tfm_file.get();
                    c = self.fonts.tfm_file.cur as i32;
                    self.fonts.tfm_file.get();
                    d = self.fonts.tfm_file.cur as i32;
                    sw = ((d * z / 256 + c * z) / 256 + b * z) / beta;
                    if a == 0 {
                        self.fonts.font_info[k as usize].set_int(sw.0);
                    } else if a == 255 {
                        self.fonts.font_info[k as usize].set_int((sw - Scaled(alpha)).0);
                    } else {
                        break 'l11;
                    };
                }
                for i8 in self
                    .fonts
                    .exten_base[f.index()]..=self.fonts.param_base[f.index()] - 1
                {
                    k = i8;
                    self.fonts.tfm_file.get();
                    a = self.fonts.tfm_file.cur as i32;
                    qw.b0 = a as u16;
                    self.fonts.tfm_file.get();
                    b = self.fonts.tfm_file.cur as i32;
                    qw.b1 = b as u16;
                    self.fonts.tfm_file.get();
                    c = self.fonts.tfm_file.cur as i32;
                    qw.b2 = c as u16;
                    self.fonts.tfm_file.get();
                    d = self.fonts.tfm_file.cur as i32;
                    qw.b3 = d as u16;
                    self.fonts.font_info[k as usize].set_qqqq(qw);
                    if a != 0 {
                        if a < bc || a > ec {
                            break 'l11;
                        }
                        qw = self
                            .fonts
                            .font_info[(self.fonts.char_base[f.index()] + a) as usize]
                            .qqqq();
                        if !(qw.b0 as i32 > MIN_QUARTERWORD) {
                            break 'l11;
                        }
                    }
                    if b != 0 {
                        if b < bc || b > ec {
                            break 'l11;
                        }
                        qw = self
                            .fonts
                            .font_info[(self.fonts.char_base[f.index()] + b) as usize]
                            .qqqq();
                        if !(qw.b0 as i32 > MIN_QUARTERWORD) {
                            break 'l11;
                        }
                    }
                    if c != 0 {
                        if c < bc || c > ec {
                            break 'l11;
                        }
                        qw = self
                            .fonts
                            .font_info[(self.fonts.char_base[f.index()] + c) as usize]
                            .qqqq();
                        if !(qw.b0 as i32 > MIN_QUARTERWORD) {
                            break 'l11;
                        }
                    }
                    if d < bc || d > ec {
                        break 'l11;
                    }
                    qw = self
                        .fonts
                        .font_info[(self.fonts.char_base[f.index()] + d) as usize]
                        .qqqq();
                    if !(qw.b0 as i32 > MIN_QUARTERWORD) {
                        break 'l11;
                    }
                }
                for i9 in 1..=np {
                    k = i9;
                    if k == 1 {
                        self.fonts.tfm_file.get();
                        sw = Scaled(self.fonts.tfm_file.cur as i32);
                        if sw > 127 {
                            sw -= 256;
                        }
                        self.fonts.tfm_file.get();
                        sw = sw * 256 + Scaled(self.fonts.tfm_file.cur as i32);
                        self.fonts.tfm_file.get();
                        sw = sw * 256 + Scaled(self.fonts.tfm_file.cur as i32);
                        self.fonts.tfm_file.get();
                        self.fonts
                            .font_info[self.fonts.param_base[f.index()] as usize]
                            .set_int(
                                (sw * 16 + Scaled(self.fonts.tfm_file.cur as i32 / 16)).0,
                            );
                    } else {
                        self.fonts.tfm_file.get();
                        a = self.fonts.tfm_file.cur as i32;
                        self.fonts.tfm_file.get();
                        b = self.fonts.tfm_file.cur as i32;
                        self.fonts.tfm_file.get();
                        c = self.fonts.tfm_file.cur as i32;
                        self.fonts.tfm_file.get();
                        d = self.fonts.tfm_file.cur as i32;
                        sw = ((d * z / 256 + c * z) / 256 + b * z) / beta;
                        if a == 0 {
                            self.fonts
                                .font_info[(self.fonts.param_base[f.index()] + k - 1)
                                    as usize]
                                .set_int(sw.0);
                        } else if a == 255 {
                            self.fonts
                                .font_info[(self.fonts.param_base[f.index()] + k - 1)
                                    as usize]
                                .set_int((sw - Scaled(alpha)).0);
                        } else {
                            break 'l11;
                        };
                    };
                }
                if self.fonts.tfm_file.eof() {
                    break 'l11;
                }
                for i10 in np + 1..=7 {
                    k = i10;
                    self.fonts
                        .font_info[(self.fonts.param_base[f.index()] + k - 1) as usize]
                        .set_int(0);
                }
                if np >= 7 {
                    self.fonts.font_params[f.index()] = np;
                } else {
                    self.fonts.font_params[f.index()] = 7;
                };
                self.fonts.hyphen_char[f.index()] = self
                    .equivalents
                    .default_hyphen_char();
                self.fonts.skew_char[f.index()] = self.equivalents.default_skew_char();
                if bch_label < nl {
                    self.fonts.bchar_label[f.index()] = bch_label
                        + self.fonts.lig_kern_base[f.index()];
                } else {
                    self.fonts.bchar_label[f.index()] = NON_ADDRESS;
                };
                self.fonts.font_bchar[f.index()] = bchar as u16;
                self.fonts.font_false_bchar[f.index()] = bchar as u16;
                if bchar <= ec {
                    if bchar >= bc {
                        qw = self
                            .fonts
                            .font_info[(self.fonts.char_base[f.index()] + bchar)
                                as usize]
                            .qqqq();
                        if qw.b0 as i32 > MIN_QUARTERWORD {
                            self.fonts.font_false_bchar[f.index()] = 256;
                        }
                    }
                }
                self.fonts.font_name[f.index()] = nom;
                self.fonts.font_area[f.index()] = aire;
                self.fonts.font_bc[f.index()] = bc as u8;
                self.fonts.font_ec[f.index()] = ec as u8;
                self.fonts.font_glue[f.index()] = Pointer(0);
                self.fonts.char_base[f.index()] = self.fonts.char_base[f.index()];
                self.fonts.width_base[f.index()] = self.fonts.width_base[f.index()];
                self.fonts.lig_kern_base[f.index()] = self
                    .fonts
                    .lig_kern_base[f.index()];
                self.fonts.kern_base[f.index()] = self.fonts.kern_base[f.index()];
                self.fonts.exten_base[f.index()] = self.fonts.exten_base[f.index()];
                self.fonts.param_base[f.index()] = self.fonts.param_base[f.index()] - 1;
                self.fonts.fmem_ptr += lf;
                self.fonts.font_ptr = f;
                g = f;
                break 'l30;
            };
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(950, &mut self.equivalents, &mut self.strings);
            self.equivalents.sprint_cs(u, &mut self.printer, &mut self.strings);
            self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_file_name(
                    nom.0,
                    aire.0,
                    347,
                    &mut self.printer,
                    &mut self.strings,
                );
            if s >= 0 {
                self.printer.print(884, &mut self.equivalents, &mut self.strings);
                self.equivalents.print_scaled(s, &mut self.printer, &mut self.strings);
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            } else if s != -1000 {
                self.printer.print(951, &mut self.equivalents, &mut self.strings);
                self.printer.print_int((-s).0, &mut self.equivalents, &mut self.strings);
            }
            if file_opened {
                self.printer.print(952, &mut self.equivalents, &mut self.strings);
            } else {
                self.printer.print(953, &mut self.equivalents, &mut self.strings);
            };
            self.errors.help_ptr = 5;
            self.errors.help_line[4] = StrNumber(954);
            self.errors.help_line[3] = StrNumber(955);
            self.errors.help_line[2] = StrNumber(956);
            self.errors.help_line[1] = StrNumber(957);
            self.errors.help_line[0] = StrNumber(958);
            self.error()?;
        };
        if file_opened {
            let mut t0 = take(&mut self.fonts.tfm_file);
            let r1 = b_close(&mut t0);
            self.fonts.tfm_file = t0;
            r1;
        }
        ret = g;
        Ok(ret)
    }

    /// When TeX wants to typeset a character that doesn’t exist, the
    /// character node is not created; thus the output routine can assume
    /// that characters exist when it sees them. The following procedure
    /// prints a warning message unless the user has suppressed it.
    ///
    /// §614
    pub fn char_warning(&mut self, mut f: InternalFontNumber, mut c: i32) {
        let mut old_setting: i32 = 0;
        if self.equivalents.tracing_lost_chars() > 0 {
            old_setting = self.equivalents.tracing_online();
            if self.etex.etex_ex() && self.equivalents.tracing_lost_chars() > 1 {
                self.equivalents.set_tracing_online(1);
            }
            self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
            self.printer
                .print_nl(StrNumber(976), &mut self.equivalents, &mut self.strings);
            self.printer.print(c, &mut self.equivalents, &mut self.strings);
            self.printer.print(977, &mut self.equivalents, &mut self.strings);
            self.printer
                .slow_print(
                    self.fonts.font_name[f.index()].0,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print_char(33, &mut self.equivalents, &mut self.strings);
            self.equivalents.end_diagnostic(false, &mut self.printer, &mut self.strings);
            self.equivalents.set_tracing_online(old_setting);
        }
    }

    /// Here is a function that returns a pointer to a character node for a
    /// given character in a given font. If that character doesn’t exist,
    /// `null` is returned instead.
    ///
    /// §615
    pub fn new_character(
        &mut self,
        mut f: InternalFontNumber,
        mut c: i32,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        if self.fonts.font_bc[f.index()] as i32 <= c {
            if self.fonts.font_ec[f.index()] as i32 >= c {
                if self
                    .fonts
                    .font_info[(self.fonts.char_base[f.index()] + c) as usize]
                    .qqqq_b0() > MIN_QUARTERWORD
                {
                    p = self.get_avail()?;
                    self.memory.set_type(p, Type(f.0));
                    self.memory.set_subtype(p, c);
                    ret = p;
                    return Ok(ret);
                }
            }
        }
        self.char_warning(f, c);
        ret = Pointer(0);
        Ok(ret)
    }
}
