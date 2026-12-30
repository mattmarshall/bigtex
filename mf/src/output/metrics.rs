//! Font metric data: the TFM file.
//!
//! Methods of [`Mf`]:
//!
//! - [`tfm_check`](crate::Mf::tfm_check)
//! - [`get_code`](crate::Mf::get_code): Scans a character code value.
//! - [`set_tag`](crate::Mf::set_tag)
//! - [`do_tfm_command`](crate::Mf::do_tfm_command)
//! - [`sort_in`](crate::Mf::sort_in): Straight linear insertion is good enough for sorting, since the lists are usually not terribly long.
//! - [`min_cover`](crate::Mf::min_cover): Now we come to the interesting part, where we reduce the list if necessary until it has the required size.
//! - [`threshold`](crate::Mf::threshold): The smallest `d` such that a given list can be covered with `m` intervals is determined by the `threshold` routine, which is sort of an inverse to `min_cover`.
//! - [`skimp`](crate::Mf::skimp): The `skimp` procedure reduces the current list to at most `m` entries, by changing values if necessary.
//! - [`tfm_warning`](crate::Mf::tfm_warning): A warning message is issued whenever something is perturbed by more than 1/16 pt.
//! - [`fix_design_size`](crate::Mf::fix_design_size): Bytes 5–8 of the header are set to the design size, unless the user has some crazy reason for specifying them differently.
//! - [`dimen_out`](crate::Mf::dimen_out): The `dimen_out` procedure computes a `fix_word` relative to the design size.
//! - [`fix_check_sum`](crate::Mf::fix_check_sum): If the user has not specified any of the first four header bytes, the `fix_check_sum` procedure replaces them by a “check sum” computed from the `tfm_width` data relative to the design size.
//!
//! # Font metric data
//!
//! Part 45 of the book, §1087 to §1141.
//!
//! ## §1087
//!
//! TeX gets its knowledge about fonts from font metric files, also called
//! `TFM` files; the ‘`T`’ in ‘`TFM`’ stands for TeX,
//! but other programs know about them too. One of METAFONT’s duties is to
//! write `TFM` files so that the user’s fonts can readily be
//! applied to typesetting.
//!
//! The information in a `TFM` file appears in a sequence of 8-bit bytes.
//! Since the number of bytes is always a multiple of 4, we could
//! also regard the file as a sequence of 32-bit words, but METAFONT uses the
//! byte interpretation. The format of `TFM` files was designed by
//! Lyle Ramshaw in 1980. The intent is to convey a lot of different kinds
//! of information in a compact but useful form.
//!
//! ## §1088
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
//! ## §1089
//!
//! The rest of the `TFM` file may be regarded as a sequence of ten data
//! arrays having the informal specification
//!
//! ~~~text
//! \def\arr$[#1]#2${\&{array} $[#1]$ \&{of} #2}
//! \tabskip\centering
//! \halign to\displaywidth{\hfil\\{#}\tabskip=0pt&$\,:\,$\arr#\hfil
//!  \tabskip\centering\cr
//! header&|[0..lh-1]|\cr
//! char\_info&|[bc..ec]char_info_word|\cr
//! width&|[0..nw-1]fix_word|\cr
//! height&|[0..nh-1]fix_word|\cr
//! depth&|[0..nd-1]fix_word|\cr
//! italic&|[0..ni-1]fix_word|\cr
//! lig\_kern&|[0..nl-1]lig_kern_command|\cr
//! kern&|[0..nk-1]fix_word|\cr
//! exten&|[0..ne-1]extensible_recipe|\cr
//! param&|[1..np]fix_word|\cr}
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
//! ## §1090
//!
//! The first data array is a block of header information, which contains
//! general facts about the font. The header must contain at least two words,
//! `header[0]` and `header[1]`, whose meaning is explained below.  Additional
//! header information of use to other software routines might also be
//! included, and METAFONT will generate it if the `headerbyte` command occurs.
//! For example, 16 more words of header information are in use at the Xerox
//! Palo Alto Research Center; the first ten specify the character coding
//! scheme used (e.g., ‘`XEROX TEXT`’ or ‘`TEX MATHSY`’), the next five
//! give the font family name (e.g., ‘`HELVETICA`’ or ‘`CMSY`’), and the
//! last gives the “face byte.”
//!
//! - `header[0]` is a 32-bit check sum that METAFONT will copy into
//! the `GF` output file. This helps ensure consistency between files,
//! since TeX records the check sums from the `TFM`’s it reads, and these
//! should match the check sums on actual fonts that are used.  The actual
//! relation between this check sum and the rest of the `TFM` file is not
//! important; the check sum is simply an identification number with the
//! property that incompatible fonts almost always have distinct check sums.
//!
//! - `header[1]` is a `fix_word` containing the design size of the
//! font, in units of TeX points. This number must be at least 1.0; it is
//! fairly arbitrary, but usually the design size is 10.0 for a “10 point”
//! font, i.e., a font that was designed to look best at a 10-point size,
//! whatever that really means. When a TeX user asks for a font ‘`at`
//! `δ` `pt`’, the effect is to override the design size and replace it
//! by `δ`, and to multiply the `x` and `y` coordinates of the points in
//! the font image by a factor of `δ` divided by the design size.  *All other dimensions in the `TFM` file are `fix_word` numbers in design-size units.* Thus, for example, the value of `param[6]`,
//! which defines the `em` unit, is often the `fix_word` value `2^20=1.0`,
//! since many fonts have a design size equal to one em.  The other dimensions
//! must be less than 16 design-size units in absolute value; thus,
//! `header[1]` and `param[1]` are the only `fix_word` entries in the whole
//! `TFM` file whose first byte might be something besides 0 or 255.
//!
//! ## §1091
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
//! - fourth byte: `remainder` (8 bits)
//!
//! The actual width of a character is `width``[width_index]`, in design-size
//! units; this is a device for compressing information, since many characters
//! have the same width. Since it is quite common for many characters
//! to have the same height, depth, or italic correction, the `TFM` format
//! imposes a limit of 16 different heights, 16 different depths, and
//! 64 different italic corrections.
//!
//! Incidentally, the relation `width[0]=height[0]=depth[0]= italic[0]=0` should always hold, so that an index of zero implies a
//! value of zero.  The `width_index` should never be zero unless the
//! character does not exist in the font, since a character is valid if and
//! only if it lies between `bc` and `ec` and has a nonzero `width_index`.
//!
//! ## §1092
//!
//! The `tag` field in a `char_info_word` has four values that explain how to
//! interpret the `remainder` field.
//!
//! ~~~text
//! \def\hangg#1 {\hang\hbox{#1 }}
//! \yskip\hangg|tag=0| (|no_tag|) means that |remainder| is unused.
//! ~~~
//!
//! - `tag=1` ([`lig_tag`]) means that this character has a ligature/kerning
//! program starting at location `remainder` in the [`lig_kern`] array.
//!
//! - `tag=2` ([`list_tag`]) means that this character is part of a chain of
//! characters of ascending sizes, and not the largest in the chain.  The
//! `remainder` field gives the character code of the next larger character.
//!
//! - `tag=3` ([`ext_tag`]) means that this character code represents an
//! extensible character, i.e., a character that is built up of smaller pieces
//! so that it can be made arbitrarily large. The pieces are specified in
//! `exten[remainder]`.
//!
//! Characters with `tag=2` and `tag=3` are treated as characters with `tag=0`
//! unless they are used in special circumstances in math formulas. For example,
//! TeX’s `\sum` operation looks for a [`list_tag`], and the `\left`
//! operation looks for both [`list_tag`] and [`ext_tag`].
//!
//! ## §1093
//!
//! The [`lig_kern`] array contains instructions in a simple programming language
//! that explains what to do for special letter pairs. Each word in this array is a
//! `lig_kern_command` of four bytes.
//!
//! - first byte: [`skip_byte`], indicates that this is the final program
//! step if the byte is 128 or more, otherwise the next step is obtained by
//! skipping this number of intervening steps.
//!
//! - second byte: `next_char`, “if `next_char` follows the current character,
//! then perform the operation and stop, otherwise continue.”
//!
//! - third byte: `op_byte`, indicates a ligature step if less than 128,
//! a kern step otherwise.
//!
//! - fourth byte: `remainder`.
//!
//! In a kern step, an
//! additional space equal to `kern[256*(op_byte-128)+remainder]` is inserted
//! between the current character and `next_char`. This amount is
//! often negative, so that the characters are brought closer together
//! by kerning; but it might be positive.
//!
//! There are eight kinds of ligature steps, having `op_byte` codes `4a+2b+c` where
//! `0≤a≤b+c` and `0≤b,c≤1`. The character whose code is
//! `remainder` is inserted between the current character and `next_char`;
//! then the current character is deleted if `b=0`, and `next_char` is
//! deleted if `c=0`; then we pass over `a` characters to reach the next
//! current character (which may have a ligature/kerning program of its own).
//!
//! If the very first instruction of the [`lig_kern`] array has `skip_byte=255`,
//! the `next_char` byte is the so-called boundary character of this font;
//! the value of `next_char` need not lie between `bc` and `ec`.
//! If the very last instruction of the [`lig_kern`] array has `skip_byte=255`,
//! there is a special ligature/kerning program for a boundary character at the
//! left, beginning at location `256*op_byte+remainder`.
//! The interpretation is that TeX puts implicit boundary characters
//! before and after each consecutive string of characters from the same font.
//! These implicit characters do not appear in the output, but they can affect
//! ligatures and kerning.
//!
//! If the very first instruction of a character’s [`lig_kern`] program has
//! `skip_byte>128`, the program actually begins in location
//! `256*op_byte+remainder`. This feature allows access to large [`lig_kern`]
//! arrays, because the first instruction must otherwise
//! appear in a location `<=255`.
//!
//! Any instruction with `skip_byte>128` in the [`lig_kern`] array must satisfy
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
//! ## §1094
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
//! ## §1095
//!
//! The final portion of a `TFM` file is the [`param`] array, which is another
//! sequence of `fix_word` values.
//!
//! - `param[1]=slant` is the amount of italic slant, which is used
//! to help position accents. For example, `slant=.25` means that when you go
//! up one unit, you also go .25 units to the right. The `slant` is a pure
//! number; it is the only `fix_word` other than the design size itself that is
//! not scaled by the design size.
//!
//! - `param[2]=space` is the normal spacing between words in text.
//! Note that character 0o40 in the font need not have anything to do with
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
//! to zero.
//!
//! ## §1096
//!
//! So that is what `TFM` files hold. One of METAFONT’s duties is to output such
//! information, and it does this all at once at the end of a job.
//! In order to prepare for such frenetic activity, it squirrels away the
//! necessary facts in various arrays as information becomes available.
//!
//! Character dimensions (`charwd`, `charht`, `chardp`, and `charic`)
//! are stored respectively in [`tfm_width`], [`tfm_height`], [`tfm_depth`], and
//! [`tfm_ital_corr`]. Other information about a character (e.g., about
//! its ligatures or successors) is accessible via the [`char_tag`] and
//! [`char_remainder`] arrays. Other information about the font as a whole
//! is kept in additional arrays called [`header_byte`], [`lig_kern`],
//! [`kern`], [`exten`], and [`param`].
//!
//! ## §1100
//!
//! Now let’s consider METAFONT’s special `TFM`-oriented commands.
//!
//! ## §1110
//!
//! Local labels are implemented by maintaining the [`skip_table`] array,
//! where `skip_table[c]` is either `undefined_label` or the address of the
//! most recent lig/kern instruction that skips to local label `c`. In the
//! latter case, the [`skip_byte`] in that instruction will (temporarily)
//! be zero if there were no prior skips to this label, or it will be the
//! distance to the prior skip.
//!
//! We may need to cancel skips that span more than 127 lig/kern steps.
//!
//! ## §1116
//!
//! OK: We’ve stored all the data that is needed for the `TFM` file.
//! All that remains is to output it in the correct format.
//!
//! An interesting problem needs to be solved in this connection, because
//! the `TFM` format allows at most 256 widths, 16 heights, 16 depths,
//! and 64 italic corrections. If the data has more distinct values than
//! this, we want to meet the necessary restrictions by perturbing the
//! given values as little as possible.
//!
//! METAFONT solves this problem in two steps. First the values of a given
//! kind (widths, heights, depths, or italic corrections) are sorted;
//! then the list of sorted values is perturbed, if necessary.
//!
//! The sorting operation is facilitated by having a special node of
//! essentially infinite [`value`] at the end of the current list.
//!
//! ## §1124
//!
//! Here’s an example of how we use these routines.
//! The width data needs to be perturbed only if there are 256 distinct
//! widths, but METAFONT must check for this case even though it is
//! highly unusual.
//!
//! An integer variable `k` will be defined when we use this code.
//! The [`dimen_head`] array will contain pointers to the sorted
//! lists of dimensions.
//!
//! ## §1126
//!
//! Heights, depths, and italic corrections are different from widths
//! not only because their list length is more severely restricted, but
//! also because zero values do not need to be put into the lists.
//!
//! ## §1135
//!
//! Integer variables `lh`, `k`, and `lk_offset` will be defined when we use
//! this code.
//!
//! ## §1137
//!
//! We need to output special instructions at the beginning of the
//! [`lig_kern`] array in order to specify the right boundary character
//! and/or to handle starting addresses that exceed 255. The [`label_loc`]
//! and [`label_char`] arrays have been set up to record all the
//! starting addresses; we have `-1=label_loc[0]<label_loc[1]≤⋯≤label_loc[label_ptr]`.
//!
//! [`char_remainder`]: field@crate::output::metrics::Metrics::char_remainder
//! [`char_tag`]: field@crate::output::metrics::Metrics::char_tag
//! [`dimen_head`]: field@crate::output::metrics::Metrics::dimen_head
//! [`ext_tag`]: crate::output::metrics::EXT_TAG
//! [`exten`]: field@crate::output::metrics::Metrics::exten
//! [`header_byte`]: field@crate::output::metrics::Metrics::header_byte
//! [`kern`]: field@crate::output::metrics::Metrics::kern
//! [`label_char`]: field@crate::output::metrics::Metrics::label_char
//! [`label_loc`]: field@crate::output::metrics::Metrics::label_loc
//! [`lig_kern`]: field@crate::output::metrics::Metrics::lig_kern
//! [`lig_tag`]: crate::output::metrics::LIG_TAG
//! [`list_tag`]: crate::output::metrics::LIST_TAG
//! [`param`]: field@crate::output::metrics::Metrics::param
//! [`skip_byte`]: crate::output::metrics::Metrics::skip_byte
//! [`skip_table`]: field@crate::output::metrics::Metrics::skip_table
//! [`tfm_depth`]: field@crate::output::metrics::Metrics::tfm_depth
//! [`tfm_height`]: field@crate::output::metrics::Metrics::tfm_height
//! [`tfm_ital_corr`]: field@crate::output::metrics::Metrics::tfm_ital_corr
//! [`tfm_width`]: field@crate::output::metrics::Metrics::tfm_width
//! [`value`]: crate::memory::Memory::value

