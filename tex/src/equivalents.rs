//! The table of equivalents: every parameter, register and meaning.
//!
//! Methods of [`Tex`]:
//!
//! - [`fix_date_and_time`](crate::Tex::fix_date_and_time): The following procedure, which is called just before TeX initializes its input and output, establishes the initial values of the date and time.
//! - [`show_eqtb`](crate::Tex::show_eqtb): Here is a procedure that displays the contents of `eqtb[n]` symbolically.
//!
//! # The table of equivalents
//!
//! Part 17 of the book, §223 to §258.
//!
//! ## §223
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
//! ## §224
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
//! ## §225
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
//! ## §226
//!
//! Here is a routine that displays the current meaning of an [`eqtb`] entry
//! in region 1 or 2. (Similar routines for the other regions will appear
//! below.)
//!
//! ## §227
//!
//! Region 3 of [`eqtb`] contains the 256 `\skip` registers, as well as the
//! glue parameters defined here. It is important that the “muskip”
//! parameters have larger numbers than the others.
//!
//! ## §229
//!
//! The symbolic names for glue parameters are put into TeX’s hash table
//! by using the routine called [`primitive`], defined below. Let us enter them
//! now, so that we don’t have to list all those parameter names anywhere else.
//!
//! ## §231
//!
//! All glue parameters and registers are initially ‘`0pt plus0pt minus0pt`’.
//!
//! ## §233
//!
//! Region 4 of [`eqtb`] contains the local quantities defined here. The
//! bulk of this region is taken up by five tables that are indexed by eight-bit
//! characters; these tables are important to both the syntactic and semantic
//! portions of TeX. There are also a bunch of special things like font and
//! token parameters, as well as the tables of `\toks` and `\box`
//! registers.
//!
//! ## §235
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
//! ## §239
//!
//! Region 5 of [`eqtb`] contains the integer parameters and registers defined
//! here, as well as the [`del_code`] table. The latter table differs from the
//! `cat_code..math_code` tables that precede it, since delimiter codes are
//! fullword integers while the other kinds of codes occupy at most a
//! halfword. This is what makes region 5 different from region 4. We will
//! store the [`eq_level`] information in an auxiliary array of quarterwords
//! that will be defined later.
//!
//! ## §241
//!
//! The integer parameter names must be entered into the hash table.
//!
//! ## §243
//!
//! The integer parameters should really be initialized by a macro package;
//! the following initialization does the minimum to keep TeX from
//! complete failure.
//!
//! ## §249
//!
//! Of course we had better declare a few more global variables, if the previous
//! routines are going to work.
//!
//! ## §256
//!
//! The last two regions of [`eqtb`] have fullword values instead of the
//! three fields [`eq_level`], [`eq_type`], and [`equiv`]. An [`eq_type`] is unnecessary,
//! but TeX needs to store the [`eq_level`] information in another array
//! called [`xeq_level`].
//!
//! ## §258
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
use crate::strings::{StrNumber, StringPool};
use crate::arith::Scaled;
use crate::print::{Printer, Selector, TERM_AND_LOG};
use crate::errors::{ErrorState, SPOTLESS, WARNING_ISSUED};
use crate::memory::Pointer;
use crate::memory::word::{MemoryWord, TwoHalves};
use crate::memory::nodes::Type;
use crate::commands::{ASSIGN_TOKS, CALL, CurCmd};
use crate::fonts::InternalFontNumber;
use pascal_rt::{boxed, take};

pub mod hash;
pub mod groups;
pub mod assign;

/// Glue above displayed math following short lines.
///
/// §227
pub const ABOVE_DISPLAY_SHORT_SKIP_CODE: i32 = 5;

/// Extra glue just above displayed math.
///
/// §227
pub const ABOVE_DISPLAY_SKIP_CODE: i32 = 3;

/// Beginning of region 1, for active character equivalents.
///
/// §225
pub const ACTIVE_BASE: i32 = 1;

/// Demerits for adjacent incompatible lines.
///
/// §239
pub const ADJ_DEMERITS_CODE: i32 = 16;

/// Desired glue between baselines.
///
/// §227
pub const BASELINE_SKIP_CODE: i32 = 1;

/// Glue below displayed math following short lines.
///
/// §227
pub const BELOW_DISPLAY_SHORT_SKIP_CODE: i32 = 6;

/// Extra glue just below displayed math.
///
/// §227
pub const BELOW_DISPLAY_SKIP_CODE: i32 = 4;

/// Penalty for breaking after a binary operation.
///
/// §239
pub const BIN_OP_PENALTY_CODE: i32 = 9;

/// Table of 256 box registers.
///
/// §233
pub const BOX_BASE: i32 = 625322;

/// Maximum depth of explicit vboxes.
///
/// §250
pub const BOX_MAX_DEPTH_CODE: i32 = 7;

/// Penalty for breaking a page at a broken line.
///
/// §239
pub const BROKEN_PENALTY_CODE: i32 = 8;

/// Table of 256 command codes (the “catcodes”).
///
/// §233
pub const CAT_CODE_BASE: i32 = 625627;

/// Penalty for creating a club line.
///
/// §239
pub const CLUB_PENALTY_CODE: i32 = 5;

/// 256 user `\count` registers.
///
/// §239
pub const COUNT_BASE: i32 = 626962;

/// Current family.
///
/// §239
pub const CUR_FAM_CODE: i32 = 44;

/// Internal font number outside math mode.
///
/// §233
pub const CUR_FONT_LOC: i32 = 625578;

/// Current day of the month.
///
/// §239
pub const DAY_CODE: i32 = 21;

/// Value of `\hyphenchar` when a font is loaded.
///
/// §239
pub const DEFAULT_HYPHEN_CHAR_CODE: i32 = 46;

/// Value of `\skewchar` when a font is loaded.
///
/// §239
pub const DEFAULT_SKEW_CHAR_CODE: i32 = 47;

/// Ratio for variable-size delimiters.
///
/// §239
pub const DELIMITER_FACTOR_CODE: i32 = 18;

/// Maximum amount uncovered by variable delimiters.
///
/// §250
pub const DELIMITER_SHORTFALL_CODE: i32 = 10;

/// 256 delimiter code mappings.
///
/// §239
pub const DEL_CODE_BASE: i32 = 627218;

/// Beginning of region 6.
///
/// §239
pub const DIMEN_BASE: i32 = 627474;

/// Indentation of line for displayed equation.
///
/// §250
pub const DISPLAY_INDENT_CODE: i32 = 15;

/// Ditto, just before a display.
///
/// §239
pub const DISPLAY_WIDOW_PENALTY_CODE: i32 = 7;

/// Length of line for displayed equation.
///
/// §250
pub const DISPLAY_WIDTH_CODE: i32 = 14;

/// Demerits for double hyphen break.
///
/// §239
pub const DOUBLE_HYPHEN_DEMERITS_CODE: i32 = 14;

/// Reduces badnesses on final pass of line-breaking.
///
/// §250
pub const EMERGENCY_STRETCH_CODE: i32 = 20;

/// Character placed at the right end of the buffer.
///
/// §239
pub const END_LINE_CHAR_CODE: i32 = 48;

/// Permanent ‘`\endwrite`’.
///
/// §225
pub const END_WRITE: i32 = 615522;

/// Largest subscript of [`eqtb`].
///
/// §250
///
/// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
pub const EQTB_SIZE: i32 = 627750;

/// Maximum intermediate line pairs shown.
///
/// §239
pub const ERROR_CONTEXT_LINES_CODE: i32 = 54;

/// Points to token list for `\errhelp`.
///
/// §233
pub const ERR_HELP_LOC: i32 = 625065;

/// Escape character for token output.
///
/// §239
pub const ESCAPE_CHAR_CODE: i32 = 45;

/// Points to token list for `\everycr`.
///
/// §233
pub const EVERY_CR_LOC: i32 = 625064;

