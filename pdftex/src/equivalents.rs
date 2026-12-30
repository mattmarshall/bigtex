//! The table of equivalents: every parameter, register and meaning.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_skip_param`](crate::Tex::print_skip_param): Sometimes we need to convert TeX’s internal code numbers into symbolic form.
//! - [`print_param`](crate::Tex::print_param): We can print the symbolic name of an integer parameter as follows.
//! - [`fix_date_and_time`](crate::Tex::fix_date_and_time): The following procedure, which is called just before TeX initializes its input and output, establishes the initial values of the date and time.
//! - [`begin_diagnostic`](crate::Tex::begin_diagnostic): Prepare to do some tracing.
//! - [`end_diagnostic`](crate::Tex::end_diagnostic): Restore proper conditions after tracing.
//! - [`print_length_param`](crate::Tex::print_length_param): The final region of `eqtb` contains the dimension parameters defined here, and the 256 `\dimen` registers.
//! - [`show_eqtb`](crate::Tex::show_eqtb): Here is a procedure that displays the contents of `eqtb[n]` symbolically.
//!
//! # The table of equivalents
//!
//! Part 17 of the book, §244 to §279.
//!
//! ## §244
//!
//! Now that we have studied the data structures for TeX’s semantic routines,
//! we ought to consider the data structures used by its syntactic routines. In
//! other words, our next concern will be
//! the tables that TeX looks at when it is scanning
//! what the user has written.
//!
//! The biggest and most important such table is called [`eqtb`]. It holds the
//! current “equivalents” of things; i.e., it explains what things mean
//! or what their current values are, for all quantities that are subject to
//! the nesting structure provided by TeX’s grouping mechanism. There are six
//! parts to [`eqtb`]:
//!
//! - 1\) `eqtb[active_base..(hash_base-1)]` holds the current
//! equivalents of single-character control sequences.
//!
//! - 2\) `eqtb[hash_base..(glue_base-1)]` holds the current
//! equivalents of multiletter control sequences.
//!
//! - 3\) `eqtb[glue_base..(local_base-1)]` holds the current
//! equivalents of glue parameters like the current baselineskip.
//!
//! - 4\) `eqtb[local_base..(int_base-1)]` holds the current
//! equivalents of local halfword quantities like the current box registers,
//! the current “catcodes,” the current font, and a pointer to the current
//! paragraph shape.
//!
//! - 5\) `eqtb[int_base..(dimen_base-1)]` holds the current
//! equivalents of fullword integer parameters like the current hyphenation
//! penalty.
//!
//! - 6\) `eqtb[dimen_base..eqtb_size]` holds the current equivalents
//! of fullword dimension parameters like the current hsize or amount of
//! hanging indentation.
//!
//! Note that, for example, the current amount of
//! baselineskip glue is determined by the setting of a particular location
//! in region 3 of [`eqtb`], while the current meaning of the control sequence
//! ‘`\baselineskip`’ (which might have been changed by `\def` or
//! `\let`) appears in region 2.
//!
//! ## §245
//!
//! Each entry in [`eqtb`] is a `memory_word`. Most of these words are of type
//! `two_halves`, and subdivided into three fields:
//!
//! - 1\) The [`eq_level`] (a quarterword) is the level of grouping at
//! which this equivalent was defined. If the level is [`level_zero`], the
//! equivalent has never been defined; [`level_one`] refers to the outer level
//! (outside of all groups), and this level is also used for global
//! definitions that never go away. Higher levels are for equivalents that
//! will disappear at the end of their group.
//!
//! - 2\) The [`eq_type`] (another quarterword) specifies what kind of
//! entry this is. There are many types, since each TeX primitive like
//! `\hbox`, `\def`, etc., has its own special code. The list of
//! command codes above includes all possible settings of the [`eq_type`] field.
//!
//! - 3\) The [`equiv`] (a halfword) is the current equivalent value.
//! This may be a font number, a pointer into [`mem`], or a variety of other
//! things.
//!
//! ## §246
//!
//! Many locations in [`eqtb`] have symbolic names. The purpose of the next
//! paragraphs is to define these names, and to set up the initial values of the
//! equivalents.
//!
//! In the first region we have 256 equivalents for “active characters” that
//! act as control sequences, followed by 256 equivalents for single-character
//! control sequences.
//!
//! Then comes region 2, which corresponds to the hash table that we will
//! define later.  The maximum address in this region is used for a dummy
//! control sequence that is perpetually undefined. There also are several
//! locations for control sequences that are perpetually defined
//! (since they are used in error recovery).
//!
//! ## §247
//!
//! Here is a routine that displays the current meaning of an [`eqtb`] entry
//! in region 1 or 2. (Similar routines for the other regions will appear
//! below.)
//!
//! ## §248
//!
//! Region 3 of [`eqtb`] contains the 256 `\skip` registers, as well as the
//! glue parameters defined here. It is important that the “muskip”
//! parameters have larger numbers than the others.
//!
//! ## §250
//!
//! The symbolic names for glue parameters are put into TeX’s hash table
//! by using the routine called [`primitive`], defined below. Let us enter them
//! now, so that we don’t have to list all those parameter names anywhere else.
//!
//! ## §252
//!
//! All glue parameters and registers are initially ‘`0pt plus0pt minus0pt`’.
//!
//! ## §254
//!
//! Region 4 of [`eqtb`] contains the local quantities defined here. The
//! bulk of this region is taken up by five tables that are indexed by eight-bit
//! characters; these tables are important to both the syntactic and semantic
//! portions of TeX. There are also a bunch of special things like font and
//! token parameters, as well as the tables of `\toks` and `\box`
//! registers.
//!
//! ## §256
//!
//! We initialize most things to null or undefined values. An undefined font
//! is represented by the internal code [`font_base`].
//!
//! However, the character code tables are given initial values based on the
//! conventional interpretation of ASCII code. These initial values should
//! not be changed when TeX is adapted for use with non-English languages;
//! all changes to the initialization conventions should be made in format
//! packages, not in TeX itself, so that global interchange of formats is
//! possible.
//!
//! ## §260
//!
//! Region 5 of [`eqtb`] contains the integer parameters and registers defined
//! here, as well as the [`del_code`] table. The latter table differs from the
//! `cat_code..math_code` tables that precede it, since delimiter codes are
//! fullword integers while the other kinds of codes occupy at most a
//! halfword. This is what makes region 5 different from region 4. We will
//! store the [`eq_level`] information in an auxiliary array of quarterwords
//! that will be defined later.
//!
//! ## §262
//!
//! The integer parameter names must be entered into the hash table.
//!
//! ## §264
//!
//! The integer parameters should really be initialized by a macro package;
//! the following initialization does the minimum to keep TeX from
//! complete failure.
//!
//! ## §270
//!
//! Of course we had better declare a few more global variables, if the previous
//! routines are going to work.
//!
//! ## §277
//!
//! The last two regions of [`eqtb`] have fullword values instead of the
//! three fields [`eq_level`], [`eq_type`], and [`equiv`]. An [`eq_type`] is unnecessary,
//! but TeX needs to store the [`eq_level`] information in another array
//! called [`xeq_level`].
//!
//! ## §279
//!
//! When the debugging routine `search_mem` is looking for pointers having a
//! given value, it is interested only in regions 1 to 3 of [`eqtb`], and in the
//! first part of region 4.
//!
//! [`del_code`]: crate::equivalents::Equivalents::del_code
//! [`eq_level`]: crate::equivalents::Equivalents::eq_level
//! [`eq_type`]: crate::equivalents::Equivalents::eq_type
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`equiv`]: crate::equivalents::Equivalents::equiv
//! [`font_base`]: crate::config::FONT_BASE
//! [`level_one`]: crate::equivalents::LEVEL_ONE
//! [`level_zero`]: crate::equivalents::LEVEL_ZERO
//! [`mem`]: field@crate::memory::Memory::mem
//! [`primitive`]: crate::Tex::primitive
//! [`xeq_level`]: field@crate::equivalents::Equivalents::xeq_level

use crate::Tex;
use crate::system::External;
use crate::strings::StrNumber;
use crate::arith::Scaled;
use crate::print::{Selector, TERM_AND_LOG};
use crate::errors::{SPOTLESS, WARNING_ISSUED};
use crate::memory::Pointer;
use crate::memory::word::{MemoryWord, TwoHalves};
use crate::memory::nodes::Type;
use crate::commands::{ASSIGN_TOKS, CALL, CurCmd, SET_SHAPE};
use crate::fonts::InternalFontNumber;
use pascal_rt::{boxed, take};

pub mod hash;
pub mod groups;
pub mod assign;

/// Glue above displayed math following short lines.
///
/// §248
pub const ABOVE_DISPLAY_SHORT_SKIP_CODE: i32 = 5;

/// Extra glue just above displayed math.
///
/// §248
pub const ABOVE_DISPLAY_SKIP_CODE: i32 = 3;

/// Beginning of region 1, for active character equivalents.
///
/// §246
pub const ACTIVE_BASE: i32 = 1;

/// Demerits for adjacent incompatible lines.
///
/// §260
pub const ADJ_DEMERITS_CODE: i32 = 16;

/// Desired glue between baselines.
///
/// §248
pub const BASELINE_SKIP_CODE: i32 = 1;

/// Glue below displayed math following short lines.
///
/// §248
pub const BELOW_DISPLAY_SHORT_SKIP_CODE: i32 = 6;

/// Extra glue just below displayed math.
///
/// §248
pub const BELOW_DISPLAY_SKIP_CODE: i32 = 4;

/// Penalty for breaking after a binary operation.
///
/// §260
pub const BIN_OP_PENALTY_CODE: i32 = 9;

/// Table of 256 box registers.
///
/// §254
pub const BOX_BASE: i32 = 627433;

/// Maximum depth of explicit vboxes.
///
/// §271
pub const BOX_MAX_DEPTH_CODE: i32 = 7;

/// Penalty for breaking a page at a broken line.
///
/// §260
pub const BROKEN_PENALTY_CODE: i32 = 8;

/// Table of 256 command codes (the “catcodes”).
///
/// §254
pub const CAT_CODE_BASE: i32 = 627738;

/// Penalties for creating club lines.
///
/// §254
pub const CLUB_PENALTIES_LOC: i32 = 627430;

/// Penalty for creating a club line.
///
/// §260
pub const CLUB_PENALTY_CODE: i32 = 5;

/// 256 user `\count` registers.
///
/// §260
pub const COUNT_BASE: i32 = 629121;

/// Current family.
///
/// §260
pub const CUR_FAM_CODE: i32 = 44;

/// Internal font number outside math mode.
///
/// §254
pub const CUR_FONT_LOC: i32 = 627689;

/// Current day of the month.
///
/// §260
pub const DAY_CODE: i32 = 21;

/// Value of `\hyphenchar` when a font is loaded.
///
/// §260
pub const DEFAULT_HYPHEN_CHAR_CODE: i32 = 46;

/// Value of `\skewchar` when a font is loaded.
///
/// §260
pub const DEFAULT_SKEW_CHAR_CODE: i32 = 47;

/// Ratio for variable-size delimiters.
///
/// §260
pub const DELIMITER_FACTOR_CODE: i32 = 18;

/// Maximum amount uncovered by variable delimiters.
///
/// §271
pub const DELIMITER_SHORTFALL_CODE: i32 = 10;

/// 256 delimiter code mappings.
///
/// §260
pub const DEL_CODE_BASE: i32 = 629377;

/// Beginning of region 6.
///
/// §260
pub const DIMEN_BASE: i32 = 629633;

/// Indentation of line for displayed equation.
///
/// §271
pub const DISPLAY_INDENT_CODE: i32 = 15;

/// Ditto, just before a display.
///
/// §254
pub const DISPLAY_WIDOW_PENALTIES_LOC: i32 = 627432;

/// Ditto, just before a display.
///
/// §260
pub const DISPLAY_WIDOW_PENALTY_CODE: i32 = 7;

/// Length of line for displayed equation.
///
/// §271
pub const DISPLAY_WIDTH_CODE: i32 = 14;

/// Demerits for double hyphen break.
///
/// §260
pub const DOUBLE_HYPHEN_DEMERITS_CODE: i32 = 14;

/// Reduces badnesses on final pass of line-breaking.
///
/// §271
pub const EMERGENCY_STRETCH_CODE: i32 = 20;