use crate::Mf;
use crate::config::{HEADER_SIZE, LIG_TABLE_SIZE, MAX_FONT_DIMEN, MAX_KERNS, MEM_MIN};
use crate::strings::PoolPointer;
use crate::arith::{Scaled, round_unscaled};
use crate::errors::ERROR_STOP_MODE;
use crate::memory::Pointer;
use crate::memory::word::FourQuarters;
use crate::symbols::commands::{
    BCHAR_LABEL, COLON, COMMA, DOUBLE_COLON, KNOWN, LIG_KERN_TOKEN, SKIP_TO, STRING_TYPE,
};
use crate::variables::VALUE_NODE_SIZE;
use pascal_rt::{PascalFile, boxed, zero};

/// §1101
pub const CHAR_LIST_CODE: i32 = 0;

/// §1101
pub const EXTENSIBLE_CODE: i32 = 2;

/// Character is extensible.
///
/// §1092
pub const EXT_TAG: i32 = 3;

/// §1101
pub const FONT_DIMEN_CODE: i32 = 4;

/// §1101
pub const HEADER_BYTE_CODE: i32 = 3;

/// Op code for a kern step.
///
/// §1093
pub const KERN_FLAG: i32 = 128;

/// §1101
pub const LIG_TABLE_CODE: i32 = 1;