/// Points to token list for `\everydisplay`.
///
/// §233
pub const EVERY_DISPLAY_LOC: i32 = 625060;

/// Points to token list for `\everyhbox`.
///
/// §233
pub const EVERY_HBOX_LOC: i32 = 625061;

/// Points to token list for `\everyjob`.
///
/// §233
pub const EVERY_JOB_LOC: i32 = 625063;

/// Points to token list for `\everymath`.
///
/// §233
pub const EVERY_MATH_LOC: i32 = 625059;

/// Points to token list for `\everypar`.
///
/// §233
pub const EVERY_PAR_LOC: i32 = 625058;

/// Points to token list for `\everyvbox`.
///
/// §233
pub const EVERY_VBOX_LOC: i32 = 625062;

/// Penalty for break after explicit hyphen.
///
/// §239
pub const EX_HYPHEN_PENALTY_CODE: i32 = 4;

/// Demerits for final hyphen break.
///
/// §239
pub const FINAL_HYPHEN_DEMERITS_CODE: i32 = 15;

/// Penalty for insertions held over after a split.
///
/// §239
pub const FLOATING_PENALTY_CODE: i32 = 42;

/// Begins table of 257 permanent font identifiers.
///
/// §225
pub const FONT_ID_BASE: i32 = 615524;

/// For error recovery.
///
/// §225
pub const FROZEN_CONTROL_SEQUENCE: i32 = 615514;

/// Permanent ‘`\cr`’.
///
/// §225
pub const FROZEN_CR: i32 = 615515;

/// Permanent ‘`\notexpanded:`’.
///
/// §225
pub const FROZEN_DONT_EXPAND: i32 = 615523;

/// Second permanent ‘`\endtemplate`’.
///
/// §225
pub const FROZEN_ENDV: i32 = 615520;

/// Permanent ‘`\endgroup`’.
///
/// §225
pub const FROZEN_END_GROUP: i32 = 615516;

/// Permanent ‘`\endtemplate`’.
///
/// §225
pub const FROZEN_END_TEMPLATE: i32 = 615519;

/// Permanent ‘`\fi`’.
///
/// §225
pub const FROZEN_FI: i32 = 615518;

/// Permanent ‘`\nullfont`’.
///
/// §225
pub const FROZEN_NULL_FONT: i32 = 615524;

/// Inaccessible but definable.
///
/// §225
pub const FROZEN_PROTECTION: i32 = 615514;

/// Permanent ‘`\relax`’.
///
/// §225
pub const FROZEN_RELAX: i32 = 615521;

/// Permanent ‘`\right`’.
///
/// §225
pub const FROZEN_RIGHT: i32 = 615517;

/// Override `\global` specifications.
///
/// §239
pub const GLOBAL_DEFS_CODE: i32 = 43;

/// Beginning of region 3.
///
/// §225
pub const GLUE_BASE: i32 = 624526;

/// Hanging indentation changes after this many lines.
///
/// §239
pub const HANG_AFTER_CODE: i32 = 41;

/// Amount of hanging indentation.
///
/// §250
pub const HANG_INDENT_CODE: i32 = 17;

/// Beginning of region 2, for the hash table.
///
/// §225
pub const HASH_BASE: i32 = 514;

/// Hboxes exceeding this badness will be shown by [`hpack`].
///
/// §239
///
/// [`hpack`]: crate::Tex::hpack
pub const HBADNESS_CODE: i32 = 26;

/// Tolerance for overfull hbox messages.
///
/// §250
pub const HFUZZ_CODE: i32 = 8;

/// Do not remove insertion nodes from `\box255`.
///
/// §239
pub const HOLDING_INSERTS_CODE: i32 = 53;

/// Line width in horizontal mode.
///
/// §250
pub const HSIZE_CODE: i32 = 3;

/// Penalty for break after discretionary hyphen.
///
/// §239
pub const HYPHEN_PENALTY_CODE: i32 = 3;

/// Amount of horizontal offset when shipping pages out.
///
/// §250
pub const H_OFFSET_CODE: i32 = 18;

/// Additional penalty between lines.
///
/// §239
pub const INTER_LINE_PENALTY_CODE: i32 = 13;

/// Beginning of region 5.
///
/// §233
pub const INT_BASE: i32 = 626907;

/// Current hyphenation table.
///
/// §239
pub const LANGUAGE_CODE: i32 = 50;

/// Table of 256 lowercase mappings.
///
/// §233
pub const LC_CODE_BASE: i32 = 625883;

/// Minimum left hyphenation fragment size.
///
/// §239
pub const LEFT_HYPHEN_MIN_CODE: i32 = 51;

/// Glue at left of justified lines.
///
/// §227
pub const LEFT_SKIP_CODE: i32 = 7;

/// Outermost level for defined quantities.
///
/// §224
pub const LEVEL_ONE: i32 = 1;

/// Level for undefined quantities.
///
/// §224
pub const LEVEL_ZERO: i32 = 0;

/// Added to the badness of every line.
///
/// §239
pub const LINE_PENALTY_CODE: i32 = 2;

/// Interline glue if [`baseline_skip`] is infeasible.
///
/// §227
///
/// [`baseline_skip`]: crate::equivalents::Equivalents::baseline_skip
pub const LINE_SKIP_CODE: i32 = 0;

/// Threshold for `line_skip` instead of [`baseline_skip`].
///
/// §250
///
/// [`baseline_skip`]: crate::equivalents::Equivalents::baseline_skip
pub const LINE_SKIP_LIMIT_CODE: i32 = 2;

/// Beginning of region 4.
///
/// §227
pub const LOCAL_BASE: i32 = 625056;

/// Change in number of lines for a paragraph.
///
/// §239
pub const LOOSENESS_CODE: i32 = 19;

/// Magnification ratio.
///
/// §239
pub const MAG_CODE: i32 = 17;

/// Table of 256 math mode mappings.
///
/// §233
pub const MATH_CODE_BASE: i32 = 626651;

/// Table of 48 math font numbers.
///
/// §233
pub const MATH_FONT_BASE: i32 = 625579;

/// Space around math in text.
///
/// §250
pub const MATH_SURROUND_CODE: i32 = 1;

/// Bound on consecutive dead cycles of output.
///
/// §239
pub const MAX_DEAD_CYCLES_CODE: i32 = 40;

/// Maximum depth of boxes on main pages.
///
/// §250
pub const MAX_DEPTH_CODE: i32 = 5;

/// Medium space in math formula.
///
/// §227
pub const MED_MU_SKIP_CODE: i32 = 16;

/// Current month of the year.
///
/// §239
pub const MONTH_CODE: i32 = 22;

/// Table of 256 “muskip” registers.
///
/// §227
pub const MU_SKIP_BASE: i32 = 624800;

/// Character that prints as [`print_ln`].
///
/// §239
///
/// [`print_ln`]: crate::print::Printer::print_ln
pub const NEW_LINE_CHAR_CODE: i32 = 49;

/// Equivalent of `\csname\endcsname`.
///
/// §225
pub const NULL_CS: i32 = 513;

/// Blank space in null delimiters.
///
/// §250
pub const NULL_DELIMITER_SPACE_CODE: i32 = 11;

/// Penalty found at current page break.
///
/// §239
pub const OUTPUT_PENALTY_CODE: i32 = 39;

/// Points to token list for `\output`.
///
/// §233
pub const OUTPUT_ROUTINE_LOC: i32 = 625057;

/// Width of rule that identifies overfull hboxes.
///
/// §250
pub const OVERFULL_RULE_CODE: i32 = 16;

/// Glue on last line of paragraph.
///
/// §227
pub const PAR_FILL_SKIP_CODE: i32 = 14;

/// Indentation of paragraphs.
///
/// §250
pub const PAR_INDENT_CODE: i32 = 0;

/// Specifies paragraph shape.
///
/// §233
pub const PAR_SHAPE_LOC: i32 = 625056;