/// Character placed at the right end of the buffer.
///
/// §260
pub const END_LINE_CHAR_CODE: i32 = 48;

/// Permanent ‘`\endwrite`’.
///
/// §246
pub const END_WRITE: i32 = 615522;

/// Largest subscript of [`eqtb`].
///
/// §271
///
/// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
pub const EQTB_SIZE: i32 = 629922;

/// Maximum intermediate line pairs shown.
///
/// §260
pub const ERROR_CONTEXT_LINES_CODE: i32 = 54;

/// Points to token list for `\errhelp`.
///
/// §254
pub const ERR_HELP_LOC: i32 = 627167;

/// Escape character for token output.
///
/// §260
pub const ESCAPE_CHAR_CODE: i32 = 45;

/// End of table of e-TeX’s penalties.
///
/// §254
pub const ETEX_PENS: i32 = 627433;

/// Start of table of e-TeX’s penalties.
///
/// §254
pub const ETEX_PEN_BASE: i32 = 627429;

/// Points to token list for `\everycr`.
///
/// §254
pub const EVERY_CR_LOC: i32 = 627166;

/// Points to token list for `\everydisplay`.
///
/// §254
pub const EVERY_DISPLAY_LOC: i32 = 627162;

/// Points to token list for `\everyeof`.
///
/// §254
pub const EVERY_EOF_LOC: i32 = 627172;

/// Points to token list for `\everyhbox`.
///
/// §254
pub const EVERY_HBOX_LOC: i32 = 627163;

/// Points to token list for `\everyjob`.
///
/// §254
pub const EVERY_JOB_LOC: i32 = 627165;

/// Points to token list for `\everymath`.
///
/// §254
pub const EVERY_MATH_LOC: i32 = 627161;

/// Points to token list for `\everypar`.
///
/// §254
pub const EVERY_PAR_LOC: i32 = 627160;

/// Points to token list for `\everyvbox`.
///
/// §254
pub const EVERY_VBOX_LOC: i32 = 627164;

/// Penalty for break after explicit hyphen.
///
/// §260
pub const EX_HYPHEN_PENALTY_CODE: i32 = 4;

/// Demerits for final hyphen break.
///
/// §260
pub const FINAL_HYPHEN_DEMERITS_CODE: i32 = 15;

/// Penalty for insertions held over after a split.
///
/// §260
pub const FLOATING_PENALTY_CODE: i32 = 42;

/// Begins table of 257 permanent font identifiers.
///
/// §246
pub const FONT_ID_BASE: i32 = 617626;

/// For error recovery.
///
/// §246
pub const FROZEN_CONTROL_SEQUENCE: i32 = 615514;

/// Permanent ‘`\cr`’.
///
/// §246
pub const FROZEN_CR: i32 = 615515;

/// Permanent ‘`\notexpanded:`’.
///
/// §246
pub const FROZEN_DONT_EXPAND: i32 = 615523;

/// Second permanent ‘`\endtemplate`’.
///
/// §246
pub const FROZEN_ENDV: i32 = 615520;

/// Permanent ‘`\endgroup`’.
///
/// §246
pub const FROZEN_END_GROUP: i32 = 615516;

/// Permanent ‘`\endtemplate`’.
///
/// §246
pub const FROZEN_END_TEMPLATE: i32 = 615519;

/// Permanent ‘`\fi`’.
///
/// §246
pub const FROZEN_FI: i32 = 615518;

/// Permanent ‘`\nullfont`’; the identifiers of the other fonts follow it, so the table of primitives has to come first.
///
/// §246
pub const FROZEN_NULL_FONT: i32 = 617626;

/// Permanent ‘`\pdfprimitive`’.
///
/// §246
pub const FROZEN_PRIMITIVE: i32 = 615524;

/// Inaccessible but definable.
///
/// §246
pub const FROZEN_PROTECTION: i32 = 615514;

/// Permanent ‘`\relax`’.
///
/// §246
pub const FROZEN_RELAX: i32 = 615521;

/// Permanent ‘`\right`’.
///
/// §246
pub const FROZEN_RIGHT: i32 = 615517;

/// Override `\global` specifications.
///
/// §260
pub const GLOBAL_DEFS_CODE: i32 = 43;

/// Beginning of region 3.
///
/// §246
pub const GLUE_BASE: i32 = 626628;

/// Hanging indentation changes after this many lines.
///
/// §260
pub const HANG_AFTER_CODE: i32 = 41;

/// Amount of hanging indentation.
///
/// §271
pub const HANG_INDENT_CODE: i32 = 17;

/// Beginning of region 2, for the hash table.
///
/// §246
pub const HASH_BASE: i32 = 514;

/// Hboxes exceeding this badness will be shown by [`hpack`].
///
/// §260
///
/// [`hpack`]: crate::Tex::hpack
pub const HBADNESS_CODE: i32 = 26;

/// Tolerance for overfull hbox messages.
///
/// §271
pub const HFUZZ_CODE: i32 = 8;

/// Do not remove insertion nodes from `\box255`.
///
/// §260
pub const HOLDING_INSERTS_CODE: i32 = 53;

/// Line width in horizontal mode.
///
/// §271
pub const HSIZE_CODE: i32 = 3;

/// Penalty for break after discretionary hyphen.
///
/// §260
pub const HYPHEN_PENALTY_CODE: i32 = 3;

/// Amount of horizontal offset when shipping pages out.
///
/// §271
pub const H_OFFSET_CODE: i32 = 18;

/// Ignore some primitive/engine errors.
///
/// §260
pub const IGNORE_PRIMITIVE_ERROR_CODE: i32 = 101;

/// Additional penalties between lines.
///
/// §254
pub const INTER_LINE_PENALTIES_LOC: i32 = 627429;

/// Additional penalty between lines.
///
/// §260
pub const INTER_LINE_PENALTY_CODE: i32 = 13;

/// Beginning of region 5.
///
/// §254
pub const INT_BASE: i32 = 629018;

/// Current hyphenation table.
///
/// §260
pub const LANGUAGE_CODE: i32 = 50;

/// Adjustment for last line of paragraph.
///
/// §260
pub const LAST_LINE_FIT_CODE: i32 = 98;

/// Table of 256 lowercase mappings.
///
/// §254
pub const LC_CODE_BASE: i32 = 627994;

/// Minimum left hyphenation fragment size.
///
/// §260
pub const LEFT_HYPHEN_MIN_CODE: i32 = 51;

/// Glue at left of justified lines.
///
/// §248
pub const LEFT_SKIP_CODE: i32 = 7;

/// Outermost level for defined quantities.
///
/// §245
pub const LEVEL_ONE: i32 = 1;

/// Level for undefined quantities.
///
/// §245
pub const LEVEL_ZERO: i32 = 0;

/// Added to the badness of every line.
///
/// §260
pub const LINE_PENALTY_CODE: i32 = 2;

/// Interline glue if [`baseline_skip`] is infeasible.
///
/// §248
///
/// [`baseline_skip`]: crate::equivalents::Equivalents::baseline_skip
pub const LINE_SKIP_CODE: i32 = 0;

/// Threshold for `line_skip` instead of [`baseline_skip`].
///
/// §271
///
/// [`baseline_skip`]: crate::equivalents::Equivalents::baseline_skip
pub const LINE_SKIP_LIMIT_CODE: i32 = 2;

/// Beginning of region 4.
///
/// §248
pub const LOCAL_BASE: i32 = 627158;

/// Change in number of lines for a paragraph.
///
/// §260
pub const LOOSENESS_CODE: i32 = 19;

/// Magnification ratio.
///
/// §260
pub const MAG_CODE: i32 = 17;

/// Table of 256 math mode mappings.
///
/// §254
pub const MATH_CODE_BASE: i32 = 628762;

/// Table of 48 math font numbers.
///
/// §254
pub const MATH_FONT_BASE: i32 = 627690;

/// Space around math in text.
///
/// §271
pub const MATH_SURROUND_CODE: i32 = 1;

/// Bound on consecutive dead cycles of output.
///
/// §260
pub const MAX_DEAD_CYCLES_CODE: i32 = 40;

/// Maximum depth of boxes on main pages.
///
/// §271
pub const MAX_DEPTH_CODE: i32 = 5;

/// Medium space in math formula.
///
/// §248
pub const MED_MU_SKIP_CODE: i32 = 16;

/// Current month of the year.
///
/// §260
pub const MONTH_CODE: i32 = 22;

/// Table of 256 “muskip” registers.
///
/// §248
pub const MU_SKIP_BASE: i32 = 626902;

/// Character that prints as [`print_ln`].
///
/// §260
///
/// [`print_ln`]: crate::print::Printer::print_ln
pub const NEW_LINE_CHAR_CODE: i32 = 49;

/// Equivalent of `\csname\endcsname`.
///
/// §246
pub const NULL_CS: i32 = 513;

/// Blank space in null delimiters.
///
/// §271
pub const NULL_DELIMITER_SPACE_CODE: i32 = 11;

/// Penalty found at current page break.
///
/// §260
pub const OUTPUT_PENALTY_CODE: i32 = 39;

/// Points to token list for `\output`.
///
/// §254
pub const OUTPUT_ROUTINE_LOC: i32 = 627159;

/// Width of rule that identifies overfull hboxes.
///
/// §271
pub const OVERFULL_RULE_CODE: i32 = 16;

/// Glue on last line of paragraph.
///
/// §248
pub const PAR_FILL_SKIP_CODE: i32 = 14;

/// Indentation of paragraphs.
///
/// §271
pub const PAR_INDENT_CODE: i32 = 0;

/// Specifies paragraph shape.
///
/// §254
pub const PAR_SHAPE_LOC: i32 = 627158;

/// Extra glue just above a paragraph.
///
/// §248
pub const PAR_SKIP_CODE: i32 = 2;

/// Pause after each line is read from a file.
///
/// §260
pub const PAUSING_CODE: i32 = 28;

/// Adjust interword glue?
///
/// §260
pub const PDF_ADJUST_INTERWORD_GLUE_CODE: i32 = 77;

/// Level of spacing adjusting.
///
/// §260
pub const PDF_ADJUST_SPACING_CODE: i32 = 73;

/// Append kern before certain characters?
///
/// §260
pub const PDF_APPEND_KERN_CODE: i32 = 79;

/// Compress level of streams.
///
/// §260
pub const PDF_COMPRESS_LEVEL_CODE: i32 = 56;

/// Digits after the decimal point of numbers.
///
/// §260
pub const PDF_DECIMAL_DIGITS_CODE: i32 = 57;

/// Dest margin in the PDF output.
///
/// §271
pub const PDF_DEST_MARGIN_CODE: i32 = 26;

/// Switch on draftmode if positive.
///
/// §260
pub const PDF_DRAFTMODE_CODE: i32 = 81;

/// §271
pub const PDF_EACH_LINE_DEPTH_CODE: i32 = 31;

/// §271
pub const PDF_EACH_LINE_HEIGHT_CODE: i32 = 30;

/// §271
pub const PDF_FIRST_LINE_HEIGHT_CODE: i32 = 28;

/// If the PDF inclusion should always use a specific PDF page box.
///
/// §260
pub const PDF_FORCE_PAGEBOX_CODE: i32 = 66;

/// §260
pub const PDF_GAMMA_CODE: i32 = 69;

/// Generate ToUnicode for fonts?
///
/// §260
pub const PDF_GEN_TOUNICODE_CODE: i32 = 80;

/// Horigin of the PDF output.
///
/// §271
pub const PDF_H_ORIGIN_CODE: i32 = 21;

/// §271
pub const PDF_IGNORED_DIMEN_CODE: i32 = 32;

/// §260
pub const PDF_IMAGE_APPLY_GAMMA_CODE: i32 = 72;

/// §260
pub const PDF_IMAGE_GAMMA_CODE: i32 = 70;

/// §260
pub const PDF_IMAGE_HICOLOR_CODE: i32 = 71;

/// Default image resolution.
///
/// §260
pub const PDF_IMAGE_RESOLUTION_CODE: i32 = 59;

/// Generate ToUnicode for fonts?
///
/// §260
pub const PDF_INCLUSION_COPY_FONT_CODE: i32 = 82;

/// If the PDF inclusion should treat pdfs newer than [`pdf_minor_version`] as an error.
///
/// §260
///
/// [`pdf_minor_version`]: crate::equivalents::Equivalents::pdf_minor_version
pub const PDF_INCLUSION_ERRORLEVEL_CODE: i32 = 68;