/// Character has a ligature/kerning program.
///
/// §1092
pub const LIG_TAG: i32 = 1;

/// Character has a successor in a charlist.
///
/// §1092
pub const LIST_TAG: i32 = 2;

/// Vanilla character.
///
/// §1092
pub const NO_TAG: i32 = 0;

/// Value indicating ‘`STOP`’ in a lig/kern program.
///
/// §1093
pub const STOP_FLAG: i32 = 128;

/// Font metric data: the TFM file.
pub struct Metrics {
    /// The font metric output goes here.
    ///
    /// §1087
    pub tfm_file: PascalFile<u8>,
    /// Full name of the font metric file.
    ///
    /// §1087
    pub metric_file_name: i32,
    /// Smallest and largest character codes shipped out.
    ///
    /// §1096
    pub bc: i32,
    /// Smallest and largest character codes shipped out.
    ///
    /// §1096
    pub ec: i32,
    /// `charwd` values.
    ///
    /// §1096
    pub tfm_width: Box<[Scaled]>,
    /// `charht` values.
    ///
    /// §1096
    pub tfm_height: Box<[Scaled]>,
    /// `chardp` values.
    ///
    /// §1096
    pub tfm_depth: Box<[Scaled]>,
    /// `charic` values.
    ///
    /// §1096
    pub tfm_ital_corr: Box<[Scaled]>,
    /// Has this code been shipped out?
    ///
    /// §1096
    pub char_exists: Box<[bool]>,
    /// `remainder` category.
    ///
    /// §1096
    pub char_tag: Box<[u8]>,
    /// The `remainder` byte.
    ///
    /// §1096
    pub char_remainder: Box<[u16]>,
    /// Bytes of the `TFM` header, or `-1` if unset.
    ///
    /// §1096
    pub header_byte: Box<[i16]>,
    /// The ligature/kern table.
    ///
    /// §1096
    pub lig_kern: Box<[FourQuarters]>,
    /// The number of ligature/kern steps so far.
    ///
    /// §1096
    pub nl: i32,
    /// Distinct kerning amounts.
    ///
    /// §1096
    pub kern: Box<[Scaled]>,
    /// The number of distinct kerns so far.
    ///
    /// §1096
    pub nk: i32,
    /// Extensible character recipes.
    ///
    /// §1096
    pub exten: Box<[FourQuarters]>,
    /// The number of extensible characters so far.
    ///
    /// §1096
    pub ne: i32,
    /// `fontdimen` parameters.
    ///
    /// §1096
    pub param: Box<[Scaled]>,
    /// The largest `fontdimen` parameter specified so far.
    ///
    /// §1096
    pub np: i32,
    /// Sizes of `TFM` subtables.
    ///
    /// §1096
    pub nw: i32,
    /// Sizes of `TFM` subtables.
    ///
    /// §1096
    pub nh: i32,
    /// Sizes of `TFM` subtables.
    ///
    /// §1096
    pub nd: i32,
    /// Sizes of `TFM` subtables.
    ///
    /// §1096
    pub ni: i32,
    /// Local label status.
    ///
    /// §1096
    pub skip_table: Box<[u16]>,
    /// Has there been a lig/kern step in this command yet?
    ///
    /// §1096
    pub lk_started: bool,
    /// Right boundary character.
    ///
    /// §1096
    pub bchar: i32,
    /// Left boundary starting location.
    ///
    /// §1096
    pub bch_label: i32,
    /// Registers used for lig/kern processing.
    ///
    /// §1096
    pub ll: i32,
    /// Registers used for lig/kern processing.
    ///
    /// §1096
    pub lll: i32,
    /// Lig/kern starting addresses.
    ///
    /// §1096
    pub label_loc: Box<[i16]>,
    /// Characters for [`label_loc`].
    ///
    /// §1096
    ///
    /// [`label_loc`]: field@crate::output::metrics::Metrics::label_loc
    pub label_char: Box<[u8]>,
    /// Highest position occupied in [`label_loc`].
    ///
    /// §1096
    ///
    /// [`label_loc`]: field@crate::output::metrics::Metrics::label_loc
    pub label_ptr: i32,
    /// Quantity related to `TFM` rounding.
    ///
    /// §1119
    pub perturbation: Scaled,
    /// The list is this much too long.
    ///
    /// §1119
    pub excess: i32,
    /// Lists of `TFM` dimensions.
    ///
    /// §1125
    pub dimen_head: Box<[u16]>,
    /// Bound on widths, heights, kerns, etc.
    ///
    /// §1130
    pub max_tfm_dimen: Scaled,
    /// The number of data entries that were out of bounds.
    ///
    /// §1130
    pub tfm_changed: i32,
}