/// Extra glue just above a paragraph.
///
/// §227
pub const PAR_SKIP_CODE: i32 = 2;

/// Pause after each line is read from a file.
///
/// §239
pub const PAUSING_CODE: i32 = 28;

/// Penalty for breaking just after a displayed formula.
///
/// §239
pub const POST_DISPLAY_PENALTY_CODE: i32 = 12;

/// Badness tolerance before hyphenation.
///
/// §239
pub const PRETOLERANCE_CODE: i32 = 0;

/// Penalty for breaking just before a displayed formula.
///
/// §239
pub const PRE_DISPLAY_PENALTY_CODE: i32 = 11;

/// Length of text preceding a display.
///
/// §250
pub const PRE_DISPLAY_SIZE_CODE: i32 = 13;

/// Penalty for breaking after a relation.
///
/// §239
pub const REL_PENALTY_CODE: i32 = 10;

/// Minimum right hyphenation fragment size.
///
/// §239
pub const RIGHT_HYPHEN_MIN_CODE: i32 = 52;

/// Glue at right of justified lines.
///
/// §227
pub const RIGHT_SKIP_CODE: i32 = 8;

/// Table of 256 user-defined `\dimen` registers.
///
/// §250
pub const SCALED_BASE: i32 = 627495;

/// Extra space after subscript or superscript.
///
/// §250
pub const SCRIPT_SPACE_CODE: i32 = 12;

/// Table of 256 spacefactor mappings.
///
/// §233
pub const SF_CODE_BASE: i32 = 626395;

/// Nodes per level in [`show_box`].
///
/// §239
///
/// [`show_box`]: crate::Tex::show_box
pub const SHOW_BOX_BREADTH_CODE: i32 = 24;

/// Maximum level in [`show_box`].
///
/// §239
///
/// [`show_box`]: crate::Tex::show_box
pub const SHOW_BOX_DEPTH_CODE: i32 = 25;

/// Equivalents of one-character control sequences.
///
/// §225
pub const SINGLE_BASE: i32 = 257;

/// Table of 256 “skip” registers.
///
/// §227
pub const SKIP_BASE: i32 = 624544;

/// Glue between words (if not `zero_glue`).
///
/// §227
pub const SPACE_SKIP_CODE: i32 = 12;

/// Maximum depth of boxes on split pages.
///
/// §250
pub const SPLIT_MAX_DEPTH_CODE: i32 = 6;

/// Glue at top of split pages.
///
/// §227
pub const SPLIT_TOP_SKIP_CODE: i32 = 10;

/// Glue between aligned entries.
///
/// §227
pub const TAB_SKIP_CODE: i32 = 11;

/// Thick space in math formula.
///
/// §227
pub const THICK_MU_SKIP_CODE: i32 = 17;

/// Thin space in math formula.
///
/// §227
pub const THIN_MU_SKIP_CODE: i32 = 15;

/// Current time of day.
///
/// §239
pub const TIME_CODE: i32 = 20;

/// Table of 256 token list registers.
///
/// §233
pub const TOKS_BASE: i32 = 625066;

/// Badness tolerance after hyphenation.
///
/// §239
pub const TOLERANCE_CODE: i32 = 1;

/// Glue at top of main pages.
///
/// §227
pub const TOP_SKIP_CODE: i32 = 9;

/// Show command codes at `big_switch`.
///
/// §239
pub const TRACING_COMMANDS_CODE: i32 = 36;

/// Show characters that aren’t in the font.
///
/// §239
pub const TRACING_LOST_CHARS_CODE: i32 = 35;

/// Show macros as they are being expanded.
///
/// §239
pub const TRACING_MACROS_CODE: i32 = 30;

/// Show diagnostic output on terminal.
///
/// §239
pub const TRACING_ONLINE_CODE: i32 = 29;

/// Show boxes when they are shipped out.
///
/// §239
pub const TRACING_OUTPUT_CODE: i32 = 34;

/// Show page-break calculations.
///
/// §239
pub const TRACING_PAGES_CODE: i32 = 33;

/// Show line-break calculations.
///
/// §239
pub const TRACING_PARAGRAPHS_CODE: i32 = 32;

/// Show equivalents when they are restored.
///
/// §239
pub const TRACING_RESTORES_CODE: i32 = 37;

/// Show memory usage if TeX knows it.
///
/// §239
pub const TRACING_STATS_CODE: i32 = 31;

/// Table of 256 uppercase mappings.
///
/// §233
pub const UC_CODE_BASE: i32 = 626139;

/// Hyphenate words beginning with a capital letter.
///
/// §239
pub const UC_HYPH_CODE: i32 = 38;

/// Dummy location.
///
/// §225
pub const UNDEFINED_CONTROL_SEQUENCE: i32 = 624525;

/// Vboxes exceeding this badness will be shown by `vpack`.
///
/// §239
pub const VBADNESS_CODE: i32 = 27;

/// Tolerance for overfull vbox messages.
///
/// §250
pub const VFUZZ_CODE: i32 = 9;

/// Page height in vertical mode.
///
/// §250
pub const VSIZE_CODE: i32 = 4;

/// Amount of vertical offset when shipping pages out.
///
/// §250
pub const V_OFFSET_CODE: i32 = 19;

/// Penalty for creating a widow line.
///
/// §239
pub const WIDOW_PENALTY_CODE: i32 = 6;

/// Glue after sentences (if not `zero_glue`).
///
/// §227
pub const XSPACE_SKIP_CODE: i32 = 13;

/// Current year of our Lord.
///
/// §239
pub const YEAR_CODE: i32 = 23;

/// The table of equivalents: every parameter, register and meaning.
pub struct Equivalents {
    /// The hash table.
    ///
    /// §259
    pub hash: Box<[TwoHalves]>,
    /// Allocation pointer for [`hash`].
    ///
    /// §259
    ///
    /// [`hash`]: field@crate::equivalents::Equivalents::hash
    pub hash_used: Pointer,
    /// Are new identifiers legal?
    ///
    /// §259
    pub no_new_control_sequence: bool,
    /// Total number of known identifiers.
    ///
    /// §259
    pub cs_count: i32,
    /// If nonzero, this magnification should be used henceforth.
    ///
    /// §289
    pub mag_set: i32,
    /// §249
    pub old_setting: Selector,
    /// Date and time supplied by external system.
    ///
    /// §249
    pub sys_time: i32,
    /// Date and time supplied by external system.
    ///
    /// §249
    pub sys_day: i32,
    /// Date and time supplied by external system.
    ///
    /// §249
    pub sys_month: i32,
    /// Date and time supplied by external system.
    ///
    /// §249
    pub sys_year: i32,
    /// §256
    pub eqtb: Box<[MemoryWord]>,
    /// §256
    pub xeq_level: Box<[u16]>,
}

impl Default for Equivalents {
    fn default() -> Self {
        Equivalents {
            hash: boxed(624011),
            hash_used: Pointer(0),
            no_new_control_sequence: false,
            cs_count: 0,
            mag_set: 0,
            old_setting: Selector(0),
            sys_time: 0,
            sys_day: 0,
            sys_month: 0,
            sys_year: 0,
            eqtb: boxed(627750),
            xeq_level: boxed(844),
        }
    }
}

impl Equivalents {
    /// Level of definition.
    ///
    /// §224
    pub fn eq_level(&self, p: i32) -> i32 {
        self.eqtb[(p - 1) as usize].hh_b1()
    }

    /// Level of definition.
    ///
    /// §224
    pub fn set_eq_level(&mut self, p: i32, v: i32) {
        self.eqtb[(p - 1) as usize].set_hh_b1(v);
    }

    /// Command code for equivalent.
    ///
    /// §224
    pub fn eq_type(&self, p: i32) -> CurCmd {
        CurCmd(self.eqtb[(p - 1) as usize].hh_b0())
    }