/// Omit generating CreationDate and ModDate.
///
/// §260
pub const PDF_INFO_OMIT_DATE_CODE: i32 = 86;

/// §271
pub const PDF_LAST_LINE_DEPTH_CODE: i32 = 29;

/// Link margin in the PDF output.
///
/// §271
pub const PDF_LINK_MARGIN_CODE: i32 = 25;

/// Integer part of the PDF version produced.
///
/// §260
pub const PDF_MAJOR_VERSION_CODE: i32 = 64;

/// Fractional part of the PDF version produced.
///
/// §260
pub const PDF_MINOR_VERSION_CODE: i32 = 65;

/// Move chars 0..31 to higher area if possible.
///
/// §260
pub const PDF_MOVE_CHARS_CODE: i32 = 58;

/// Activate object streams.
///
/// §260
pub const PDF_OBJCOMPRESSLEVEL_CODE: i32 = 76;

/// Omit CharSet in Font dict.
///
/// §260
pub const PDF_OMIT_CHARSET_CODE: i32 = 88;

/// Omit Info dict.
///
/// §260
pub const PDF_OMIT_INFO_DICT_CODE: i32 = 89;

/// Omit ProcSet in resources dict.
///
/// §260
pub const PDF_OMIT_PROCSET_CODE: i32 = 90;

/// If the PDF inclusion should always use a specific PDF page box.
///
/// §260
pub const PDF_OPTION_ALWAYS_USE_PDFPAGEBOX_CODE: i32 = 62;

/// If the PDF inclusion should treat pdfs newer than [`pdf_minor_version`] as an error.
///
/// §260
///
/// [`pdf_minor_version`]: crate::equivalents::Equivalents::pdf_minor_version
pub const PDF_OPTION_PDF_INCLUSION_ERRORLEVEL_CODE: i32 = 63;

/// Switch on PDF output if positive.
///
/// §260
pub const PDF_OUTPUT_CODE: i32 = 55;

/// Default pagebox to use for PDF inclusion.
///
/// §260
pub const PDF_PAGEBOX_CODE: i32 = 67;

/// Points to token list for `\pdfpagesattr`.
///
/// §254
pub const PDF_PAGES_ATTR_LOC: i32 = 627168;

/// Points to token list for `\pdfpageattr`.
///
/// §254
pub const PDF_PAGE_ATTR_LOC: i32 = 627169;

/// Page height of the PDF output.
///
/// §271
pub const PDF_PAGE_HEIGHT_CODE: i32 = 24;

/// Points to token list for `\pdfpageresources`.
///
/// §254
pub const PDF_PAGE_RESOURCES_LOC: i32 = 627170;

/// Page width of the PDF output.
///
/// §271
pub const PDF_PAGE_WIDTH_CODE: i32 = 23;

/// Points to token list for `\pdfpkmode`.
///
/// §254
pub const PDF_PK_MODE_LOC: i32 = 627171;

/// Default resolution of PK font.
///
/// §260
pub const PDF_PK_RESOLUTION_CODE: i32 = 60;

/// Prepend kern before certain characters?
///
/// §260
pub const PDF_PREPEND_KERN_CODE: i32 = 78;

/// Protrude chars at left/right edge of paragraphs.
///
/// §260
pub const PDF_PROTRUDE_CHARS_CODE: i32 = 74;

/// Use underscore for PTEX prefix.
///
/// §260
pub const PDF_PTEX_USE_UNDERSCORE_CODE: i32 = 91;

/// §271
pub const PDF_PX_DIMEN_CODE: i32 = 33;

/// Suppress /PTEX.\* entries in PDF dictionaries.
///
/// §260
pub const PDF_SUPPRESS_PTEX_INFO_CODE: i32 = 87;

/// Suppress warning about duplicated destinations.
///
/// §260
pub const PDF_SUPPRESS_WARNING_DUP_DEST_CODE: i32 = 83;

/// Suppress warning about duplicated map lines.
///
/// §260
pub const PDF_SUPPRESS_WARNING_DUP_MAP_CODE: i32 = 84;

/// Suppress warning about multiple pdfs with page group.
///
/// §260
pub const PDF_SUPPRESS_WARNING_PAGE_GROUP_CODE: i32 = 85;

/// Thread margin in the PDF output.
///
/// §271
pub const PDF_THREAD_MARGIN_CODE: i32 = 27;

/// Level of font detail in log.
///
/// §260
pub const PDF_TRACING_FONTS_CODE: i32 = 75;

/// Generate unique names for resouces.
///
/// §260
pub const PDF_UNIQUE_RESNAME_CODE: i32 = 61;

/// Vorigin of the PDF output.
///
/// §271
pub const PDF_V_ORIGIN_CODE: i32 = 22;

/// Penalty for breaking just after a displayed formula.
///
/// §260
pub const POST_DISPLAY_PENALTY_CODE: i32 = 12;

/// Badness tolerance before hyphenation.
///
/// §260
pub const PRETOLERANCE_CODE: i32 = 0;

/// Text direction preceding a display.
///
/// §260
pub const PRE_DISPLAY_DIRECTION_CODE: i32 = 97;

/// Penalty for breaking just before a displayed formula.
///
/// §260
pub const PRE_DISPLAY_PENALTY_CODE: i32 = 11;

/// Length of text preceding a display.
///
/// §271
pub const PRE_DISPLAY_SIZE_CODE: i32 = 13;

/// §246
pub const PRIM_EQTB_BASE: i32 = 615525;

/// Maximum number of primitives.
///
/// §246
pub const PRIM_SIZE: i32 = 2100;

/// Penalty for breaking after a relation.
///
/// §260
pub const REL_PENALTY_CODE: i32 = 10;

/// Minimum right hyphenation fragment size.
///
/// §260
pub const RIGHT_HYPHEN_MIN_CODE: i32 = 52;

/// Glue at right of justified lines.
///
/// §248
pub const RIGHT_SKIP_CODE: i32 = 8;

/// Save hyphenation codes for languages.
///
/// §260
pub const SAVING_HYPH_CODES_CODE: i32 = 100;

/// Save items discarded from vlists.
///
/// §260
pub const SAVING_VDISCARDS_CODE: i32 = 99;

/// Table of 256 user-defined `\dimen` registers.
///
/// §271
pub const SCALED_BASE: i32 = 629667;

/// Extra space after subscript or superscript.
///
/// §271
pub const SCRIPT_SPACE_CODE: i32 = 12;

/// Table of 256 spacefactor mappings.
///
/// §254
pub const SF_CODE_BASE: i32 = 628506;

/// Nodes per level in [`show_box`].
///
/// §260
///
/// [`show_box`]: crate::Tex::show_box
pub const SHOW_BOX_BREADTH_CODE: i32 = 24;

/// Maximum level in [`show_box`].
///
/// §260
///
/// [`show_box`]: crate::Tex::show_box
pub const SHOW_BOX_DEPTH_CODE: i32 = 25;

/// Equivalents of one-character control sequences.
///
/// §246
pub const SINGLE_BASE: i32 = 257;

/// Table of 256 “skip” registers.
///
/// §248
pub const SKIP_BASE: i32 = 626646;

/// Glue between words (if not `zero_glue`).
///
/// §248
pub const SPACE_SKIP_CODE: i32 = 12;

/// Maximum depth of boxes on split pages.
///
/// §271
pub const SPLIT_MAX_DEPTH_CODE: i32 = 6;

/// Glue at top of split pages.
///
/// §248
pub const SPLIT_TOP_SKIP_CODE: i32 = 10;

/// Glue between aligned entries.
///
/// §248
pub const TAB_SKIP_CODE: i32 = 11;

/// Thick space in math formula.
///
/// §248
pub const THICK_MU_SKIP_CODE: i32 = 17;

/// Thin space in math formula.
///
/// §248
pub const THIN_MU_SKIP_CODE: i32 = 15;

/// Current time of day.
///
/// §260
pub const TIME_CODE: i32 = 20;

/// Table of 256 token list registers.
///
/// §254
pub const TOKS_BASE: i32 = 627173;

/// Badness tolerance after hyphenation.
///
/// §260
pub const TOLERANCE_CODE: i32 = 1;

/// Glue at top of main pages.
///
/// §248
pub const TOP_SKIP_CODE: i32 = 9;

/// Show assignments.
///
/// §260
pub const TRACING_ASSIGNS_CODE: i32 = 92;

/// Show command codes at `big_switch`.
///
/// §260
pub const TRACING_COMMANDS_CODE: i32 = 36;

/// Show save/restore groups.
///
/// §260
pub const TRACING_GROUPS_CODE: i32 = 93;

/// Show conditionals.
///
/// §260
pub const TRACING_IFS_CODE: i32 = 94;

/// Show characters that aren’t in the font.
///
/// §260
pub const TRACING_LOST_CHARS_CODE: i32 = 35;

/// Show macros as they are being expanded.
///
/// §260
pub const TRACING_MACROS_CODE: i32 = 30;

/// Show incomplete groups and ifs within files.
///
/// §260
pub const TRACING_NESTING_CODE: i32 = 96;

/// Show diagnostic output on terminal.
///
/// §260
pub const TRACING_ONLINE_CODE: i32 = 29;

/// Show boxes when they are shipped out.
///
/// §260
pub const TRACING_OUTPUT_CODE: i32 = 34;

/// Show page-break calculations.
///
/// §260
pub const TRACING_PAGES_CODE: i32 = 33;

/// Show line-break calculations.
///
/// §260
pub const TRACING_PARAGRAPHS_CODE: i32 = 32;

/// Show equivalents when they are restored.
///
/// §260
pub const TRACING_RESTORES_CODE: i32 = 37;

/// Show pseudo file open and close.
///
/// §260
pub const TRACING_SCAN_TOKENS_CODE: i32 = 95;

/// Show memory usage if TeX knows it.
///
/// §260
pub const TRACING_STATS_CODE: i32 = 31;

/// Table of 256 uppercase mappings.
///
/// §254
pub const UC_CODE_BASE: i32 = 628250;

/// Hyphenate words beginning with a capital letter.
///
/// §260
pub const UC_HYPH_CODE: i32 = 38;

/// Dummy location.
///
/// §246
pub const UNDEFINED_CONTROL_SEQUENCE: i32 = 626627;

/// Vboxes exceeding this badness will be shown by `vpack`.
///
/// §260
pub const VBADNESS_CODE: i32 = 27;

/// Tolerance for overfull vbox messages.
///
/// §271
pub const VFUZZ_CODE: i32 = 9;

/// Page height in vertical mode.
///
/// §271
pub const VSIZE_CODE: i32 = 4;

/// Amount of vertical offset when shipping pages out.
///
/// §271
pub const V_OFFSET_CODE: i32 = 19;

/// Penalties for creating widow lines.
///
/// §254
pub const WIDOW_PENALTIES_LOC: i32 = 627431;

/// Penalty for creating a widow line.
///
/// §260
pub const WIDOW_PENALTY_CODE: i32 = 6;

/// Glue after sentences (if not `zero_glue`).
///
/// §248
pub const XSPACE_SKIP_CODE: i32 = 13;

/// Current year of our Lord.
///
/// §260
pub const YEAR_CODE: i32 = 23;

/// The table of equivalents: every parameter, register and meaning.
pub struct Equivalents {
    /// The hash table.
    ///
    /// §280
    pub hash: Box<[TwoHalves]>,
    /// The primitives table.
    ///
    /// §281
    pub prim: Box<[TwoHalves]>,
    /// Allocation pointer for [`prim`].
    ///
    /// §281
    ///
    /// [`prim`]: field@crate::equivalents::Equivalents::prim
    pub prim_used: Pointer,
    /// Allocation pointer for [`hash`].
    ///
    /// §280
    ///
    /// [`hash`]: field@crate::equivalents::Equivalents::hash
    pub hash_used: Pointer,
    /// Are new identifiers legal?
    ///
    /// §280
    pub no_new_control_sequence: bool,
    /// Total number of known identifiers.
    ///
    /// §280
    pub cs_count: i32,
    /// If nonzero, this magnification should be used henceforth.
    ///
    /// §314
    pub mag_set: i32,
    /// §270
    pub old_setting: Selector,
    /// For `print_ignored_err`.
    ///
    /// §270
    pub old_selector_ignored_err: Selector,
    /// Date and time supplied by external system.
    ///
    /// §270
    pub sys_time: i32,
    /// Date and time supplied by external system.
    ///
    /// §270
    pub sys_day: i32,
    /// Date and time supplied by external system.
    ///
    /// §270
    pub sys_month: i32,
    /// Date and time supplied by external system.
    ///
    /// §270
    pub sys_year: i32,
    /// §277
    pub eqtb: Box<[MemoryWord]>,
    /// §277
    pub xeq_level: Box<[u16]>,
}