impl Default for Metrics {
    fn default() -> Self {
        Metrics {
            tfm_file: zero(),
            metric_file_name: 0,
            bc: 0,
            ec: 0,
            tfm_width: boxed(256),
            tfm_height: boxed(256),
            tfm_depth: boxed(256),
            tfm_ital_corr: boxed(256),
            char_exists: boxed(256),
            char_tag: boxed(256),
            char_remainder: boxed(256),
            header_byte: boxed(100),
            lig_kern: boxed(5001),
            nl: 0,
            kern: boxed(501),
            nk: 0,
            exten: boxed(256),
            ne: 0,
            param: boxed(50),
            np: 0,
            nw: 0,
            nh: 0,
            nd: 0,
            ni: 0,
            skip_table: boxed(256),
            lk_started: false,
            bchar: 0,
            bch_label: 0,
            ll: 0,
            lll: 0,
            label_loc: boxed(257),
            label_char: boxed(256),
            label_ptr: 0,
            perturbation: Scaled(0),
            excess: 0,
            dimen_head: boxed(4),
            max_tfm_dimen: Scaled(0),
            tfm_changed: 0,
        }
    }
}

impl Metrics {
    /// §1093
    pub fn skip_byte(&self, p: i32) -> i32 {
        self.lig_kern[p as usize].b0()
    }

    /// §1093
    pub fn set_skip_byte(&mut self, p: i32, v: i32) {
        self.lig_kern[p as usize].set_b0(v);
    }

    /// §1093
    pub fn set_next_char(&mut self, p: i32, v: i32) {
        self.lig_kern[p as usize].set_b1(v);
    }

    /// §1093
    pub fn set_op_byte(&mut self, p: i32, v: i32) {
        self.lig_kern[p as usize].set_b2(v);
    }

    /// §1093
    pub fn set_rem_byte(&mut self, p: i32, v: i32) {
        self.lig_kern[p as usize].set_b3(v);
    }

    /// `top` piece in a recipe.
    ///
    /// §1094
    pub fn set_ext_top(&mut self, p: i32, v: i32) {
        self.exten[p as usize].set_b0(v);
    }

    /// `mid` piece in a recipe.
    ///
    /// §1094
    pub fn set_ext_mid(&mut self, p: i32, v: i32) {
        self.exten[p as usize].set_b1(v);
    }

    /// `bot` piece in a recipe.
    ///
    /// §1094
    pub fn set_ext_bot(&mut self, p: i32, v: i32) {
        self.exten[p as usize].set_b2(v);
    }

    /// `rep` piece in a recipe.
    ///
    /// §1094
    pub fn set_ext_rep(&mut self, p: i32, v: i32) {
        self.exten[p as usize].set_b3(v);
    }

    /// Output two bytes to [`tfm_file`].
    ///
    /// Finally we’re ready to actually write the `TFM` information.
    /// Here are some utility routines for this purpose.
    ///
    /// §1133
    ///
    /// [`tfm_file`]: field@crate::output::metrics::Metrics::tfm_file
    pub fn tfm_two(&mut self, mut x: i32) {
        self.tfm_file.write_item((x / 256) as u8);
        self.tfm_file.write_item((x % 256) as u8);
    }