    /// Command code for equivalent.
    ///
    /// §224
    pub fn set_eq_type(&mut self, p: i32, v: CurCmd) {
        self.eqtb[(p - 1) as usize].set_hh_b0(v.0);
    }

    /// Equivalent value.
    ///
    /// §224
    pub fn equiv(&self, p: i32) -> i32 {
        self.eqtb[(p - 1) as usize].hh_rh()
    }

    /// Equivalent value.
    ///
    /// §224
    pub fn set_equiv(&mut self, p: i32, v: i32) {
        self.eqtb[(p - 1) as usize].set_hh_rh(v);
    }

    /// [`mem`] location of glue specification.
    ///
    /// §227
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn skip(&self, p: i32) -> i32 {
        self.equiv(SKIP_BASE + p)
    }

    /// [`mem`] location of math glue spec.
    ///
    /// §227
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn mu_skip(&self, p: i32) -> i32 {
        self.equiv(MU_SKIP_BASE + p)
    }

    /// [`mem`] location of glue specification.
    ///
    /// §227
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn glue_par(&self, p: i32) -> i32 {
        self.equiv(GLUE_BASE + p)
    }

    /// [`mem`] location of glue specification.
    ///
    /// §227
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn set_glue_par(&mut self, p: i32, v: i32) {
        self.set_equiv(GLUE_BASE + p, v);
    }

    /// §227
    pub fn baseline_skip(&self) -> i32 {
        self.glue_par(BASELINE_SKIP_CODE)
    }

    /// §227
    pub fn left_skip(&self) -> Pointer {
        Pointer(self.glue_par(LEFT_SKIP_CODE))
    }

    /// §227
    pub fn set_left_skip(&mut self, v: Pointer) {
        self.set_glue_par(LEFT_SKIP_CODE, v.0);
    }

    /// §227
    pub fn right_skip(&self) -> Pointer {
        Pointer(self.glue_par(RIGHT_SKIP_CODE))
    }

    /// §227
    pub fn set_right_skip(&mut self, v: Pointer) {
        self.set_glue_par(RIGHT_SKIP_CODE, v.0);
    }

    /// §227
    pub fn split_top_skip(&self) -> Pointer {
        Pointer(self.glue_par(SPLIT_TOP_SKIP_CODE))
    }

    /// §227
    pub fn set_split_top_skip(&mut self, v: Pointer) {
        self.set_glue_par(SPLIT_TOP_SKIP_CODE, v.0);
    }

    /// §227
    pub fn space_skip(&self) -> Pointer {
        Pointer(self.glue_par(SPACE_SKIP_CODE))
    }

    /// §227
    pub fn xspace_skip(&self) -> i32 {
        self.glue_par(XSPACE_SKIP_CODE)
    }

    /// §233
    pub fn par_shape_ptr(&self) -> Pointer {
        Pointer(self.equiv(PAR_SHAPE_LOC))
    }

    /// §233
    pub fn set_par_shape_ptr(&mut self, v: Pointer) {
        self.set_equiv(PAR_SHAPE_LOC, v.0);
    }

    /// §233
    pub fn output_routine(&self) -> i32 {
        self.equiv(OUTPUT_ROUTINE_LOC)
    }

    /// §233
    pub fn every_par(&self) -> i32 {
        self.equiv(EVERY_PAR_LOC)
    }

    /// §233
    pub fn every_math(&self) -> Pointer {
        Pointer(self.equiv(EVERY_MATH_LOC))
    }

    /// §233
    pub fn every_display(&self) -> i32 {
        self.equiv(EVERY_DISPLAY_LOC)
    }

    /// §233
    pub fn every_hbox(&self) -> i32 {
        self.equiv(EVERY_HBOX_LOC)
    }

    /// §233
    pub fn every_vbox(&self) -> Pointer {
        Pointer(self.equiv(EVERY_VBOX_LOC))
    }

    /// §233
    pub fn every_job(&self) -> i32 {
        self.equiv(EVERY_JOB_LOC)
    }

    /// §233
    pub fn every_cr(&self) -> Pointer {
        Pointer(self.equiv(EVERY_CR_LOC))
    }

    /// §233
    pub fn err_help(&self) -> i32 {
        self.equiv(ERR_HELP_LOC)
    }

    /// §233
    pub fn box_(&self, p: i32) -> Pointer {
        Pointer(self.equiv(BOX_BASE + p))
    }

    /// §233
    pub fn set_box(&mut self, p: i32, v: Pointer) {
        self.set_equiv(BOX_BASE + p, v.0);
    }

    /// §233
    pub fn cur_font(&self) -> InternalFontNumber {
        InternalFontNumber(self.equiv(CUR_FONT_LOC))
    }

    /// §233
    pub fn set_cur_font(&mut self, v: InternalFontNumber) {
        self.set_equiv(CUR_FONT_LOC, v.0);
    }

    /// §233
    pub fn fam_fnt(&self, p: i32) -> InternalFontNumber {
        InternalFontNumber(self.equiv(MATH_FONT_BASE + p))
    }

    /// §233
    pub fn cat_code(&self, p: i32) -> CurCmd {
        CurCmd(self.equiv(CAT_CODE_BASE + p))
    }

    /// §233
    pub fn set_cat_code(&mut self, p: i32, v: CurCmd) {
        self.set_equiv(CAT_CODE_BASE + p, v.0);
    }

    /// §233
    pub fn lc_code(&self, p: i32) -> i32 {
        self.equiv(LC_CODE_BASE + p)
    }

    /// §233
    pub fn set_lc_code(&mut self, p: i32, v: i32) {
        self.set_equiv(LC_CODE_BASE + p, v);
    }

    /// §233
    pub fn set_uc_code(&mut self, p: i32, v: i32) {
        self.set_equiv(UC_CODE_BASE + p, v);
    }

    /// §233
    pub fn sf_code(&self, p: i32) -> i32 {
        self.equiv(SF_CODE_BASE + p)
    }

    /// §233
    pub fn set_sf_code(&mut self, p: i32, v: i32) {
        self.set_equiv(SF_CODE_BASE + p, v);
    }

    /// Note: `math_code(c)` is the true math code plus `min_halfword`.
    ///
    /// §233
    pub fn math_code(&self, p: i32) -> i32 {
        self.equiv(MATH_CODE_BASE + p)
    }

    /// Note: [`math_code(c)`] is the true math code plus `min_halfword`.
    ///
    /// §233
    ///
    /// [`math_code(c)`]: crate::equivalents::Equivalents::math_code
    pub fn set_math_code(&mut self, p: i32, v: i32) {
        self.set_equiv(MATH_CODE_BASE + p, v);
    }

    /// §239
    pub fn del_code(&self, p: i32) -> i32 {
        self.eqtb[(DEL_CODE_BASE + p - 1) as usize].int()
    }

    /// §239
    pub fn set_del_code(&mut self, p: i32, v: i32) {
        self.eqtb[(DEL_CODE_BASE + p - 1) as usize].set_int(v);
    }

    /// §239
    pub fn count(&self, p: i32) -> i32 {
        self.eqtb[(COUNT_BASE + p - 1) as usize].int()
    }

    /// An integer parameter.
    ///
    /// §239
    pub fn int_par(&self, p: i32) -> i32 {
        self.eqtb[(INT_BASE + p - 1) as usize].int()
    }

    /// An integer parameter.
    ///
    /// §239
    pub fn set_int_par(&mut self, p: i32, v: i32) {
        self.eqtb[(INT_BASE + p - 1) as usize].set_int(v);
    }

    /// §239
    pub fn pretolerance(&self) -> i32 {
        self.int_par(PRETOLERANCE_CODE)
    }

    /// §239
    pub fn tolerance(&self) -> i32 {
        self.int_par(TOLERANCE_CODE)
    }

    /// §239
    pub fn set_tolerance(&mut self, v: i32) {
        self.set_int_par(TOLERANCE_CODE, v);
    }