impl Default for Equivalents {
    fn default() -> Self {
        Equivalents {
            hash: boxed(626113),
            prim: boxed(2101),
            prim_used: Pointer(0),
            hash_used: Pointer(0),
            no_new_control_sequence: false,
            cs_count: 0,
            mag_set: 0,
            old_setting: Selector(0),
            old_selector_ignored_err: Selector(0),
            sys_time: 0,
            sys_day: 0,
            sys_month: 0,
            sys_year: 0,
            eqtb: boxed(629922),
            xeq_level: boxed(905),
        }
    }
}

impl Equivalents {
    /// Level of definition.
    ///
    /// §245
    pub fn eq_level(&self, p: i32) -> i32 {
        self.eqtb[(p - 1) as usize].hh_b1()
    }

    /// Level of definition.
    ///
    /// §245
    pub fn set_eq_level(&mut self, p: i32, v: i32) {
        self.eqtb[(p - 1) as usize].set_hh_b1(v);
    }

    /// Command code for equivalent.
    ///
    /// §245
    pub fn eq_type(&self, p: i32) -> CurCmd {
        CurCmd(self.eqtb[(p - 1) as usize].hh_b0())
    }

    /// Command code for equivalent.
    ///
    /// §245
    pub fn set_eq_type(&mut self, p: i32, v: CurCmd) {
        self.eqtb[(p - 1) as usize].set_hh_b0(v.0);
    }

    /// Equivalent value.
    ///
    /// §245
    pub fn equiv(&self, p: i32) -> i32 {
        self.eqtb[(p - 1) as usize].hh_rh()
    }

    /// Equivalent value.
    ///
    /// §245
    pub fn set_equiv(&mut self, p: i32, v: i32) {
        self.eqtb[(p - 1) as usize].set_hh_rh(v);
    }

    /// [`mem`] location of glue specification.
    ///
    /// §248
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn skip(&self, p: i32) -> i32 {
        self.equiv(SKIP_BASE + p)
    }

    /// [`mem`] location of math glue spec.
    ///
    /// §248
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn mu_skip(&self, p: i32) -> i32 {
        self.equiv(MU_SKIP_BASE + p)
    }

    /// [`mem`] location of glue specification.
    ///
    /// §248
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn glue_par(&self, p: i32) -> i32 {
        self.equiv(GLUE_BASE + p)
    }

    /// [`mem`] location of glue specification.
    ///
    /// §248
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn set_glue_par(&mut self, p: i32, v: i32) {
        self.set_equiv(GLUE_BASE + p, v);
    }

    /// §248
    pub fn baseline_skip(&self) -> i32 {
        self.glue_par(BASELINE_SKIP_CODE)
    }

    /// §248
    pub fn left_skip(&self) -> Pointer {
        Pointer(self.glue_par(LEFT_SKIP_CODE))
    }

    /// §248
    pub fn set_left_skip(&mut self, v: Pointer) {
        self.set_glue_par(LEFT_SKIP_CODE, v.0);
    }

    /// §248
    pub fn right_skip(&self) -> Pointer {
        Pointer(self.glue_par(RIGHT_SKIP_CODE))
    }

    /// §248
    pub fn set_right_skip(&mut self, v: Pointer) {
        self.set_glue_par(RIGHT_SKIP_CODE, v.0);
    }

    /// §248
    pub fn split_top_skip(&self) -> Pointer {
        Pointer(self.glue_par(SPLIT_TOP_SKIP_CODE))
    }

    /// §248
    pub fn set_split_top_skip(&mut self, v: Pointer) {
        self.set_glue_par(SPLIT_TOP_SKIP_CODE, v.0);
    }

    /// §248
    pub fn space_skip(&self) -> Pointer {
        Pointer(self.glue_par(SPACE_SKIP_CODE))
    }

    /// §248
    pub fn xspace_skip(&self) -> i32 {
        self.glue_par(XSPACE_SKIP_CODE)
    }

    /// §254
    pub fn par_shape_ptr(&self) -> Pointer {
        Pointer(self.equiv(PAR_SHAPE_LOC))
    }

    /// §254
    pub fn set_par_shape_ptr(&mut self, v: Pointer) {
        self.set_equiv(PAR_SHAPE_LOC, v.0);
    }

    /// §254
    pub fn output_routine(&self) -> i32 {
        self.equiv(OUTPUT_ROUTINE_LOC)
    }

    /// §254
    pub fn every_par(&self) -> i32 {
        self.equiv(EVERY_PAR_LOC)
    }

    /// §254
    pub fn every_math(&self) -> Pointer {
        Pointer(self.equiv(EVERY_MATH_LOC))
    }

    /// §254
    pub fn every_display(&self) -> i32 {
        self.equiv(EVERY_DISPLAY_LOC)
    }

    /// §254
    pub fn every_hbox(&self) -> i32 {
        self.equiv(EVERY_HBOX_LOC)
    }

    /// §254
    pub fn every_vbox(&self) -> Pointer {
        Pointer(self.equiv(EVERY_VBOX_LOC))
    }

    /// §254
    pub fn every_job(&self) -> i32 {
        self.equiv(EVERY_JOB_LOC)
    }

    /// §254
    pub fn every_cr(&self) -> Pointer {
        Pointer(self.equiv(EVERY_CR_LOC))
    }

    /// §254
    pub fn err_help(&self) -> i32 {
        self.equiv(ERR_HELP_LOC)
    }

    /// §254
    pub fn pdf_pages_attr(&self) -> i32 {
        self.equiv(PDF_PAGES_ATTR_LOC)
    }

    /// §254
    pub fn pdf_page_attr(&self) -> Pointer {
        Pointer(self.equiv(PDF_PAGE_ATTR_LOC))
    }

    /// §254
    pub fn pdf_page_resources(&self) -> i32 {
        self.equiv(PDF_PAGE_RESOURCES_LOC)
    }

    /// §254
    pub fn box_(&self, p: i32) -> Pointer {
        Pointer(self.equiv(BOX_BASE + p))
    }

    /// §254
    pub fn set_box(&mut self, p: i32, v: Pointer) {
        self.set_equiv(BOX_BASE + p, v.0);
    }

    /// §254
    pub fn cur_font(&self) -> InternalFontNumber {
        InternalFontNumber(self.equiv(CUR_FONT_LOC))
    }

    /// §254
    pub fn set_cur_font(&mut self, v: InternalFontNumber) {
        self.set_equiv(CUR_FONT_LOC, v.0);
    }

    /// §254
    pub fn fam_fnt(&self, p: i32) -> InternalFontNumber {
        InternalFontNumber(self.equiv(MATH_FONT_BASE + p))
    }

    /// §254
    pub fn cat_code(&self, p: i32) -> CurCmd {
        CurCmd(self.equiv(CAT_CODE_BASE + p))
    }

    /// §254
    pub fn set_cat_code(&mut self, p: i32, v: CurCmd) {
        self.set_equiv(CAT_CODE_BASE + p, v.0);
    }

    /// §254
    pub fn lc_code(&self, p: i32) -> i32 {
        self.equiv(LC_CODE_BASE + p)
    }

    /// §254
    pub fn set_lc_code(&mut self, p: i32, v: i32) {
        self.set_equiv(LC_CODE_BASE + p, v);
    }

    /// §254
    pub fn set_uc_code(&mut self, p: i32, v: i32) {
        self.set_equiv(UC_CODE_BASE + p, v);
    }

    /// §254
    pub fn sf_code(&self, p: i32) -> i32 {
        self.equiv(SF_CODE_BASE + p)
    }

    /// §254
    pub fn set_sf_code(&mut self, p: i32, v: i32) {
        self.set_equiv(SF_CODE_BASE + p, v);
    }

    /// Note: `math_code(c)` is the true math code plus `min_halfword`.
    ///
    /// §254
    pub fn math_code(&self, p: i32) -> i32 {
        self.equiv(MATH_CODE_BASE + p)
    }

    /// Note: [`math_code(c)`] is the true math code plus `min_halfword`.
    ///
    /// §254
    ///
    /// [`math_code(c)`]: crate::equivalents::Equivalents::math_code
    pub fn set_math_code(&mut self, p: i32, v: i32) {
        self.set_equiv(MATH_CODE_BASE + p, v);
    }

    /// §260
    pub fn del_code(&self, p: i32) -> i32 {
        self.eqtb[(DEL_CODE_BASE + p - 1) as usize].int()
    }

    /// §260
    pub fn set_del_code(&mut self, p: i32, v: i32) {
        self.eqtb[(DEL_CODE_BASE + p - 1) as usize].set_int(v);
    }

    /// §260
    pub fn count(&self, p: i32) -> i32 {
        self.eqtb[(COUNT_BASE + p - 1) as usize].int()
    }

    /// An integer parameter.
    ///
    /// §260
    pub fn int_par(&self, p: i32) -> i32 {
        self.eqtb[(INT_BASE + p - 1) as usize].int()
    }

    /// An integer parameter.
    ///
    /// §260
    pub fn set_int_par(&mut self, p: i32, v: i32) {
        self.eqtb[(INT_BASE + p - 1) as usize].set_int(v);
    }

    /// §260
    pub fn pretolerance(&self) -> i32 {
        self.int_par(PRETOLERANCE_CODE)
    }

    /// §260
    pub fn tolerance(&self) -> i32 {
        self.int_par(TOLERANCE_CODE)
    }

    /// §260
    pub fn set_tolerance(&mut self, v: i32) {
        self.set_int_par(TOLERANCE_CODE, v);
    }

    /// §260
    pub fn line_penalty(&self) -> i32 {
        self.int_par(LINE_PENALTY_CODE)
    }

    /// §260
    pub fn hyphen_penalty(&self) -> i32 {
        self.int_par(HYPHEN_PENALTY_CODE)
    }

    /// §260
    pub fn ex_hyphen_penalty(&self) -> i32 {
        self.int_par(EX_HYPHEN_PENALTY_CODE)
    }

    /// §260
    pub fn club_penalty(&self) -> i32 {
        self.int_par(CLUB_PENALTY_CODE)
    }

    /// §260
    pub fn widow_penalty(&self) -> i32 {
        self.int_par(WIDOW_PENALTY_CODE)
    }

    /// §260
    pub fn display_widow_penalty(&self) -> i32 {
        self.int_par(DISPLAY_WIDOW_PENALTY_CODE)
    }

    /// §260
    pub fn broken_penalty(&self) -> i32 {
        self.int_par(BROKEN_PENALTY_CODE)
    }

    /// §260
    pub fn bin_op_penalty(&self) -> i32 {
        self.int_par(BIN_OP_PENALTY_CODE)
    }

    /// §260
    pub fn rel_penalty(&self) -> i32 {
        self.int_par(REL_PENALTY_CODE)
    }

    /// §260
    pub fn pre_display_penalty(&self) -> i32 {
        self.int_par(PRE_DISPLAY_PENALTY_CODE)
    }

    /// §260
    pub fn post_display_penalty(&self) -> i32 {
        self.int_par(POST_DISPLAY_PENALTY_CODE)
    }

    /// §260
    pub fn inter_line_penalty(&self) -> i32 {
        self.int_par(INTER_LINE_PENALTY_CODE)
    }

    /// §260
    pub fn double_hyphen_demerits(&self) -> i32 {
        self.int_par(DOUBLE_HYPHEN_DEMERITS_CODE)
    }

    /// §260
    pub fn final_hyphen_demerits(&self) -> i32 {
        self.int_par(FINAL_HYPHEN_DEMERITS_CODE)
    }

    /// §260
    pub fn adj_demerits(&self) -> i32 {
        self.int_par(ADJ_DEMERITS_CODE)
    }

    /// §260
    pub fn mag(&self) -> i32 {
        self.int_par(MAG_CODE)
    }

    /// §260
    pub fn set_mag(&mut self, v: i32) {
        self.set_int_par(MAG_CODE, v);
    }

    /// §260
    pub fn delimiter_factor(&self) -> i32 {
        self.int_par(DELIMITER_FACTOR_CODE)
    }