    /// Output four bytes to [`tfm_file`].
    ///
    /// §1133
    ///
    /// [`tfm_file`]: field@crate::output::metrics::Metrics::tfm_file
    pub fn tfm_four(&mut self, mut x: i32) {
        if x >= 0 {
            self.tfm_file.write_item((x / 16777216) as u8);
        } else {
            x += 1073741824;
            x += 1073741824;
            self.tfm_file.write_item((x / 16777216 + 128) as u8);
        };
        x = x % 16777216;
        self.tfm_file.write_item((x / 65536) as u8);
        x = x % 65536;
        self.tfm_file.write_item((x / 256) as u8);
        self.tfm_file.write_item((x % 256) as u8);
    }

    /// Output four quarterwords to [`tfm_file`].
    ///
    /// §1133
    ///
    /// [`tfm_file`]: field@crate::output::metrics::Metrics::tfm_file
    pub fn tfm_qqqq(&mut self, mut x: FourQuarters) {
        self.tfm_file.write_item(x.b0() as u8);
        self.tfm_file.write_item(x.b1() as u8);
        self.tfm_file.write_item(x.b2() as u8);
        self.tfm_file.write_item(x.b3() as u8);
    }
}

/// # Font metric data: the TFM file
///
/// See [`output::metrics`](crate::output::metrics).
impl Mf {
    /// §1098
    pub fn tfm_check(&mut self, mut m: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        if (self.internals.internal[(m - 1) as usize]).abs() >= 134217728 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(1001);
            self.print(self.internals.int_name[(m - 1) as usize] as i32);
            self.print(1002);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = 1003;
            self.put_get_error();
            if self.internals.internal[(m - 1) as usize] > 0 {
                ret = Scaled(134217727);
            } else {
                ret = Scaled(-134217727);
            };
        } else {
            ret = self.internals.internal[(m - 1) as usize];
        };
        ret
    }

    /// Scans a character code value.
    ///
    /// §1103
    pub fn get_code(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        'l40: {
            self.get_x_next();
            self.scan_expression();
            if self.parser.cur_type == KNOWN {
                c = round_unscaled(Scaled(self.parser.cur_exp));
                if c >= 0 {
                    if c < 256 {
                        break 'l40;
                    }
                }
            } else if self.parser.cur_type == STRING_TYPE {
                if self.strings.length(self.parser.cur_exp) == 1 {
                    c = self
                        .strings
                        .str_pool[PoolPointer(
                            self.strings.str_start[self.parser.cur_exp as usize] as i32,
                        )
                        .index()] as i32;
                    break 'l40;
                }
            }
            self.disp_err(Pointer(MEM_MIN), 1009);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 1010;
            self.errors.help_line[0] = 1011;
            self.put_get_flush_error(Scaled(0));
            c = 0;
        };
        ret = c;
        ret
    }

    /// §1104
    pub fn set_tag(&mut self, mut c: i32, mut t: i32, mut r: i32) {
        if self.metrics.char_tag[c as usize] as i32 == NO_TAG {
            self.metrics.char_tag[c as usize] = t as u8;
            self.metrics.char_remainder[c as usize] = r as u16;
            if t == LIG_TAG {
                self.metrics.label_ptr += 1;
                self.metrics.label_loc[self.metrics.label_ptr as usize] = r as i16;
                self.metrics.label_char[(self.metrics.label_ptr - 1) as usize] = c as u8;
            }
        } else {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.print_nl(261);
            self.print(1012);
            if c > 32 && c < 127 {
                self.print(c);
            } else if c == 256 {
                self.print(1013);
            } else {
                self.print(1014);
                self.print_int(c);
            };
            self.print(1015);
            match self.metrics.char_tag[c as usize] as i32 {
                LIG_TAG => {
                    self.print(1016);
                }
                LIST_TAG => {
                    self.print(1017);
                }
                EXT_TAG => {
                    self.print(1006);
                }
                _ => {}
            };
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = 1018;
            self.errors.help_line[0] = 970;
            self.put_get_error();
        };
    }

    /// §1106
    pub fn do_tfm_command(&mut self) {
        let mut c: i32 = 0;
        let mut cc: i32 = 0;
        let mut k: i32 = 0;
        let mut j: i32 = 0;
        match self.scanner.cur_mod {
            CHAR_LIST_CODE => {
                c = self.get_code();
                while self.scanner.cur_cmd == COLON {
                    cc = self.get_code();
                    self.set_tag(c, LIST_TAG, cc);
                    c = cc;
                }
            }
            LIG_TABLE_CODE => {
                'l30: {
                    self.metrics.lk_started = false;
                    'l22_loop: loop {
                        self.get_x_next();
                        if self.scanner.cur_cmd == SKIP_TO && self.metrics.lk_started {
                            c = self.get_code();
                            if self.metrics.nl
                                - self.metrics.skip_table[c as usize] as i32 > 128
                            {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.print_nl(261);
                                self.print(1035);
                                self.errors.help_ptr = 1;
                                self.errors.help_line[0] = 1036;
                                self.error();
                                self.metrics.ll = self.metrics.skip_table[c as usize]
                                    as i32;
                                loop {
                                    self.metrics.lll = self.metrics.skip_byte(self.metrics.ll);
                                    self.metrics.set_skip_byte(self.metrics.ll, STOP_FLAG);
                                    self.metrics.ll -= self.metrics.lll;
                                    if self.metrics.lll == 0 {
                                        break;
                                    }
                                };
                                self.metrics.skip_table[c as usize] = LIG_TABLE_SIZE as u16;
                            }
                            if self.metrics.skip_table[c as usize] as i32
                                == LIG_TABLE_SIZE
                            {
                                self.metrics.set_skip_byte(self.metrics.nl - 1, 0);
                            } else {
                                self.metrics
                                    .set_skip_byte(
                                        self.metrics.nl - 1,
                                        self.metrics.nl - self.metrics.skip_table[c as usize] as i32
                                            - 1,
                                    );
                            };
                            self.metrics.skip_table[c as usize] = (self.metrics.nl - 1)
                                as u16;
                            break 'l30;
                        }
                        if self.scanner.cur_cmd == BCHAR_LABEL {
                            c = 256;
                            self.scanner.cur_cmd = COLON;
                        } else {
                            self.back_input();
                            c = self.get_code();
                        };
                        if self.scanner.cur_cmd == COLON
                            || self.scanner.cur_cmd == DOUBLE_COLON
                        {
                            if self.scanner.cur_cmd == COLON {
                                if c == 256 {
                                    self.metrics.bch_label = self.metrics.nl;
                                } else {
                                    self.set_tag(c, LIG_TAG, self.metrics.nl);
                                };
                            } else if (self.metrics.skip_table[c as usize] as i32)
                                < LIG_TABLE_SIZE
                            {
                                self.metrics.ll = self.metrics.skip_table[c as usize]
                                    as i32;
                                self.metrics.skip_table[c as usize] = LIG_TABLE_SIZE as u16;
                                loop {
                                    self.metrics.lll = self.metrics.skip_byte(self.metrics.ll);
                                    if self.metrics.nl - self.metrics.ll > 128 {
                                        if self.errors.interaction == ERROR_STOP_MODE {}
                                        self.print_nl(261);
                                        self.print(1035);
                                        self.errors.help_ptr = 1;
                                        self.errors.help_line[0] = 1036;
                                        self.error();
                                        self.metrics.ll = self.metrics.ll;
                                        loop {
                                            self.metrics.lll = self.metrics.skip_byte(self.metrics.ll);
                                            self.metrics.set_skip_byte(self.metrics.ll, STOP_FLAG);
                                            self.metrics.ll -= self.metrics.lll;
                                            if self.metrics.lll == 0 {
                                                break;
                                            }
                                        };
                                        continue 'l22_loop;
                                    }
                                    self.metrics
                                        .set_skip_byte(
                                            self.metrics.ll,
                                            self.metrics.nl - self.metrics.ll - 1,
                                        );
                                    self.metrics.ll -= self.metrics.lll;
                                    if self.metrics.lll == 0 {
                                        break;
                                    }
                                };
                            }
                            continue 'l22_loop;
                        }
                        if self.scanner.cur_cmd == LIG_KERN_TOKEN {
                            self.metrics.set_next_char(self.metrics.nl, c);
                            self.metrics.set_skip_byte(self.metrics.nl, 0);
                            if self.scanner.cur_mod < 128 {
                                self.metrics
                                    .set_op_byte(self.metrics.nl, self.scanner.cur_mod);
                                let t0 = self.get_code();
                                self.metrics.set_rem_byte(self.metrics.nl, t0);
                            } else {
                                self.get_x_next();
                                self.scan_expression();
                                if self.parser.cur_type != KNOWN {
                                    self.disp_err(Pointer(MEM_MIN), 1037);
                                    self.errors.help_ptr = 2;
                                    self.errors.help_line[1] = 1038;
                                    self.errors.help_line[0] = 309;
                                    self.put_get_flush_error(Scaled(0));
                                }
                                self.metrics.kern[self.metrics.nk as usize] = Scaled(
                                    self.parser.cur_exp,
                                );
                                k = 0;
                                while self.metrics.kern[k as usize].0 != self.parser.cur_exp
                                {
                                    k += 1;
                                }
                                if k == self.metrics.nk {
                                    if self.metrics.nk == MAX_KERNS {
                                        self.overflow(1034, MAX_KERNS);
                                    }
                                    self.metrics.nk += 1;
                                }
                                self.metrics
                                    .set_op_byte(self.metrics.nl, KERN_FLAG + k / 256);
                                self.metrics.set_rem_byte(self.metrics.nl, k % 256);
                            };
                            self.metrics.lk_started = true;
                        } else {
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.print_nl(261);
                            self.print(1023);
                            self.errors.help_ptr = 1;
                            self.errors.help_line[0] = 1024;
                            self.back_error();
                            self.metrics.set_next_char(self.metrics.nl, 0);
                            self.metrics.set_op_byte(self.metrics.nl, 0);
                            self.metrics.set_rem_byte(self.metrics.nl, 0);
                            self.metrics.set_skip_byte(self.metrics.nl, 129);
                        };
                        if self.metrics.nl == LIG_TABLE_SIZE {
                            self.overflow(1025, LIG_TABLE_SIZE);
                        }
                        self.metrics.nl += 1;
                        if self.scanner.cur_cmd == COMMA {
                            continue 'l22_loop;
                        }
                        if self.metrics.skip_byte(self.metrics.nl - 1) < STOP_FLAG {
                            self.metrics.set_skip_byte(self.metrics.nl - 1, STOP_FLAG);
                        }
                        break 'l22_loop;
                    };
                };
            }
            EXTENSIBLE_CODE => {
                if self.metrics.ne == 256 {
                    self.overflow(1006, 256);
                }
                c = self.get_code();
                self.set_tag(c, EXT_TAG, self.metrics.ne);
                if self.scanner.cur_cmd != COLON {
                    self.missing_err(58);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = 1039;
                    self.back_error();
                }
                let t1 = self.get_code();
                self.metrics.set_ext_top(self.metrics.ne, t1);
                if self.scanner.cur_cmd != COMMA {
                    self.missing_err(44);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = 1039;
                    self.back_error();
                }
                let t2 = self.get_code();
                self.metrics.set_ext_mid(self.metrics.ne, t2);
                if self.scanner.cur_cmd != COMMA {
                    self.missing_err(44);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = 1039;
                    self.back_error();
                }
                let t3 = self.get_code();
                self.metrics.set_ext_bot(self.metrics.ne, t3);
                if self.scanner.cur_cmd != COMMA {
                    self.missing_err(44);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = 1039;
                    self.back_error();
                }
                let t4 = self.get_code();
                self.metrics.set_ext_rep(self.metrics.ne, t4);
                self.metrics.ne += 1;
            }
            HEADER_BYTE_CODE | FONT_DIMEN_CODE => {
                c = self.scanner.cur_mod;
                self.get_x_next();
                self.scan_expression();
                if self.parser.cur_type != KNOWN || self.parser.cur_exp < 32768 {
                    self.disp_err(Pointer(MEM_MIN), 1019);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = 1020;
                    self.errors.help_line[0] = 1021;
                    self.put_get_error();
                } else {
                    j = round_unscaled(Scaled(self.parser.cur_exp));
                    if self.scanner.cur_cmd != COLON {
                        self.missing_err(58);
                        self.errors.help_ptr = 1;
                        self.errors.help_line[0] = 1022;
                        self.back_error();
                    }
                    if c == HEADER_BYTE_CODE {
                        loop {
                            if j > HEADER_SIZE {
                                self.overflow(1007, HEADER_SIZE);
                            }
                            self.metrics.header_byte[(j - 1) as usize] = self.get_code()
                                as i16;
                            j += 1;
                            if self.scanner.cur_cmd != COMMA {
                                break;
                            }
                        };
                    } else {
                        loop {
                            if j > MAX_FONT_DIMEN {
                                self.overflow(1008, MAX_FONT_DIMEN);
                            }
                            while j > self.metrics.np {
                                self.metrics.np += 1;
                                self.metrics.param[(self.metrics.np - 1) as usize] = Scaled(
                                    0,
                                );
                            }
                            self.get_x_next();
                            self.scan_expression();
                            if self.parser.cur_type != KNOWN {
                                self.disp_err(Pointer(MEM_MIN), 1040);
                                self.errors.help_ptr = 1;
                                self.errors.help_line[0] = 309;
                                self.put_get_flush_error(Scaled(0));
                            }
                            self.metrics.param[(j - 1) as usize] = Scaled(
                                self.parser.cur_exp,
                            );
                            j += 1;
                            if self.scanner.cur_cmd != COMMA {
                                break;
                            }
                        };
                    };
                };
            }
            _ => {}
        };
    }

    /// Straight linear insertion is good enough for sorting, since the lists
    /// are usually not terribly long. As we work on the data, the current list
    /// will start at [`link(temp_head)`] and end at `inf_val`; the nodes in this
    /// list will be in increasing order of their [`value`] fields.
    ///
    /// Given such a list, the `sort_in` function takes a value and returns a pointer
    /// to where that value can be found in the list. The value is inserted in
    /// the proper place, if necessary.
    ///
    /// At the time we need to do these operations, most of METAFONT’s work has been
    /// completed, so we will have plenty of memory to play with. The value nodes
    /// that are allocated for sorting will never be returned to free storage.
    ///
    /// §1117
    ///
    /// [`link(temp_head)`]: crate::memory::Memory::link
    /// [`value`]: crate::memory::Memory::value
    pub fn sort_in(&mut self, mut v: Scaled) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        p = Pointer(29999);
        'l40: loop {
            q = self.memory.link(p);
            if v.0 <= self.memory.value(q) {
                break 'l40;
            }
            p = q;
        };
        if v.0 < self.memory.value(q) {
            r = self.get_node(VALUE_NODE_SIZE);
            self.memory.set_value(r, v.0);
            self.memory.set_link(r, q);
            self.memory.set_link(p, r);
        }
        ret = self.memory.link(p);
        ret
    }

    /// Now we come to the interesting part, where we reduce the list if necessary
    /// until it has the required size. The `min_cover` routine is basic to this
    /// process; it computes the minimum number `m` such that the values of the
    /// current sorted list can be covered by `m` intervals of width `d`. It
    /// also sets the global value [`perturbation`] to the smallest value `d'>d`
    /// such that the covering found by this algorithm would be different.
    ///
    /// In particular, `min_cover(0)` returns the number of distinct values in the
    /// current list and sets [`perturbation`] to the minimum distance between
    /// adjacent values.
    ///
    /// §1118
    ///
    /// [`perturbation`]: field@crate::output::metrics::Metrics::perturbation
    pub fn min_cover(&mut self, mut d: Scaled) -> i32 {
        let mut ret: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut l: Scaled = Scaled(0);
        let mut m: i32 = 0;
        m = 0;
        p = self.memory.link(Pointer(29999));
        self.metrics.perturbation = Scaled(2147483647);
        while p != 19 {
            m += 1;
            l = Scaled(self.memory.value(p));
            loop {
                p = self.memory.link(p);
                if self.memory.value(p) > (l + d).0 {
                    break;
                }
            };
            if Scaled(self.memory.value(p)) - l < self.metrics.perturbation {
                self.metrics.perturbation = Scaled(self.memory.value(p)) - l;
            }
        }
        ret = m;
        ret
    }

    /// The smallest `d` such that a given list can be covered with `m` intervals
    /// is determined by the `threshold` routine, which is sort of an inverse
    /// to [`min_cover`]. The idea is to increase the interval size rapidly until
    /// finding the range, then to go sequentially until the exact borderline has
    /// been discovered.
    ///
    /// §1120
    ///
    /// [`min_cover`]: crate::Mf::min_cover
    pub fn threshold(&mut self, mut m: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut d: Scaled = Scaled(0);
        self.metrics.excess = self.min_cover(Scaled(0)) - m;
        if self.metrics.excess <= 0 {
            ret = Scaled(0);
        } else {
            loop {
                d = self.metrics.perturbation;
                if self.min_cover(d + d) <= m {
                    break;
                }
            };
            while self.min_cover(d) > m {
                d = self.metrics.perturbation;
            }
            ret = d;
        };
        ret
    }

    /// The `skimp` procedure reduces the current list to at most `m` entries,
    /// by changing values if necessary. It also sets `info(p):=k` if [`value(p)`]
    /// is the `k`th distinct value on the resulting list, and it sets
    /// [`perturbation`] to the maximum amount by which a [`value`] field has
    /// been changed. The size of the resulting list is returned as the
    /// value of `skimp`.
    ///
    /// §1121
    ///
    /// [`perturbation`]: field@crate::output::metrics::Metrics::perturbation
    /// [`value`]: crate::memory::Memory::value
    /// [`value(p)`]: crate::memory::Memory::value
    pub fn skimp(&mut self, mut m: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut d: Scaled = Scaled(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut l: Scaled = Scaled(0);
        let mut v: Scaled = Scaled(0);
        d = self.threshold(m);
        self.metrics.perturbation = Scaled(0);
        q = Pointer(29999);
        m = 0;
        p = self.memory.link(Pointer(29999));
        while p != 19 {
            m += 1;
            l = Scaled(self.memory.value(p));
            self.memory.set_info(p, Pointer(m));
            if self.memory.value(self.memory.link(p)) <= (l + d).0 {
                loop {
                    p = self.memory.link(p);
                    self.memory.set_info(p, Pointer(m));
                    self.metrics.excess -= 1;
                    if self.metrics.excess == 0 {
                        d = Scaled(0);
                    }
                    if self.memory.value(self.memory.link(p)) > (l + d).0 {
                        break;
                    }
                };
                v = l + (Scaled(self.memory.value(p)) - l) / 2;
                if Scaled(self.memory.value(p)) - v > self.metrics.perturbation {
                    self.metrics.perturbation = Scaled(self.memory.value(p)) - v;
                }
                r = q;
                loop {
                    r = self.memory.link(r);
                    self.memory.set_value(r, v.0);
                    if r == p {
                        break;
                    }
                };
                self.memory.set_link(q, p);
            }
            q = p;
            p = self.memory.link(p);
        }
        ret = m;
        ret
    }

    /// A warning message is issued whenever something is perturbed by
    /// more than 1/16 pt.
    ///
    /// §1123
    pub fn tfm_warning(&mut self, mut m: i32) {
        self.print_nl(1041);
        self.print(self.internals.int_name[(m - 1) as usize] as i32);
        self.print(1042);
        self.print_scaled(self.metrics.perturbation);
        self.print(1043);
    }

    /// Bytes 5–8 of the header are set to the design size, unless the user has
    /// some crazy reason for specifying them differently.
    ///
    /// Error messages are not allowed at the time this procedure is called,
    /// so a warning is printed instead.
    ///
    /// The value of [`max_tfm_dimen`] is calculated so that
    ///
    /// ~~~text
    /// make_scaled(16*max_tfm_dimen,internal[design_size])
    ///  < three_bytes.
    /// ~~~
    ///
    /// §1128
    ///
    /// [`max_tfm_dimen`]: field@crate::output::metrics::Metrics::max_tfm_dimen
    pub fn fix_design_size(&mut self) {
        let mut d: Scaled = Scaled(0);
        d = self.internals.internal[25];
        if d < 65536 || d >= 134217728 {
            if d != 0 {
                self.print_nl(1044);
            }
            d = Scaled(8388608);
            self.internals.internal[25] = d;
        }
        if (self.metrics.header_byte[4] as i32) < 0 {
            if (self.metrics.header_byte[5] as i32) < 0 {
                if (self.metrics.header_byte[6] as i32) < 0 {
                    if (self.metrics.header_byte[7] as i32) < 0 {
                        self.metrics.header_byte[4] = (d / 1048576).0 as i16;
                        self.metrics.header_byte[5] = ((d / 4096).0 % 256) as i16;
                        self.metrics.header_byte[6] = ((d / 16).0 % 256) as i16;
                        self.metrics.header_byte[7] = (d.0 % 16 * 16) as i16;
                    }
                }
            }
        }
        self.metrics.max_tfm_dimen = 16 * self.internals.internal[25] - 1
            - self.internals.internal[25] / 2097152;
        if self.metrics.max_tfm_dimen >= 134217728 {
            self.metrics.max_tfm_dimen = Scaled(134217727);
        }
    }

    /// The `dimen_out` procedure computes a `fix_word` relative to the
    /// design size. If the data was out of range, it is corrected and the
    /// global variable [`tfm_changed`] is increased by one.
    ///
    /// §1129
    ///
    /// [`tfm_changed`]: field@crate::output::metrics::Metrics::tfm_changed
    pub fn dimen_out(&mut self, mut x: Scaled) -> i32 {
        let mut ret: i32 = 0;
        if (x).abs() > self.metrics.max_tfm_dimen {
            self.metrics.tfm_changed += 1;
            if x > 0 {
                x = self.metrics.max_tfm_dimen;
            } else {
                x = -self.metrics.max_tfm_dimen;
            };
        }
        x = self.arith.make_scaled((x * 16).0, self.internals.internal[25].0);
        ret = x.0;
        ret
    }

    /// If the user has not specified any of the first four header bytes,
    /// the `fix_check_sum` procedure replaces them by a “check sum” computed
    /// from the [`tfm_width`] data relative to the design size.
    ///
    /// §1131
    ///
    /// [`tfm_width`]: field@crate::output::metrics::Metrics::tfm_width
    pub fn fix_check_sum(&mut self) {
        let mut k: i32 = 0;
        let mut b1: i32 = 0;
        let mut b2: i32 = 0;
        let mut b3: i32 = 0;
        let mut b4: i32 = 0;
        let mut x: i32 = 0;
        if (self.metrics.header_byte[0] as i32) < 0 {
            if (self.metrics.header_byte[1] as i32) < 0 {
                if (self.metrics.header_byte[2] as i32) < 0 {
                    if (self.metrics.header_byte[3] as i32) < 0 {
                        b1 = self.metrics.bc;
                        b2 = self.metrics.ec;
                        b3 = self.metrics.bc;
                        b4 = self.metrics.ec;
                        self.metrics.tfm_changed = 0;
                        for i0 in self.metrics.bc..=self.metrics.ec {
                            k = i0;
                            if self.metrics.char_exists[k as usize] {
                                x = self
                                    .dimen_out(
                                        Scaled(
                                            self
                                                .memory
                                                .value(Pointer(self.metrics.tfm_width[k as usize].0)),
                                        ),
                                    ) + (k + 4) * 4194304;
                                b1 = (b1 + b1 + x) % 255;
                                b2 = (b2 + b2 + x) % 253;
                                b3 = (b3 + b3 + x) % 251;
                                b4 = (b4 + b4 + x) % 247;
                            }
                        }
                        self.metrics.header_byte[0] = b1 as i16;
                        self.metrics.header_byte[1] = b2 as i16;
                        self.metrics.header_byte[2] = b3 as i16;
                        self.metrics.header_byte[3] = b4 as i16;
                        return;
                    }
                }
            }
        }
        for i1 in 1..=4 {
            k = i1;
            if (self.metrics.header_byte[(k - 1) as usize] as i32) < 0 {
                self.metrics.header_byte[(k - 1) as usize] = 0;
            }
        }
    }
}