    /// §239
    pub fn line_penalty(&self) -> i32 {
        self.int_par(LINE_PENALTY_CODE)
    }

    /// §239
    pub fn hyphen_penalty(&self) -> i32 {
        self.int_par(HYPHEN_PENALTY_CODE)
    }

    /// §239
    pub fn ex_hyphen_penalty(&self) -> i32 {
        self.int_par(EX_HYPHEN_PENALTY_CODE)
    }

    /// §239
    pub fn club_penalty(&self) -> i32 {
        self.int_par(CLUB_PENALTY_CODE)
    }

    /// §239
    pub fn widow_penalty(&self) -> i32 {
        self.int_par(WIDOW_PENALTY_CODE)
    }

    /// §239
    pub fn display_widow_penalty(&self) -> i32 {
        self.int_par(DISPLAY_WIDOW_PENALTY_CODE)
    }

    /// §239
    pub fn broken_penalty(&self) -> i32 {
        self.int_par(BROKEN_PENALTY_CODE)
    }

    /// §239
    pub fn bin_op_penalty(&self) -> i32 {
        self.int_par(BIN_OP_PENALTY_CODE)
    }

    /// §239
    pub fn rel_penalty(&self) -> i32 {
        self.int_par(REL_PENALTY_CODE)
    }

    /// §239
    pub fn pre_display_penalty(&self) -> i32 {
        self.int_par(PRE_DISPLAY_PENALTY_CODE)
    }

    /// §239
    pub fn post_display_penalty(&self) -> i32 {
        self.int_par(POST_DISPLAY_PENALTY_CODE)
    }

    /// §239
    pub fn inter_line_penalty(&self) -> i32 {
        self.int_par(INTER_LINE_PENALTY_CODE)
    }

    /// §239
    pub fn double_hyphen_demerits(&self) -> i32 {
        self.int_par(DOUBLE_HYPHEN_DEMERITS_CODE)
    }

    /// §239
    pub fn final_hyphen_demerits(&self) -> i32 {
        self.int_par(FINAL_HYPHEN_DEMERITS_CODE)
    }

    /// §239
    pub fn adj_demerits(&self) -> i32 {
        self.int_par(ADJ_DEMERITS_CODE)
    }

    /// §239
    pub fn mag(&self) -> i32 {
        self.int_par(MAG_CODE)
    }

    /// §239
    pub fn set_mag(&mut self, v: i32) {
        self.set_int_par(MAG_CODE, v);
    }

    /// §239
    pub fn delimiter_factor(&self) -> i32 {
        self.int_par(DELIMITER_FACTOR_CODE)
    }

    /// §239
    pub fn looseness(&self) -> i32 {
        self.int_par(LOOSENESS_CODE)
    }

    /// §239
    pub fn time(&self) -> i32 {
        self.int_par(TIME_CODE)
    }

    /// §239
    pub fn set_time(&mut self, v: i32) {
        self.set_int_par(TIME_CODE, v);
    }

    /// §239
    pub fn day(&self) -> i32 {
        self.int_par(DAY_CODE)
    }

    /// §239
    pub fn set_day(&mut self, v: i32) {
        self.set_int_par(DAY_CODE, v);
    }

    /// §239
    pub fn month(&self) -> i32 {
        self.int_par(MONTH_CODE)
    }

    /// §239
    pub fn set_month(&mut self, v: i32) {
        self.set_int_par(MONTH_CODE, v);
    }

    /// §239
    pub fn year(&self) -> i32 {
        self.int_par(YEAR_CODE)
    }

    /// §239
    pub fn set_year(&mut self, v: i32) {
        self.set_int_par(YEAR_CODE, v);
    }

    /// §239
    pub fn show_box_breadth(&self) -> i32 {
        self.int_par(SHOW_BOX_BREADTH_CODE)
    }

    /// §239
    pub fn show_box_depth(&self) -> i32 {
        self.int_par(SHOW_BOX_DEPTH_CODE)
    }

    /// §239
    pub fn hbadness(&self) -> i32 {
        self.int_par(HBADNESS_CODE)
    }

    /// §239
    pub fn vbadness(&self) -> i32 {
        self.int_par(VBADNESS_CODE)
    }

    /// §239
    pub fn set_vbadness(&mut self, v: i32) {
        self.set_int_par(VBADNESS_CODE, v);
    }

    /// §239
    pub fn pausing(&self) -> i32 {
        self.int_par(PAUSING_CODE)
    }

    /// §239
    pub fn tracing_online(&self) -> i32 {
        self.int_par(TRACING_ONLINE_CODE)
    }

    /// §239
    pub fn tracing_macros(&self) -> i32 {
        self.int_par(TRACING_MACROS_CODE)
    }

    /// §239
    pub fn tracing_stats(&self) -> i32 {
        self.int_par(TRACING_STATS_CODE)
    }

    /// §239
    pub fn set_tracing_stats(&mut self, v: i32) {
        self.set_int_par(TRACING_STATS_CODE, v);
    }

    /// §239
    pub fn tracing_paragraphs(&self) -> i32 {
        self.int_par(TRACING_PARAGRAPHS_CODE)
    }

    /// §239
    pub fn tracing_pages(&self) -> i32 {
        self.int_par(TRACING_PAGES_CODE)
    }

    /// §239
    pub fn tracing_output(&self) -> i32 {
        self.int_par(TRACING_OUTPUT_CODE)
    }

    /// §239
    pub fn tracing_lost_chars(&self) -> i32 {
        self.int_par(TRACING_LOST_CHARS_CODE)
    }

    /// §239
    pub fn tracing_commands(&self) -> i32 {
        self.int_par(TRACING_COMMANDS_CODE)
    }

    /// §239
    pub fn tracing_restores(&self) -> i32 {
        self.int_par(TRACING_RESTORES_CODE)
    }

    /// §239
    pub fn uc_hyph(&self) -> i32 {
        self.int_par(UC_HYPH_CODE)
    }

    /// §239
    pub fn max_dead_cycles(&self) -> i32 {
        self.int_par(MAX_DEAD_CYCLES_CODE)
    }

    /// §239
    pub fn set_max_dead_cycles(&mut self, v: i32) {
        self.set_int_par(MAX_DEAD_CYCLES_CODE, v);
    }

    /// §239
    pub fn hang_after(&self) -> i32 {
        self.int_par(HANG_AFTER_CODE)
    }

    /// §239
    pub fn set_hang_after(&mut self, v: i32) {
        self.set_int_par(HANG_AFTER_CODE, v);
    }

    /// §239
    pub fn floating_penalty(&self) -> i32 {
        self.int_par(FLOATING_PENALTY_CODE)
    }

    /// §239
    pub fn global_defs(&self) -> i32 {
        self.int_par(GLOBAL_DEFS_CODE)
    }

    /// §239
    pub fn cur_fam(&self) -> Type {
        Type(self.int_par(CUR_FAM_CODE))
    }

    /// §239
    pub fn escape_char(&self) -> i32 {
        self.int_par(ESCAPE_CHAR_CODE)
    }

    /// §239
    pub fn set_escape_char(&mut self, v: i32) {
        self.set_int_par(ESCAPE_CHAR_CODE, v);
    }

    /// §239
    pub fn default_hyphen_char(&self) -> i32 {
        self.int_par(DEFAULT_HYPHEN_CHAR_CODE)
    }

    /// §239
    pub fn default_skew_char(&self) -> i32 {
        self.int_par(DEFAULT_SKEW_CHAR_CODE)
    }

    /// §239
    pub fn end_line_char(&self) -> i32 {
        self.int_par(END_LINE_CHAR_CODE)
    }

    /// §239
    pub fn set_end_line_char(&mut self, v: i32) {
        self.set_int_par(END_LINE_CHAR_CODE, v);
    }