    /// §260
    pub fn looseness(&self) -> i32 {
        self.int_par(LOOSENESS_CODE)
    }

    /// §260
    pub fn time(&self) -> i32 {
        self.int_par(TIME_CODE)
    }

    /// §260
    pub fn set_time(&mut self, v: i32) {
        self.set_int_par(TIME_CODE, v);
    }

    /// §260
    pub fn day(&self) -> i32 {
        self.int_par(DAY_CODE)
    }

    /// §260
    pub fn set_day(&mut self, v: i32) {
        self.set_int_par(DAY_CODE, v);
    }

    /// §260
    pub fn month(&self) -> i32 {
        self.int_par(MONTH_CODE)
    }

    /// §260
    pub fn set_month(&mut self, v: i32) {
        self.set_int_par(MONTH_CODE, v);
    }

    /// §260
    pub fn year(&self) -> i32 {
        self.int_par(YEAR_CODE)
    }

    /// §260
    pub fn set_year(&mut self, v: i32) {
        self.set_int_par(YEAR_CODE, v);
    }

    /// §260
    pub fn show_box_breadth(&self) -> i32 {
        self.int_par(SHOW_BOX_BREADTH_CODE)
    }

    /// §260
    pub fn show_box_depth(&self) -> i32 {
        self.int_par(SHOW_BOX_DEPTH_CODE)
    }

    /// §260
    pub fn hbadness(&self) -> i32 {
        self.int_par(HBADNESS_CODE)
    }

    /// §260
    pub fn vbadness(&self) -> i32 {
        self.int_par(VBADNESS_CODE)
    }

    /// §260
    pub fn set_vbadness(&mut self, v: i32) {
        self.set_int_par(VBADNESS_CODE, v);
    }

    /// §260
    pub fn pausing(&self) -> i32 {
        self.int_par(PAUSING_CODE)
    }

    /// §260
    pub fn tracing_online(&self) -> i32 {
        self.int_par(TRACING_ONLINE_CODE)
    }

    /// §260
    pub fn set_tracing_online(&mut self, v: i32) {
        self.set_int_par(TRACING_ONLINE_CODE, v);
    }

    /// §260
    pub fn tracing_macros(&self) -> i32 {
        self.int_par(TRACING_MACROS_CODE)
    }

    /// §260
    pub fn tracing_stats(&self) -> i32 {
        self.int_par(TRACING_STATS_CODE)
    }

    /// §260
    pub fn set_tracing_stats(&mut self, v: i32) {
        self.set_int_par(TRACING_STATS_CODE, v);
    }

    /// §260
    pub fn tracing_paragraphs(&self) -> i32 {
        self.int_par(TRACING_PARAGRAPHS_CODE)
    }

    /// §260
    pub fn tracing_pages(&self) -> i32 {
        self.int_par(TRACING_PAGES_CODE)
    }

    /// §260
    pub fn tracing_output(&self) -> i32 {
        self.int_par(TRACING_OUTPUT_CODE)
    }

    /// §260
    pub fn tracing_lost_chars(&self) -> i32 {
        self.int_par(TRACING_LOST_CHARS_CODE)
    }

    /// §260
    pub fn tracing_commands(&self) -> i32 {
        self.int_par(TRACING_COMMANDS_CODE)
    }

    /// §260
    pub fn tracing_restores(&self) -> i32 {
        self.int_par(TRACING_RESTORES_CODE)
    }

    /// §260
    pub fn uc_hyph(&self) -> i32 {
        self.int_par(UC_HYPH_CODE)
    }

    /// §260
    pub fn max_dead_cycles(&self) -> i32 {
        self.int_par(MAX_DEAD_CYCLES_CODE)
    }

    /// §260
    pub fn set_max_dead_cycles(&mut self, v: i32) {
        self.set_int_par(MAX_DEAD_CYCLES_CODE, v);
    }

    /// §260
    pub fn hang_after(&self) -> i32 {
        self.int_par(HANG_AFTER_CODE)
    }

    /// §260
    pub fn set_hang_after(&mut self, v: i32) {
        self.set_int_par(HANG_AFTER_CODE, v);
    }

    /// §260
    pub fn floating_penalty(&self) -> i32 {
        self.int_par(FLOATING_PENALTY_CODE)
    }

    /// §260
    pub fn global_defs(&self) -> i32 {
        self.int_par(GLOBAL_DEFS_CODE)
    }

    /// §260
    pub fn cur_fam(&self) -> Type {
        Type(self.int_par(CUR_FAM_CODE))
    }

    /// §260
    pub fn escape_char(&self) -> i32 {
        self.int_par(ESCAPE_CHAR_CODE)
    }

    /// §260
    pub fn set_escape_char(&mut self, v: i32) {
        self.set_int_par(ESCAPE_CHAR_CODE, v);
    }

    /// §260
    pub fn default_hyphen_char(&self) -> i32 {
        self.int_par(DEFAULT_HYPHEN_CHAR_CODE)
    }

    /// §260
    pub fn default_skew_char(&self) -> i32 {
        self.int_par(DEFAULT_SKEW_CHAR_CODE)
    }

    /// §260
    pub fn end_line_char(&self) -> i32 {
        self.int_par(END_LINE_CHAR_CODE)
    }

    /// §260
    pub fn set_end_line_char(&mut self, v: i32) {
        self.set_int_par(END_LINE_CHAR_CODE, v);
    }

    /// §260
    pub fn new_line_char(&self) -> i32 {
        self.int_par(NEW_LINE_CHAR_CODE)
    }

    /// §260
    pub fn set_new_line_char(&mut self, v: i32) {
        self.set_int_par(NEW_LINE_CHAR_CODE, v);
    }

    /// §260
    pub fn language(&self) -> i32 {
        self.int_par(LANGUAGE_CODE)
    }

    /// §260
    pub fn left_hyphen_min(&self) -> i32 {
        self.int_par(LEFT_HYPHEN_MIN_CODE)
    }

    /// §260
    pub fn right_hyphen_min(&self) -> i32 {
        self.int_par(RIGHT_HYPHEN_MIN_CODE)
    }

    /// §260
    pub fn holding_inserts(&self) -> i32 {
        self.int_par(HOLDING_INSERTS_CODE)
    }

    /// §260
    pub fn error_context_lines(&self) -> i32 {
        self.int_par(ERROR_CONTEXT_LINES_CODE)
    }

    /// §260
    pub fn pdf_adjust_spacing(&self) -> i32 {
        self.int_par(PDF_ADJUST_SPACING_CODE)
    }

    /// §260
    pub fn pdf_protrude_chars(&self) -> i32 {
        self.int_par(PDF_PROTRUDE_CHARS_CODE)
    }

    /// §260
    pub fn pdf_tracing_fonts(&self) -> i32 {
        self.int_par(PDF_TRACING_FONTS_CODE)
    }

    /// §260
    pub fn pdf_adjust_interword_glue(&self) -> i32 {
        self.int_par(PDF_ADJUST_INTERWORD_GLUE_CODE)
    }

    /// §260
    pub fn pdf_prepend_kern(&self) -> i32 {
        self.int_par(PDF_PREPEND_KERN_CODE)
    }

    /// §260
    pub fn pdf_append_kern(&self) -> i32 {
        self.int_par(PDF_APPEND_KERN_CODE)
    }

    /// §260
    pub fn pdf_gen_tounicode(&self) -> i32 {
        self.int_par(PDF_GEN_TOUNICODE_CODE)
    }

    /// §260
    pub fn pdf_output(&self) -> i32 {
        self.int_par(PDF_OUTPUT_CODE)
    }

    /// §260
    pub fn set_pdf_output(&mut self, v: i32) {
        self.set_int_par(PDF_OUTPUT_CODE, v);
    }

    /// §260
    pub fn pdf_compress_level(&self) -> i32 {
        self.int_par(PDF_COMPRESS_LEVEL_CODE)
    }

    /// §260
    pub fn set_pdf_compress_level(&mut self, v: i32) {
        self.set_int_par(PDF_COMPRESS_LEVEL_CODE, v);
    }

    /// §260
    pub fn pdf_objcompresslevel(&self) -> i32 {
        self.int_par(PDF_OBJCOMPRESSLEVEL_CODE)
    }

    /// §260
    pub fn set_pdf_objcompresslevel(&mut self, v: i32) {
        self.set_int_par(PDF_OBJCOMPRESSLEVEL_CODE, v);
    }

    /// §260
    pub fn pdf_decimal_digits(&self) -> i32 {
        self.int_par(PDF_DECIMAL_DIGITS_CODE)
    }

    /// §260
    pub fn set_pdf_decimal_digits(&mut self, v: i32) {
        self.set_int_par(PDF_DECIMAL_DIGITS_CODE, v);
    }

    /// §260
    pub fn pdf_move_chars(&self) -> i32 {
        self.int_par(PDF_MOVE_CHARS_CODE)
    }

    /// §260
    pub fn set_pdf_move_chars(&mut self, v: i32) {
        self.set_int_par(PDF_MOVE_CHARS_CODE, v);
    }

    /// §260
    pub fn pdf_image_resolution(&self) -> i32 {
        self.int_par(PDF_IMAGE_RESOLUTION_CODE)
    }

    /// §260
    pub fn set_pdf_image_resolution(&mut self, v: i32) {
        self.set_int_par(PDF_IMAGE_RESOLUTION_CODE, v);
    }

    /// §260
    pub fn pdf_pk_resolution(&self) -> i32 {
        self.int_par(PDF_PK_RESOLUTION_CODE)
    }

    /// §260
    pub fn set_pdf_pk_resolution(&mut self, v: i32) {
        self.set_int_par(PDF_PK_RESOLUTION_CODE, v);
    }

    /// §260
    pub fn pdf_unique_resname(&self) -> i32 {
        self.int_par(PDF_UNIQUE_RESNAME_CODE)
    }

    /// §260
    pub fn pdf_option_always_use_pdfpagebox(&self) -> i32 {
        self.int_par(PDF_OPTION_ALWAYS_USE_PDFPAGEBOX_CODE)
    }

    /// §260
    pub fn set_pdf_option_always_use_pdfpagebox(&mut self, v: i32) {
        self.set_int_par(PDF_OPTION_ALWAYS_USE_PDFPAGEBOX_CODE, v);
    }

    /// §260
    pub fn pdf_option_pdf_inclusion_errorlevel(&self) -> i32 {
        self.int_par(PDF_OPTION_PDF_INCLUSION_ERRORLEVEL_CODE)
    }

    /// §260
    pub fn set_pdf_option_pdf_inclusion_errorlevel(&mut self, v: i32) {
        self.set_int_par(PDF_OPTION_PDF_INCLUSION_ERRORLEVEL_CODE, v);
    }

    /// §260
    pub fn pdf_major_version(&self) -> i32 {
        self.int_par(PDF_MAJOR_VERSION_CODE)
    }

    /// §260
    pub fn set_pdf_major_version(&mut self, v: i32) {
        self.set_int_par(PDF_MAJOR_VERSION_CODE, v);
    }

    /// §260
    pub fn pdf_minor_version(&self) -> i32 {
        self.int_par(PDF_MINOR_VERSION_CODE)
    }

    /// §260
    pub fn set_pdf_minor_version(&mut self, v: i32) {
        self.set_int_par(PDF_MINOR_VERSION_CODE, v);
    }

    /// §260
    pub fn pdf_force_pagebox(&self) -> i32 {
        self.int_par(PDF_FORCE_PAGEBOX_CODE)
    }

    /// §260
    pub fn set_pdf_force_pagebox(&mut self, v: i32) {
        self.set_int_par(PDF_FORCE_PAGEBOX_CODE, v);
    }

    /// §260
    pub fn pdf_pagebox(&self) -> i32 {
        self.int_par(PDF_PAGEBOX_CODE)
    }

    /// §260
    pub fn pdf_inclusion_errorlevel(&self) -> i32 {
        self.int_par(PDF_INCLUSION_ERRORLEVEL_CODE)
    }

    /// §260
    pub fn set_pdf_inclusion_errorlevel(&mut self, v: i32) {
        self.set_int_par(PDF_INCLUSION_ERRORLEVEL_CODE, v);
    }

    /// §260
    pub fn pdf_gamma(&self) -> i32 {
        self.int_par(PDF_GAMMA_CODE)
    }

    /// §260
    pub fn set_pdf_gamma(&mut self, v: i32) {
        self.set_int_par(PDF_GAMMA_CODE, v);
    }