    /// §239
    pub fn new_line_char(&self) -> i32 {
        self.int_par(NEW_LINE_CHAR_CODE)
    }

    /// §239
    pub fn set_new_line_char(&mut self, v: i32) {
        self.set_int_par(NEW_LINE_CHAR_CODE, v);
    }

    /// §239
    pub fn language(&self) -> i32 {
        self.int_par(LANGUAGE_CODE)
    }

    /// §239
    pub fn left_hyphen_min(&self) -> i32 {
        self.int_par(LEFT_HYPHEN_MIN_CODE)
    }

    /// §239
    pub fn right_hyphen_min(&self) -> i32 {
        self.int_par(RIGHT_HYPHEN_MIN_CODE)
    }

    /// §239
    pub fn holding_inserts(&self) -> i32 {
        self.int_par(HOLDING_INSERTS_CODE)
    }

    /// §239
    pub fn error_context_lines(&self) -> i32 {
        self.int_par(ERROR_CONTEXT_LINES_CODE)
    }

    /// §250
    pub fn dimen(&self, p: i32) -> i32 {
        self.eqtb[(SCALED_BASE + p - 1) as usize].int()
    }

    /// A scaled quantity.
    ///
    /// §250
    pub fn dimen_par(&self, p: i32) -> i32 {
        self.eqtb[(DIMEN_BASE + p - 1) as usize].int()
    }

    /// A scaled quantity.
    ///
    /// §250
    pub fn set_dimen_par(&mut self, p: i32, v: i32) {
        self.eqtb[(DIMEN_BASE + p - 1) as usize].set_int(v);
    }

    /// §250
    pub fn par_indent(&self) -> Scaled {
        Scaled(self.dimen_par(PAR_INDENT_CODE))
    }

    /// §250
    pub fn math_surround(&self) -> Scaled {
        Scaled(self.dimen_par(MATH_SURROUND_CODE))
    }

    /// §250
    pub fn line_skip_limit(&self) -> i32 {
        self.dimen_par(LINE_SKIP_LIMIT_CODE)
    }

    /// §250
    pub fn hsize(&self) -> Scaled {
        Scaled(self.dimen_par(HSIZE_CODE))
    }

    /// §250
    pub fn vsize(&self) -> i32 {
        self.dimen_par(VSIZE_CODE)
    }

    /// §250
    pub fn max_depth(&self) -> i32 {
        self.dimen_par(MAX_DEPTH_CODE)
    }

    /// §250
    pub fn split_max_depth(&self) -> Scaled {
        Scaled(self.dimen_par(SPLIT_MAX_DEPTH_CODE))
    }

    /// §250
    pub fn box_max_depth(&self) -> i32 {
        self.dimen_par(BOX_MAX_DEPTH_CODE)
    }

    /// §250
    pub fn hfuzz(&self) -> i32 {
        self.dimen_par(HFUZZ_CODE)
    }

    /// §250
    pub fn vfuzz(&self) -> Scaled {
        Scaled(self.dimen_par(VFUZZ_CODE))
    }

    /// §250
    pub fn set_vfuzz(&mut self, v: Scaled) {
        self.set_dimen_par(VFUZZ_CODE, v.0);
    }

    /// §250
    pub fn delimiter_shortfall(&self) -> i32 {
        self.dimen_par(DELIMITER_SHORTFALL_CODE)
    }

    /// §250
    pub fn null_delimiter_space(&self) -> i32 {
        self.dimen_par(NULL_DELIMITER_SPACE_CODE)
    }

    /// §250
    pub fn script_space(&self) -> i32 {
        self.dimen_par(SCRIPT_SPACE_CODE)
    }

    /// §250
    pub fn pre_display_size(&self) -> i32 {
        self.dimen_par(PRE_DISPLAY_SIZE_CODE)
    }

    /// §250
    pub fn display_width(&self) -> i32 {
        self.dimen_par(DISPLAY_WIDTH_CODE)
    }

    /// §250
    pub fn display_indent(&self) -> Scaled {
        Scaled(self.dimen_par(DISPLAY_INDENT_CODE))
    }

    /// §250
    pub fn overfull_rule(&self) -> Scaled {
        Scaled(self.dimen_par(OVERFULL_RULE_CODE))
    }

    /// §250
    pub fn set_overfull_rule(&mut self, v: Scaled) {
        self.set_dimen_par(OVERFULL_RULE_CODE, v.0);
    }

    /// §250
    pub fn hang_indent(&self) -> Scaled {
        Scaled(self.dimen_par(HANG_INDENT_CODE))
    }

    /// §250
    pub fn h_offset(&self) -> i32 {
        self.dimen_par(H_OFFSET_CODE)
    }

    /// §250
    pub fn v_offset(&self) -> Scaled {
        Scaled(self.dimen_par(V_OFFSET_CODE))
    }

    /// §250
    pub fn emergency_stretch(&self) -> i32 {
        self.dimen_par(EMERGENCY_STRETCH_CODE)
    }

    /// Sometimes we need to convert TeX’s internal code numbers into symbolic
    /// form. The `print_skip_param` routine gives the symbolic name of a glue
    /// parameter.
    ///
    /// §228
    pub fn print_skip_param(
        &mut self,
        mut n: i32,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        match n {
            LINE_SKIP_CODE => {
                printer.print_esc(StrNumber(375), self, strings);
            }
            BASELINE_SKIP_CODE => {
                printer.print_esc(StrNumber(376), self, strings);
            }
            PAR_SKIP_CODE => {
                printer.print_esc(StrNumber(377), self, strings);
            }
            ABOVE_DISPLAY_SKIP_CODE => {
                printer.print_esc(StrNumber(378), self, strings);
            }
            BELOW_DISPLAY_SKIP_CODE => {
                printer.print_esc(StrNumber(379), self, strings);
            }
            ABOVE_DISPLAY_SHORT_SKIP_CODE => {
                printer.print_esc(StrNumber(380), self, strings);
            }
            BELOW_DISPLAY_SHORT_SKIP_CODE => {
                printer.print_esc(StrNumber(381), self, strings);
            }
            LEFT_SKIP_CODE => {
                printer.print_esc(StrNumber(382), self, strings);
            }
            RIGHT_SKIP_CODE => {
                printer.print_esc(StrNumber(383), self, strings);
            }
            TOP_SKIP_CODE => {
                printer.print_esc(StrNumber(384), self, strings);
            }
            SPLIT_TOP_SKIP_CODE => {
                printer.print_esc(StrNumber(385), self, strings);
            }
            TAB_SKIP_CODE => {
                printer.print_esc(StrNumber(386), self, strings);
            }
            SPACE_SKIP_CODE => {
                printer.print_esc(StrNumber(387), self, strings);
            }
            XSPACE_SKIP_CODE => {
                printer.print_esc(StrNumber(388), self, strings);
            }
            PAR_FILL_SKIP_CODE => {
                printer.print_esc(StrNumber(389), self, strings);
            }
            THIN_MU_SKIP_CODE => {
                printer.print_esc(StrNumber(390), self, strings);
            }
            MED_MU_SKIP_CODE => {
                printer.print_esc(StrNumber(391), self, strings);
            }
            THICK_MU_SKIP_CODE => {
                printer.print_esc(StrNumber(392), self, strings);
            }
            _ => {
                printer.print(393, self, strings);
            }
        };
    }