    /// §260
    pub fn pdf_image_gamma(&self) -> i32 {
        self.int_par(PDF_IMAGE_GAMMA_CODE)
    }

    /// §260
    pub fn set_pdf_image_gamma(&mut self, v: i32) {
        self.set_int_par(PDF_IMAGE_GAMMA_CODE, v);
    }

    /// §260
    pub fn pdf_image_hicolor(&self) -> i32 {
        self.int_par(PDF_IMAGE_HICOLOR_CODE)
    }

    /// §260
    pub fn set_pdf_image_hicolor(&mut self, v: i32) {
        self.set_int_par(PDF_IMAGE_HICOLOR_CODE, v);
    }

    /// §260
    pub fn pdf_image_apply_gamma(&self) -> i32 {
        self.int_par(PDF_IMAGE_APPLY_GAMMA_CODE)
    }

    /// §260
    pub fn set_pdf_image_apply_gamma(&mut self, v: i32) {
        self.set_int_par(PDF_IMAGE_APPLY_GAMMA_CODE, v);
    }

    /// §260
    pub fn pdf_draftmode(&self) -> i32 {
        self.int_par(PDF_DRAFTMODE_CODE)
    }

    /// §260
    pub fn set_pdf_draftmode(&mut self, v: i32) {
        self.set_int_par(PDF_DRAFTMODE_CODE, v);
    }

    /// §260
    pub fn pdf_inclusion_copy_font(&self) -> i32 {
        self.int_par(PDF_INCLUSION_COPY_FONT_CODE)
    }

    /// §260
    pub fn pdf_suppress_warning_dup_dest(&self) -> i32 {
        self.int_par(PDF_SUPPRESS_WARNING_DUP_DEST_CODE)
    }

    /// §260
    pub fn pdf_suppress_warning_dup_map(&self) -> i32 {
        self.int_par(PDF_SUPPRESS_WARNING_DUP_MAP_CODE)
    }

    /// §260
    pub fn pdf_suppress_warning_page_group(&self) -> i32 {
        self.int_par(PDF_SUPPRESS_WARNING_PAGE_GROUP_CODE)
    }

    /// §260
    pub fn pdf_info_omit_date(&self) -> i32 {
        self.int_par(PDF_INFO_OMIT_DATE_CODE)
    }

    /// §260
    pub fn pdf_suppress_ptex_info(&self) -> i32 {
        self.int_par(PDF_SUPPRESS_PTEX_INFO_CODE)
    }

    /// §260
    pub fn pdf_omit_charset(&self) -> i32 {
        self.int_par(PDF_OMIT_CHARSET_CODE)
    }

    /// §260
    pub fn pdf_omit_info_dict(&self) -> i32 {
        self.int_par(PDF_OMIT_INFO_DICT_CODE)
    }

    /// §260
    pub fn pdf_omit_procset(&self) -> i32 {
        self.int_par(PDF_OMIT_PROCSET_CODE)
    }

    /// §260
    pub fn pdf_ptex_use_underscore(&self) -> i32 {
        self.int_par(PDF_PTEX_USE_UNDERSCORE_CODE)
    }

    /// §260
    pub fn tracing_assigns(&self) -> i32 {
        self.int_par(TRACING_ASSIGNS_CODE)
    }

    /// §260
    pub fn tracing_groups(&self) -> i32 {
        self.int_par(TRACING_GROUPS_CODE)
    }

    /// §260
    pub fn tracing_ifs(&self) -> i32 {
        self.int_par(TRACING_IFS_CODE)
    }

    /// §260
    pub fn tracing_scan_tokens(&self) -> i32 {
        self.int_par(TRACING_SCAN_TOKENS_CODE)
    }

    /// §260
    pub fn tracing_nesting(&self) -> i32 {
        self.int_par(TRACING_NESTING_CODE)
    }

    /// §260
    pub fn pre_display_direction(&self) -> i32 {
        self.int_par(PRE_DISPLAY_DIRECTION_CODE)
    }

    /// §260
    pub fn last_line_fit(&self) -> i32 {
        self.int_par(LAST_LINE_FIT_CODE)
    }

    /// §260
    pub fn saving_vdiscards(&self) -> i32 {
        self.int_par(SAVING_VDISCARDS_CODE)
    }

    /// §260
    pub fn saving_hyph_codes(&self) -> i32 {
        self.int_par(SAVING_HYPH_CODES_CODE)
    }

    /// §260
    pub fn ignore_primitive_error(&self) -> i32 {
        self.int_par(IGNORE_PRIMITIVE_ERROR_CODE)
    }

    /// §271
    pub fn dimen(&self, p: i32) -> i32 {
        self.eqtb[(SCALED_BASE + p - 1) as usize].int()
    }

    /// A scaled quantity.
    ///
    /// §271
    pub fn dimen_par(&self, p: i32) -> Scaled {
        Scaled(self.eqtb[(DIMEN_BASE + p - 1) as usize].int())
    }

    /// A scaled quantity.
    ///
    /// §271
    pub fn set_dimen_par(&mut self, p: i32, v: Scaled) {
        self.eqtb[(DIMEN_BASE + p - 1) as usize].set_int(v.0);
    }

    /// §271
    pub fn par_indent(&self) -> Scaled {
        self.dimen_par(PAR_INDENT_CODE)
    }

    /// §271
    pub fn math_surround(&self) -> Scaled {
        self.dimen_par(MATH_SURROUND_CODE)
    }

    /// §271
    pub fn line_skip_limit(&self) -> Scaled {
        self.dimen_par(LINE_SKIP_LIMIT_CODE)
    }

    /// §271
    pub fn hsize(&self) -> Scaled {
        self.dimen_par(HSIZE_CODE)
    }

    /// §271
    pub fn vsize(&self) -> Scaled {
        self.dimen_par(VSIZE_CODE)
    }

    /// §271
    pub fn max_depth(&self) -> Scaled {
        self.dimen_par(MAX_DEPTH_CODE)
    }

    /// §271
    pub fn split_max_depth(&self) -> Scaled {
        self.dimen_par(SPLIT_MAX_DEPTH_CODE)
    }

    /// §271
    pub fn box_max_depth(&self) -> Scaled {
        self.dimen_par(BOX_MAX_DEPTH_CODE)
    }

    /// §271
    pub fn hfuzz(&self) -> Scaled {
        self.dimen_par(HFUZZ_CODE)
    }

    /// §271
    pub fn vfuzz(&self) -> Scaled {
        self.dimen_par(VFUZZ_CODE)
    }

    /// §271
    pub fn set_vfuzz(&mut self, v: Scaled) {
        self.set_dimen_par(VFUZZ_CODE, v);
    }

    /// §271
    pub fn delimiter_shortfall(&self) -> Scaled {
        self.dimen_par(DELIMITER_SHORTFALL_CODE)
    }

    /// §271
    pub fn null_delimiter_space(&self) -> Scaled {
        self.dimen_par(NULL_DELIMITER_SPACE_CODE)
    }

    /// §271
    pub fn script_space(&self) -> Scaled {
        self.dimen_par(SCRIPT_SPACE_CODE)
    }

    /// §271
    pub fn pre_display_size(&self) -> Scaled {
        self.dimen_par(PRE_DISPLAY_SIZE_CODE)
    }

    /// §271
    pub fn display_width(&self) -> Scaled {
        self.dimen_par(DISPLAY_WIDTH_CODE)
    }

    /// §271
    pub fn display_indent(&self) -> Scaled {
        self.dimen_par(DISPLAY_INDENT_CODE)
    }

    /// §271
    pub fn overfull_rule(&self) -> Scaled {
        self.dimen_par(OVERFULL_RULE_CODE)
    }

    /// §271
    pub fn set_overfull_rule(&mut self, v: Scaled) {
        self.set_dimen_par(OVERFULL_RULE_CODE, v);
    }

    /// §271
    pub fn hang_indent(&self) -> Scaled {
        self.dimen_par(HANG_INDENT_CODE)
    }

    /// §271
    pub fn h_offset(&self) -> Scaled {
        self.dimen_par(H_OFFSET_CODE)
    }

    /// §271
    pub fn v_offset(&self) -> Scaled {
        self.dimen_par(V_OFFSET_CODE)
    }

    /// §271
    pub fn emergency_stretch(&self) -> Scaled {
        self.dimen_par(EMERGENCY_STRETCH_CODE)
    }

    /// §271
    pub fn pdf_h_origin(&self) -> Scaled {
        self.dimen_par(PDF_H_ORIGIN_CODE)
    }

    /// §271
    pub fn set_pdf_h_origin(&mut self, v: Scaled) {
        self.set_dimen_par(PDF_H_ORIGIN_CODE, v);
    }

    /// §271
    pub fn pdf_v_origin(&self) -> Scaled {
        self.dimen_par(PDF_V_ORIGIN_CODE)
    }

    /// §271
    pub fn set_pdf_v_origin(&mut self, v: Scaled) {
        self.set_dimen_par(PDF_V_ORIGIN_CODE, v);
    }

    /// §271
    pub fn pdf_page_width(&self) -> Scaled {
        self.dimen_par(PDF_PAGE_WIDTH_CODE)
    }

    /// §271
    pub fn pdf_page_height(&self) -> Scaled {
        self.dimen_par(PDF_PAGE_HEIGHT_CODE)
    }

    /// §271
    pub fn pdf_link_margin(&self) -> Scaled {
        self.dimen_par(PDF_LINK_MARGIN_CODE)
    }

    /// §271
    pub fn pdf_dest_margin(&self) -> Scaled {
        self.dimen_par(PDF_DEST_MARGIN_CODE)
    }

    /// §271
    pub fn pdf_thread_margin(&self) -> Scaled {
        self.dimen_par(PDF_THREAD_MARGIN_CODE)
    }

    /// §271
    pub fn pdf_first_line_height(&self) -> i32 {
        self.dimen_par(PDF_FIRST_LINE_HEIGHT_CODE).0
    }

    /// §271
    pub fn set_pdf_first_line_height(&mut self, v: i32) {
        self.set_dimen_par(PDF_FIRST_LINE_HEIGHT_CODE, Scaled(v));
    }

    /// §271
    pub fn pdf_last_line_depth(&self) -> i32 {
        self.dimen_par(PDF_LAST_LINE_DEPTH_CODE).0
    }

    /// §271
    pub fn set_pdf_last_line_depth(&mut self, v: i32) {
        self.set_dimen_par(PDF_LAST_LINE_DEPTH_CODE, Scaled(v));
    }

    /// §271
    pub fn pdf_each_line_height(&self) -> i32 {
        self.dimen_par(PDF_EACH_LINE_HEIGHT_CODE).0
    }

    /// §271
    pub fn set_pdf_each_line_height(&mut self, v: i32) {
        self.set_dimen_par(PDF_EACH_LINE_HEIGHT_CODE, Scaled(v));
    }

    /// §271
    pub fn pdf_each_line_depth(&self) -> i32 {
        self.dimen_par(PDF_EACH_LINE_DEPTH_CODE).0
    }

    /// §271
    pub fn set_pdf_each_line_depth(&mut self, v: i32) {
        self.set_dimen_par(PDF_EACH_LINE_DEPTH_CODE, Scaled(v));
    }

    /// §271
    pub fn pdf_ignored_dimen(&self) -> i32 {
        self.dimen_par(PDF_IGNORED_DIMEN_CODE).0
    }

    /// §271
    pub fn set_pdf_ignored_dimen(&mut self, v: i32) {
        self.set_dimen_par(PDF_IGNORED_DIMEN_CODE, Scaled(v));
    }

    /// §271
    pub fn pdf_px_dimen(&self) -> Scaled {
        self.dimen_par(PDF_PX_DIMEN_CODE)
    }

    /// §271
    pub fn set_pdf_px_dimen(&mut self, v: Scaled) {
        self.set_dimen_par(PDF_PX_DIMEN_CODE, v);
    }
}