    /// We can print the symbolic name of an integer parameter as follows.
    ///
    /// §240
    pub fn print_param(
        &mut self,
        mut n: i32,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        match n {
            PRETOLERANCE_CODE => {
                printer.print_esc(StrNumber(419), self, strings);
            }
            TOLERANCE_CODE => {
                printer.print_esc(StrNumber(420), self, strings);
            }
            LINE_PENALTY_CODE => {
                printer.print_esc(StrNumber(421), self, strings);
            }
            HYPHEN_PENALTY_CODE => {
                printer.print_esc(StrNumber(422), self, strings);
            }
            EX_HYPHEN_PENALTY_CODE => {
                printer.print_esc(StrNumber(423), self, strings);
            }
            CLUB_PENALTY_CODE => {
                printer.print_esc(StrNumber(424), self, strings);
            }
            WIDOW_PENALTY_CODE => {
                printer.print_esc(StrNumber(425), self, strings);
            }
            DISPLAY_WIDOW_PENALTY_CODE => {
                printer.print_esc(StrNumber(426), self, strings);
            }
            BROKEN_PENALTY_CODE => {
                printer.print_esc(StrNumber(427), self, strings);
            }
            BIN_OP_PENALTY_CODE => {
                printer.print_esc(StrNumber(428), self, strings);
            }
            REL_PENALTY_CODE => {
                printer.print_esc(StrNumber(429), self, strings);
            }
            PRE_DISPLAY_PENALTY_CODE => {
                printer.print_esc(StrNumber(430), self, strings);
            }
            POST_DISPLAY_PENALTY_CODE => {
                printer.print_esc(StrNumber(431), self, strings);
            }
            INTER_LINE_PENALTY_CODE => {
                printer.print_esc(StrNumber(432), self, strings);
            }
            DOUBLE_HYPHEN_DEMERITS_CODE => {
                printer.print_esc(StrNumber(433), self, strings);
            }
            FINAL_HYPHEN_DEMERITS_CODE => {
                printer.print_esc(StrNumber(434), self, strings);
            }
            ADJ_DEMERITS_CODE => {
                printer.print_esc(StrNumber(435), self, strings);
            }
            MAG_CODE => {
                printer.print_esc(StrNumber(436), self, strings);
            }
            DELIMITER_FACTOR_CODE => {
                printer.print_esc(StrNumber(437), self, strings);
            }
            LOOSENESS_CODE => {
                printer.print_esc(StrNumber(438), self, strings);
            }
            TIME_CODE => {
                printer.print_esc(StrNumber(439), self, strings);
            }
            DAY_CODE => {
                printer.print_esc(StrNumber(440), self, strings);
            }
            MONTH_CODE => {
                printer.print_esc(StrNumber(441), self, strings);
            }
            YEAR_CODE => {
                printer.print_esc(StrNumber(442), self, strings);
            }
            SHOW_BOX_BREADTH_CODE => {
                printer.print_esc(StrNumber(443), self, strings);
            }
            SHOW_BOX_DEPTH_CODE => {
                printer.print_esc(StrNumber(444), self, strings);
            }
            HBADNESS_CODE => {
                printer.print_esc(StrNumber(445), self, strings);
            }
            VBADNESS_CODE => {
                printer.print_esc(StrNumber(446), self, strings);
            }
            PAUSING_CODE => {
                printer.print_esc(StrNumber(447), self, strings);
            }
            TRACING_ONLINE_CODE => {
                printer.print_esc(StrNumber(448), self, strings);
            }
            TRACING_MACROS_CODE => {
                printer.print_esc(StrNumber(449), self, strings);
            }
            TRACING_STATS_CODE => {
                printer.print_esc(StrNumber(450), self, strings);
            }
            TRACING_PARAGRAPHS_CODE => {
                printer.print_esc(StrNumber(451), self, strings);
            }
            TRACING_PAGES_CODE => {
                printer.print_esc(StrNumber(452), self, strings);
            }
            TRACING_OUTPUT_CODE => {
                printer.print_esc(StrNumber(453), self, strings);
            }
            TRACING_LOST_CHARS_CODE => {
                printer.print_esc(StrNumber(454), self, strings);
            }
            TRACING_COMMANDS_CODE => {
                printer.print_esc(StrNumber(455), self, strings);
            }
            TRACING_RESTORES_CODE => {
                printer.print_esc(StrNumber(456), self, strings);
            }
            UC_HYPH_CODE => {
                printer.print_esc(StrNumber(457), self, strings);
            }
            OUTPUT_PENALTY_CODE => {
                printer.print_esc(StrNumber(458), self, strings);
            }
            MAX_DEAD_CYCLES_CODE => {
                printer.print_esc(StrNumber(459), self, strings);
            }
            HANG_AFTER_CODE => {
                printer.print_esc(StrNumber(460), self, strings);
            }
            FLOATING_PENALTY_CODE => {
                printer.print_esc(StrNumber(461), self, strings);
            }
            GLOBAL_DEFS_CODE => {
                printer.print_esc(StrNumber(462), self, strings);
            }
            CUR_FAM_CODE => {
                printer.print_esc(StrNumber(463), self, strings);
            }
            ESCAPE_CHAR_CODE => {
                printer.print_esc(StrNumber(464), self, strings);
            }
            DEFAULT_HYPHEN_CHAR_CODE => {
                printer.print_esc(StrNumber(465), self, strings);
            }
            DEFAULT_SKEW_CHAR_CODE => {
                printer.print_esc(StrNumber(466), self, strings);
            }
            END_LINE_CHAR_CODE => {
                printer.print_esc(StrNumber(467), self, strings);
            }
            NEW_LINE_CHAR_CODE => {
                printer.print_esc(StrNumber(468), self, strings);
            }
            LANGUAGE_CODE => {
                printer.print_esc(StrNumber(469), self, strings);
            }
            LEFT_HYPHEN_MIN_CODE => {
                printer.print_esc(StrNumber(470), self, strings);
            }
            RIGHT_HYPHEN_MIN_CODE => {
                printer.print_esc(StrNumber(471), self, strings);
            }
            HOLDING_INSERTS_CODE => {
                printer.print_esc(StrNumber(472), self, strings);
            }
            ERROR_CONTEXT_LINES_CODE => {
                printer.print_esc(StrNumber(473), self, strings);
            }
            _ => {
                printer.print(474, self, strings);
            }
        };
    }

    /// Prepare to do some tracing.
    ///
    /// TeX is occasionally supposed to print diagnostic information that
    /// goes only into the transcript file, unless [`tracing_online`] is positive.
    /// Here are two routines that adjust the destination of print commands:
    ///
    /// §248
    ///
    /// [`tracing_online`]: crate::equivalents::Equivalents::tracing_online
    pub fn begin_diagnostic(&mut self, errors: &mut ErrorState, printer: &mut Printer) {
        self.old_setting = printer.selector;
        if self.tracing_online() <= 0 && printer.selector == TERM_AND_LOG {
            printer.selector = Selector(printer.selector.0 - 1);
            if errors.history == SPOTLESS {
                errors.history = WARNING_ISSUED;
            }
        }
    }

    /// Restore proper conditions after tracing.
    ///
    /// §248
    pub fn end_diagnostic(
        &mut self,
        mut blank_line: bool,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        printer.print_nl(StrNumber(337), self, strings);
        if blank_line {
            printer.print_ln();
        }
        printer.selector = self.old_setting;
    }