/// # The table of equivalents: every parameter, register and meaning
///
/// See [`equivalents`](crate::equivalents).
impl Tex {
    /// Sometimes we need to convert TeX’s internal code numbers into symbolic
    /// form. The `print_skip_param` routine gives the symbolic name of a glue
    /// parameter.
    ///
    /// §249
    pub fn print_skip_param(&mut self, mut n: i32) {
        match n {
            LINE_SKIP_CODE => {
                self.print_esc(StrNumber(388));
            }
            BASELINE_SKIP_CODE => {
                self.print_esc(StrNumber(389));
            }
            PAR_SKIP_CODE => {
                self.print_esc(StrNumber(390));
            }
            ABOVE_DISPLAY_SKIP_CODE => {
                self.print_esc(StrNumber(391));
            }
            BELOW_DISPLAY_SKIP_CODE => {
                self.print_esc(StrNumber(392));
            }
            ABOVE_DISPLAY_SHORT_SKIP_CODE => {
                self.print_esc(StrNumber(393));
            }
            BELOW_DISPLAY_SHORT_SKIP_CODE => {
                self.print_esc(StrNumber(394));
            }
            LEFT_SKIP_CODE => {
                self.print_esc(StrNumber(395));
            }
            RIGHT_SKIP_CODE => {
                self.print_esc(StrNumber(396));
            }
            TOP_SKIP_CODE => {
                self.print_esc(StrNumber(397));
            }
            SPLIT_TOP_SKIP_CODE => {
                self.print_esc(StrNumber(398));
            }
            TAB_SKIP_CODE => {
                self.print_esc(StrNumber(399));
            }
            SPACE_SKIP_CODE => {
                self.print_esc(StrNumber(400));
            }
            XSPACE_SKIP_CODE => {
                self.print_esc(StrNumber(401));
            }
            PAR_FILL_SKIP_CODE => {
                self.print_esc(StrNumber(402));
            }
            THIN_MU_SKIP_CODE => {
                self.print_esc(StrNumber(403));
            }
            MED_MU_SKIP_CODE => {
                self.print_esc(StrNumber(404));
            }
            THICK_MU_SKIP_CODE => {
                self.print_esc(StrNumber(405));
            }
            _ => {
                self.print(406);
            }
        };
    }

    /// We can print the symbolic name of an integer parameter as follows.
    ///
    /// §261
    pub fn print_param(&mut self, mut n: i32) {
        match n {
            PRETOLERANCE_CODE => {
                self.print_esc(StrNumber(435));
            }
            TOLERANCE_CODE => {
                self.print_esc(StrNumber(436));
            }
            LINE_PENALTY_CODE => {
                self.print_esc(StrNumber(437));
            }
            HYPHEN_PENALTY_CODE => {
                self.print_esc(StrNumber(438));
            }
            EX_HYPHEN_PENALTY_CODE => {
                self.print_esc(StrNumber(439));
            }
            CLUB_PENALTY_CODE => {
                self.print_esc(StrNumber(440));
            }
            WIDOW_PENALTY_CODE => {
                self.print_esc(StrNumber(441));
            }
            DISPLAY_WIDOW_PENALTY_CODE => {
                self.print_esc(StrNumber(442));
            }
            BROKEN_PENALTY_CODE => {
                self.print_esc(StrNumber(443));
            }
            BIN_OP_PENALTY_CODE => {
                self.print_esc(StrNumber(444));
            }
            REL_PENALTY_CODE => {
                self.print_esc(StrNumber(445));
            }
            PRE_DISPLAY_PENALTY_CODE => {
                self.print_esc(StrNumber(446));
            }
            POST_DISPLAY_PENALTY_CODE => {
                self.print_esc(StrNumber(447));
            }
            INTER_LINE_PENALTY_CODE => {
                self.print_esc(StrNumber(448));
            }
            DOUBLE_HYPHEN_DEMERITS_CODE => {
                self.print_esc(StrNumber(449));
            }
            FINAL_HYPHEN_DEMERITS_CODE => {
                self.print_esc(StrNumber(450));
            }
            ADJ_DEMERITS_CODE => {
                self.print_esc(StrNumber(451));
            }
            MAG_CODE => {
                self.print_esc(StrNumber(452));
            }
            DELIMITER_FACTOR_CODE => {
                self.print_esc(StrNumber(453));
            }
            LOOSENESS_CODE => {
                self.print_esc(StrNumber(454));
            }
            TIME_CODE => {
                self.print_esc(StrNumber(455));
            }
            DAY_CODE => {
                self.print_esc(StrNumber(456));
            }
            MONTH_CODE => {
                self.print_esc(StrNumber(457));
            }
            YEAR_CODE => {
                self.print_esc(StrNumber(458));
            }
            SHOW_BOX_BREADTH_CODE => {
                self.print_esc(StrNumber(459));
            }
            SHOW_BOX_DEPTH_CODE => {
                self.print_esc(StrNumber(460));
            }
            HBADNESS_CODE => {
                self.print_esc(StrNumber(461));
            }
            VBADNESS_CODE => {
                self.print_esc(StrNumber(462));
            }
            PAUSING_CODE => {
                self.print_esc(StrNumber(463));
            }
            TRACING_ONLINE_CODE => {
                self.print_esc(StrNumber(464));
            }
            TRACING_MACROS_CODE => {
                self.print_esc(StrNumber(465));
            }
            TRACING_STATS_CODE => {
                self.print_esc(StrNumber(466));
            }
            TRACING_PARAGRAPHS_CODE => {
                self.print_esc(StrNumber(467));
            }
            TRACING_PAGES_CODE => {
                self.print_esc(StrNumber(468));
            }
            TRACING_OUTPUT_CODE => {
                self.print_esc(StrNumber(469));
            }
            TRACING_LOST_CHARS_CODE => {
                self.print_esc(StrNumber(470));
            }
            TRACING_COMMANDS_CODE => {
                self.print_esc(StrNumber(471));
            }
            TRACING_RESTORES_CODE => {
                self.print_esc(StrNumber(472));
            }
            UC_HYPH_CODE => {
                self.print_esc(StrNumber(473));
            }
            OUTPUT_PENALTY_CODE => {
                self.print_esc(StrNumber(474));
            }
            MAX_DEAD_CYCLES_CODE => {
                self.print_esc(StrNumber(475));
            }
            HANG_AFTER_CODE => {
                self.print_esc(StrNumber(476));
            }
            FLOATING_PENALTY_CODE => {
                self.print_esc(StrNumber(477));
            }
            GLOBAL_DEFS_CODE => {
                self.print_esc(StrNumber(478));
            }
            CUR_FAM_CODE => {
                self.print_esc(StrNumber(479));
            }
            ESCAPE_CHAR_CODE => {
                self.print_esc(StrNumber(480));
            }
            DEFAULT_HYPHEN_CHAR_CODE => {
                self.print_esc(StrNumber(481));
            }
            DEFAULT_SKEW_CHAR_CODE => {
                self.print_esc(StrNumber(482));
            }
            END_LINE_CHAR_CODE => {
                self.print_esc(StrNumber(483));
            }
            NEW_LINE_CHAR_CODE => {
                self.print_esc(StrNumber(484));
            }
            LANGUAGE_CODE => {
                self.print_esc(StrNumber(485));
            }
            LEFT_HYPHEN_MIN_CODE => {
                self.print_esc(StrNumber(486));
            }
            RIGHT_HYPHEN_MIN_CODE => {
                self.print_esc(StrNumber(487));
            }
            HOLDING_INSERTS_CODE => {
                self.print_esc(StrNumber(488));
            }
            ERROR_CONTEXT_LINES_CODE => {
                self.print_esc(StrNumber(489));
            }
            PDF_OUTPUT_CODE => {
                self.print_esc(StrNumber(490));
            }
            PDF_COMPRESS_LEVEL_CODE => {
                self.print_esc(StrNumber(491));
            }
            PDF_OBJCOMPRESSLEVEL_CODE => {
                self.print_esc(StrNumber(492));
            }
            PDF_DECIMAL_DIGITS_CODE => {
                self.print_esc(StrNumber(493));
            }
            PDF_MOVE_CHARS_CODE => {
                self.print_esc(StrNumber(494));
            }
            PDF_IMAGE_RESOLUTION_CODE => {
                self.print_esc(StrNumber(495));
            }
            PDF_PK_RESOLUTION_CODE => {
                self.print_esc(StrNumber(496));
            }
            PDF_UNIQUE_RESNAME_CODE => {
                self.print_esc(StrNumber(497));
            }
            PDF_OPTION_ALWAYS_USE_PDFPAGEBOX_CODE => {
                self.print_esc(StrNumber(498));
            }
            PDF_OPTION_PDF_INCLUSION_ERRORLEVEL_CODE => {
                self.print_esc(StrNumber(499));
            }
            PDF_MAJOR_VERSION_CODE => {
                self.print_esc(StrNumber(500));
            }
            PDF_MINOR_VERSION_CODE => {
                self.print_esc(StrNumber(501));
            }
            PDF_FORCE_PAGEBOX_CODE => {
                self.print_esc(StrNumber(502));
            }
            PDF_PAGEBOX_CODE => {
                self.print_esc(StrNumber(503));
            }
            PDF_INCLUSION_ERRORLEVEL_CODE => {
                self.print_esc(StrNumber(504));
            }
            PDF_GAMMA_CODE => {
                self.print_esc(StrNumber(505));
            }
            PDF_IMAGE_GAMMA_CODE => {
                self.print_esc(StrNumber(506));
            }
            PDF_IMAGE_HICOLOR_CODE => {
                self.print_esc(StrNumber(507));
            }
            PDF_IMAGE_APPLY_GAMMA_CODE => {
                self.print_esc(StrNumber(508));
            }
            PDF_ADJUST_SPACING_CODE => {
                self.print_esc(StrNumber(509));
            }
            PDF_PROTRUDE_CHARS_CODE => {
                self.print_esc(StrNumber(510));
            }
            PDF_TRACING_FONTS_CODE => {
                self.print_esc(StrNumber(511));
            }
            PDF_ADJUST_INTERWORD_GLUE_CODE => {
                self.print_esc(StrNumber(512));
            }
            PDF_PREPEND_KERN_CODE => {
                self.print_esc(StrNumber(513));
            }
            PDF_APPEND_KERN_CODE => {
                self.print_esc(StrNumber(514));
            }
            PDF_GEN_TOUNICODE_CODE => {
                self.print_esc(StrNumber(515));
            }
            PDF_DRAFTMODE_CODE => {
                self.print_esc(StrNumber(516));
            }
            PDF_INCLUSION_COPY_FONT_CODE => {
                self.print_esc(StrNumber(517));
            }
            PDF_SUPPRESS_WARNING_DUP_DEST_CODE => {
                self.print_esc(StrNumber(518));
            }
            PDF_SUPPRESS_WARNING_DUP_MAP_CODE => {
                self.print_esc(StrNumber(519));
            }
            PDF_SUPPRESS_WARNING_PAGE_GROUP_CODE => {
                self.print_esc(StrNumber(520));
            }
            PDF_INFO_OMIT_DATE_CODE => {
                self.print_esc(StrNumber(521));
            }
            PDF_SUPPRESS_PTEX_INFO_CODE => {
                self.print_esc(StrNumber(522));
            }
            PDF_OMIT_CHARSET_CODE => {
                self.print_esc(StrNumber(523));
            }
            PDF_OMIT_INFO_DICT_CODE => {
                self.print_esc(StrNumber(524));
            }
            PDF_OMIT_PROCSET_CODE => {
                self.print_esc(StrNumber(525));
            }
            PDF_PTEX_USE_UNDERSCORE_CODE => {
                self.print_esc(StrNumber(526));
            }
            TRACING_ASSIGNS_CODE => {
                self.print_esc(StrNumber(1951));
            }
            TRACING_GROUPS_CODE => {
                self.print_esc(StrNumber(1952));
            }
            TRACING_IFS_CODE => {
                self.print_esc(StrNumber(1953));
            }
            TRACING_SCAN_TOKENS_CODE => {
                self.print_esc(StrNumber(1954));
            }
            TRACING_NESTING_CODE => {
                self.print_esc(StrNumber(1955));
            }
            PRE_DISPLAY_DIRECTION_CODE => {
                self.print_esc(StrNumber(1956));
            }
            LAST_LINE_FIT_CODE => {
                self.print_esc(StrNumber(1957));
            }
            SAVING_VDISCARDS_CODE => {
                self.print_esc(StrNumber(1958));
            }
            SAVING_HYPH_CODES_CODE => {
                self.print_esc(StrNumber(1959));
            }
            IGNORE_PRIMITIVE_ERROR_CODE => {
                self.print_esc(StrNumber(1960));
            }
            102 => {
                self.print_esc(StrNumber(1999));
            }
            _ => {
                self.print(527);
            }
        };
    }