    /// The final region of [`eqtb`] contains the dimension parameters defined
    /// here, and the 256 `\dimen` registers.
    ///
    /// §250
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    pub fn print_length_param(
        &mut self,
        mut n: i32,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        match n {
            PAR_INDENT_CODE => {
                printer.print_esc(StrNumber(477), self, strings);
            }
            MATH_SURROUND_CODE => {
                printer.print_esc(StrNumber(478), self, strings);
            }
            LINE_SKIP_LIMIT_CODE => {
                printer.print_esc(StrNumber(479), self, strings);
            }
            HSIZE_CODE => {
                printer.print_esc(StrNumber(480), self, strings);
            }
            VSIZE_CODE => {
                printer.print_esc(StrNumber(481), self, strings);
            }
            MAX_DEPTH_CODE => {
                printer.print_esc(StrNumber(482), self, strings);
            }
            SPLIT_MAX_DEPTH_CODE => {
                printer.print_esc(StrNumber(483), self, strings);
            }
            BOX_MAX_DEPTH_CODE => {
                printer.print_esc(StrNumber(484), self, strings);
            }
            HFUZZ_CODE => {
                printer.print_esc(StrNumber(485), self, strings);
            }
            VFUZZ_CODE => {
                printer.print_esc(StrNumber(486), self, strings);
            }
            DELIMITER_SHORTFALL_CODE => {
                printer.print_esc(StrNumber(487), self, strings);
            }
            NULL_DELIMITER_SPACE_CODE => {
                printer.print_esc(StrNumber(488), self, strings);
            }
            SCRIPT_SPACE_CODE => {
                printer.print_esc(StrNumber(489), self, strings);
            }
            PRE_DISPLAY_SIZE_CODE => {
                printer.print_esc(StrNumber(490), self, strings);
            }
            DISPLAY_WIDTH_CODE => {
                printer.print_esc(StrNumber(491), self, strings);
            }
            DISPLAY_INDENT_CODE => {
                printer.print_esc(StrNumber(492), self, strings);
            }
            OVERFULL_RULE_CODE => {
                printer.print_esc(StrNumber(493), self, strings);
            }
            HANG_INDENT_CODE => {
                printer.print_esc(StrNumber(494), self, strings);
            }
            H_OFFSET_CODE => {
                printer.print_esc(StrNumber(495), self, strings);
            }
            V_OFFSET_CODE => {
                printer.print_esc(StrNumber(496), self, strings);
            }
            EMERGENCY_STRETCH_CODE => {
                printer.print_esc(StrNumber(497), self, strings);
            }
            _ => {
                printer.print(498, self, strings);
            }
        };
    }
}

/// # The table of equivalents: every parameter, register and meaning
///
/// See [`equivalents`](crate::equivalents).
impl Tex {
    /// The following procedure, which is called just before TeX initializes its
    /// input and output, establishes the initial values of the date and time.
    /// Since standard Pascal cannot provide such information, something special
    /// is needed. The program here simply assumes that suitable values appear in
    /// the global variables [`sys_time`], [`sys_day`], [`sys_month`], and
    /// [`sys_year`] (which are initialized to noon on 4 July 1776,
    /// in case the implementor is careless).
    ///
    /// §244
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

    /// Here is a procedure that displays the contents of `eqtb[n]`
    /// symbolically.
    ///
    /// §255
    pub fn show_eqtb(&mut self, mut n: Pointer) {
        if n < ACTIVE_BASE {
            self.printer.print_char(63, &mut self.equivalents, &mut self.strings);
        } else if n < GLUE_BASE {
            self.equivalents.sprint_cs(n, &mut self.printer, &mut self.strings);
            self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
            self.print_cmd_chr(
                self.equivalents.eq_type(n.0),
                self.equivalents.equiv(n.0),
            );
            if self.equivalents.eq_type(n.0) >= CALL {
                self.printer.print_char(58, &mut self.equivalents, &mut self.strings);
                self.show_token_list(
                    self.memory.link(Pointer(self.equivalents.equiv(n.0))).0,
                    0,
                    32,
                );
            }
        } else if n < LOCAL_BASE {
            if n < SKIP_BASE {
                self.equivalents
                    .print_skip_param(
                        (n - GLUE_BASE).0,
                        &mut self.printer,
                        &mut self.strings,
                    );
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                if n < 624541 {
                    self.print_spec(self.equivalents.equiv(n.0), StrNumber(396));
                } else {
                    self.print_spec(self.equivalents.equiv(n.0), StrNumber(336));
                };
            } else if n < MU_SKIP_BASE {
                self.printer
                    .print_esc(StrNumber(394), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        (n - SKIP_BASE).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                self.print_spec(self.equivalents.equiv(n.0), StrNumber(396));
            } else {
                self.printer
                    .print_esc(StrNumber(395), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        (n - MU_SKIP_BASE).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                self.print_spec(self.equivalents.equiv(n.0), StrNumber(336));
            };
        } else if n < INT_BASE {
            if n == PAR_SHAPE_LOC {
                self.printer
                    .print_esc(StrNumber(407), &mut self.equivalents, &mut self.strings);
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                if self.equivalents.par_shape_ptr() == 0 {
                    self.printer
                        .print_char(48, &mut self.equivalents, &mut self.strings);
                } else {
                    self.printer
                        .print_int(
                            self.memory.info(self.equivalents.par_shape_ptr()),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            } else if n < TOKS_BASE {
                self.print_cmd_chr(ASSIGN_TOKS, n.0);
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                if self.equivalents.equiv(n.0) != 0 {
                    self.show_token_list(
                        self.memory.link(Pointer(self.equivalents.equiv(n.0))).0,
                        0,
                        32,
                    );
                }
            } else if n < BOX_BASE {
                self.printer
                    .print_esc(StrNumber(406), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        (n - TOKS_BASE).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                if self.equivalents.equiv(n.0) != 0 {
                    self.show_token_list(
                        self.memory.link(Pointer(self.equivalents.equiv(n.0))).0,
                        0,
                        32,
                    );
                }
            } else if n < CUR_FONT_LOC {
                self.printer
                    .print_esc(StrNumber(408), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        (n - BOX_BASE).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                if self.equivalents.equiv(n.0) == 0 {
                    self.printer.print(409, &mut self.equivalents, &mut self.strings);
                } else {
                    self.display.depth_threshold = 0;
                    self.display.breadth_max = 1;
                    self.show_node_list(self.equivalents.equiv(n.0));
                };
            } else if n < CAT_CODE_BASE {
                if n == CUR_FONT_LOC {
                    self.printer.print(410, &mut self.equivalents, &mut self.strings);
                } else if n < 625595 {
                    self.printer
                        .print_esc(
                            StrNumber(411),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            (n - MATH_FONT_BASE).0,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if n < 625611 {
                    self.printer
                        .print_esc(
                            StrNumber(412),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            (n - 625595).0,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(413),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            (n - 625611).0,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(
                        StrNumber(
                            self
                                .equivalents
                                .hash[(FONT_ID_BASE + self.equivalents.equiv(n.0) - 514)
                                    as usize]
                                .rh(),
                        ),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            } else if n < MATH_CODE_BASE {
                if n < LC_CODE_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(414),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            (n - CAT_CODE_BASE).0,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if n < UC_CODE_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(415),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            (n - LC_CODE_BASE).0,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if n < SF_CODE_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(416),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            (n - UC_CODE_BASE).0,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(417),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            (n - SF_CODE_BASE).0,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.equivalents.equiv(n.0),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            } else {
                self.printer
                    .print_esc(StrNumber(418), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        (n - MATH_CODE_BASE).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        self.equivalents.equiv(n.0),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            };
        } else if n < DIMEN_BASE {
            if n < COUNT_BASE {
                self.equivalents
                    .print_param((n - INT_BASE).0, &mut self.printer, &mut self.strings);
            } else if n < DEL_CODE_BASE {
                self.printer
                    .print_esc(StrNumber(475), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        (n - COUNT_BASE).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            } else {
                self.printer
                    .print_esc(StrNumber(476), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        (n - DEL_CODE_BASE).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            };
            self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.equivalents.eqtb[(n.0 - 1) as usize].int(),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        } else if n <= EQTB_SIZE {
            if n < SCALED_BASE {
                self.equivalents
                    .print_length_param(
                        (n - DIMEN_BASE).0,
                        &mut self.printer,
                        &mut self.strings,
                    );
            } else {
                self.printer
                    .print_esc(StrNumber(499), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_int(
                        (n - SCALED_BASE).0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            };
            self.printer.print_char(61, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_scaled(
                    Scaled(self.equivalents.eqtb[(n.0 - 1) as usize].int()),
                    &mut self.printer,
                    &mut self.strings,
                );
            self.printer.print(396, &mut self.equivalents, &mut self.strings);
        } else {
            self.printer.print_char(63, &mut self.equivalents, &mut self.strings);
        };
    }
}