    /// The following procedure, which is called just before TeX initializes its
    /// input and output, establishes the initial values of the date and time.
    /// Since standard Pascal cannot provide such information, something special
    /// is needed. The program here simply assumes that suitable values appear in
    /// the global variables [`sys_time`], [`sys_day`], [`sys_month`], and
    /// [`sys_year`] (which are initialized to noon on 4 July 1776,
    /// in case the implementor is careless).
    ///
    /// §265
    ///
    /// [`sys_day`]: field@crate::equivalents::Equivalents::sys_day
    /// [`sys_month`]: field@crate::equivalents::Equivalents::sys_month
    /// [`sys_time`]: field@crate::equivalents::Equivalents::sys_time
    /// [`sys_year`]: field@crate::equivalents::Equivalents::sys_year
    pub fn fix_date_and_time(&mut self) {
        let mut t0 = take(&mut self.equivalents.sys_time);
        let mut t1 = take(&mut self.equivalents.sys_day);
        let mut t2 = take(&mut self.equivalents.sys_month);
        let mut t3 = take(&mut self.equivalents.sys_year);
        let r4 = self.date_and_time(&mut t0, &mut t1, &mut t2, &mut t3);
        self.equivalents.sys_time = t0;
        self.equivalents.sys_day = t1;
        self.equivalents.sys_month = t2;
        self.equivalents.sys_year = t3;
        r4;
        self.equivalents.set_time(self.equivalents.sys_time);
        self.equivalents.set_day(self.equivalents.sys_day);
        self.equivalents.set_month(self.equivalents.sys_month);
        self.equivalents.set_year(self.equivalents.sys_year);
    }

    /// Prepare to do some tracing.
    ///
    /// TeX is occasionally supposed to print diagnostic information that
    /// goes only into the transcript file, unless [`tracing_online`] is positive.
    /// Here are two routines that adjust the destination of print commands:
    ///
    /// §269
    ///
    /// [`tracing_online`]: crate::equivalents::Equivalents::tracing_online
    pub fn begin_diagnostic(&mut self) {
        self.equivalents.old_setting = self.printer.selector;
        if self.equivalents.tracing_online() <= 0
            && self.printer.selector == TERM_AND_LOG
        {
            self.printer.selector = Selector(self.printer.selector.0 - 1);
            if self.errors.history == SPOTLESS {
                self.errors.history = WARNING_ISSUED;
            }
        }
    }

    /// Restore proper conditions after tracing.
    ///
    /// §269
    pub fn end_diagnostic(&mut self, mut blank_line: bool) {
        self.print_nl(StrNumber(347));
        if blank_line {
            self.printer.print_ln();
        }
        self.printer.selector = self.equivalents.old_setting;
    }

    /// The final region of [`eqtb`] contains the dimension parameters defined
    /// here, and the 256 `\dimen` registers.
    ///
    /// §271
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    pub fn print_length_param(&mut self, mut n: i32) {
        match n {
            PAR_INDENT_CODE => {
                self.print_esc(StrNumber(531));
            }
            MATH_SURROUND_CODE => {
                self.print_esc(StrNumber(532));
            }
            LINE_SKIP_LIMIT_CODE => {
                self.print_esc(StrNumber(533));
            }
            HSIZE_CODE => {
                self.print_esc(StrNumber(534));
            }
            VSIZE_CODE => {
                self.print_esc(StrNumber(535));
            }
            MAX_DEPTH_CODE => {
                self.print_esc(StrNumber(536));
            }
            SPLIT_MAX_DEPTH_CODE => {
                self.print_esc(StrNumber(537));
            }
            BOX_MAX_DEPTH_CODE => {
                self.print_esc(StrNumber(538));
            }
            HFUZZ_CODE => {
                self.print_esc(StrNumber(539));
            }
            VFUZZ_CODE => {
                self.print_esc(StrNumber(540));
            }
            DELIMITER_SHORTFALL_CODE => {
                self.print_esc(StrNumber(541));
            }
            NULL_DELIMITER_SPACE_CODE => {
                self.print_esc(StrNumber(542));
            }
            SCRIPT_SPACE_CODE => {
                self.print_esc(StrNumber(543));
            }
            PRE_DISPLAY_SIZE_CODE => {
                self.print_esc(StrNumber(544));
            }
            DISPLAY_WIDTH_CODE => {
                self.print_esc(StrNumber(545));
            }
            DISPLAY_INDENT_CODE => {
                self.print_esc(StrNumber(546));
            }
            OVERFULL_RULE_CODE => {
                self.print_esc(StrNumber(547));
            }
            HANG_INDENT_CODE => {
                self.print_esc(StrNumber(548));
            }
            H_OFFSET_CODE => {
                self.print_esc(StrNumber(549));
            }
            V_OFFSET_CODE => {
                self.print_esc(StrNumber(550));
            }
            EMERGENCY_STRETCH_CODE => {
                self.print_esc(StrNumber(551));
            }
            PDF_H_ORIGIN_CODE => {
                self.print_esc(StrNumber(552));
            }
            PDF_V_ORIGIN_CODE => {
                self.print_esc(StrNumber(553));
            }
            PDF_PAGE_WIDTH_CODE => {
                self.print_esc(StrNumber(554));
            }
            PDF_PAGE_HEIGHT_CODE => {
                self.print_esc(StrNumber(555));
            }
            PDF_LINK_MARGIN_CODE => {
                self.print_esc(StrNumber(556));
            }
            PDF_DEST_MARGIN_CODE => {
                self.print_esc(StrNumber(557));
            }
            PDF_THREAD_MARGIN_CODE => {
                self.print_esc(StrNumber(558));
            }
            PDF_FIRST_LINE_HEIGHT_CODE => {
                self.print_esc(StrNumber(559));
            }
            PDF_LAST_LINE_DEPTH_CODE => {
                self.print_esc(StrNumber(560));
            }
            PDF_EACH_LINE_HEIGHT_CODE => {
                self.print_esc(StrNumber(561));
            }
            PDF_EACH_LINE_DEPTH_CODE => {
                self.print_esc(StrNumber(562));
            }
            PDF_IGNORED_DIMEN_CODE => {
                self.print_esc(StrNumber(563));
            }
            PDF_PX_DIMEN_CODE => {
                self.print_esc(StrNumber(564));
            }
            _ => {
                self.print(565);
            }
        };
    }

    /// Here is a procedure that displays the contents of `eqtb[n]`
    /// symbolically.
    ///
    /// §276
    pub fn show_eqtb(&mut self, mut n: Pointer) {
        if n < ACTIVE_BASE {
            self.print_char(63);
        } else if n < GLUE_BASE {
            self.sprint_cs(n);
            self.print_char(61);
            self.print_cmd_chr(
                self.equivalents.eq_type(n.0),
                self.equivalents.equiv(n.0),
            );
            if self.equivalents.eq_type(n.0) >= CALL {
                self.print_char(58);
                self.show_token_list(
                    self.memory.link(Pointer(self.equivalents.equiv(n.0))).0,
                    0,
                    32,
                );
            }
        } else if n < LOCAL_BASE {
            if n < SKIP_BASE {
                self.print_skip_param((n - GLUE_BASE).0);
                self.print_char(61);
                if n < 626643 {
                    self.print_spec(self.equivalents.equiv(n.0), StrNumber(314));
                } else {
                    self.print_spec(self.equivalents.equiv(n.0), StrNumber(346));
                };
            } else if n < MU_SKIP_BASE {
                self.print_esc(StrNumber(407));
                self.print_int((n - SKIP_BASE).0);
                self.print_char(61);
                self.print_spec(self.equivalents.equiv(n.0), StrNumber(314));
            } else {
                self.print_esc(StrNumber(408));
                self.print_int((n - MU_SKIP_BASE).0);
                self.print_char(61);
                self.print_spec(self.equivalents.equiv(n.0), StrNumber(346));
            };
        } else if n < INT_BASE {
            if n == PAR_SHAPE_LOC || n >= ETEX_PEN_BASE && n < ETEX_PENS {
                self.print_cmd_chr(SET_SHAPE, n.0);
                self.print_char(61);
                if self.equivalents.equiv(n.0) == 0 {
                    self.print_char(48);
                } else if n > PAR_SHAPE_LOC {
                    self.print_int(
                        self.memory.penalty(Pointer(self.equivalents.equiv(n.0))),
                    );
                    self.print_char(32);
                    self.print_int(
                        self.memory.penalty(Pointer(self.equivalents.equiv(n.0) + 1)),
                    );
                    if self.memory.penalty(Pointer(self.equivalents.equiv(n.0))) > 1 {
                        self.print_esc(StrNumber(423));
                    }
                } else {
                    self.print_int(self.memory.info(self.equivalents.par_shape_ptr()));
                };
            } else if n < TOKS_BASE {
                self.print_cmd_chr(ASSIGN_TOKS, n.0);
                self.print_char(61);
                if self.equivalents.equiv(n.0) != 0 {
                    self.show_token_list(
                        self.memory.link(Pointer(self.equivalents.equiv(n.0))).0,
                        0,
                        32,
                    );
                }
            } else if n < BOX_BASE {
                self.print_esc(StrNumber(422));
                self.print_int((n - TOKS_BASE).0);
                self.print_char(61);
                if self.equivalents.equiv(n.0) != 0 {
                    self.show_token_list(
                        self.memory.link(Pointer(self.equivalents.equiv(n.0))).0,
                        0,
                        32,
                    );
                }
            } else if n < CUR_FONT_LOC {
                self.print_esc(StrNumber(424));
                self.print_int((n - BOX_BASE).0);
                self.print_char(61);
                if self.equivalents.equiv(n.0) == 0 {
                    self.print(425);
                } else {
                    self.display.depth_threshold = 0;
                    self.display.breadth_max = 1;
                    self.show_node_list(self.equivalents.equiv(n.0));
                };
            } else if n < CAT_CODE_BASE {
                if n == CUR_FONT_LOC {
                    self.print(426);
                } else if n < 627706 {
                    self.print_esc(StrNumber(427));
                    self.print_int((n - MATH_FONT_BASE).0);
                } else if n < 627722 {
                    self.print_esc(StrNumber(428));
                    self.print_int((n - 627706).0);
                } else {
                    self.print_esc(StrNumber(429));
                    self.print_int((n - 627722).0);
                };
                self.print_char(61);
                self.print_esc(
                    StrNumber(
                        self
                            .equivalents
                            .hash[(FONT_ID_BASE + self.equivalents.equiv(n.0) - 514)
                                as usize]
                            .rh(),
                    ),
                );
            } else if n < MATH_CODE_BASE {
                if n < LC_CODE_BASE {
                    self.print_esc(StrNumber(430));
                    self.print_int((n - CAT_CODE_BASE).0);
                } else if n < UC_CODE_BASE {
                    self.print_esc(StrNumber(431));
                    self.print_int((n - LC_CODE_BASE).0);
                } else if n < SF_CODE_BASE {
                    self.print_esc(StrNumber(432));
                    self.print_int((n - UC_CODE_BASE).0);
                } else {
                    self.print_esc(StrNumber(433));
                    self.print_int((n - SF_CODE_BASE).0);
                };
                self.print_char(61);
                self.print_int(self.equivalents.equiv(n.0));
            } else {
                self.print_esc(StrNumber(434));
                self.print_int((n - MATH_CODE_BASE).0);
                self.print_char(61);
                self.print_int(self.equivalents.equiv(n.0));
            };
        } else if n < DIMEN_BASE {
            if n < COUNT_BASE {
                self.print_param((n - INT_BASE).0);
            } else if n < DEL_CODE_BASE {
                self.print_esc(StrNumber(529));
                self.print_int((n - COUNT_BASE).0);
            } else {
                self.print_esc(StrNumber(530));
                self.print_int((n - DEL_CODE_BASE).0);
            };
            self.print_char(61);
            self.print_int(self.equivalents.eqtb[(n.0 - 1) as usize].int());
        } else if n <= EQTB_SIZE {
            if n < SCALED_BASE {
                self.print_length_param((n - DIMEN_BASE).0);
            } else {
                self.print_esc(StrNumber(566));
                self.print_int((n - SCALED_BASE).0);
            };
            self.print_char(61);
            self.print_scaled(Scaled(self.equivalents.eqtb[(n.0 - 1) as usize].int()));
            self.print(314);
        } else {
            self.print_char(63);
        };
    }
}
