//! The command codes, and how commands are shown.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_cmd_chr`](crate::Tex::print_cmd_chr): The `print_cmd_chr` routine prints a symbolic interpretation of a command code and its modifier.
//! - [`show_cur_cmd_chr`](crate::Tex::show_cur_cmd_chr): Here is a procedure that displays the current command.
//!
//! # The command codes
//!
//! Part 15 of the book, §210 to §213.
//!
//! ## §210
//!
//! Before we can go any further, we need to define symbolic names for the internal
//! code numbers that represent the various commands obeyed by TeX. These codes
//! are somewhat arbitrary, but not completely so. For example, the command
//! codes for character types are fixed by the language, since a user says,
//! e.g., ‘`` \catcode `\$ = 3 ``’ to make `$` a math delimiter,
//! and the command code [`math_shift`] is equal to 3. Some other codes have
//! been made adjacent so that `case` statements in the program need not consider
//! cases that are widely spaced, or so that `case` statements can be replaced
//! by `if` statements.
//!
//! At any rate, here is the list, for future reference. First come the
//! “catcode” commands, several of which share their numeric codes with
//! ordinary commands when the catcode cannot emerge from TeX’s scanning routine.
//!
//! ## §211
//!
//! Next are the ordinary run-of-the-mill command codes.  Codes that are
//! [`min_internal`] or more represent internal quantities that might be
//! expanded by ‘`\the`’.
//!
//! ## §212
//!
//! The next codes are special; they all relate to mode-independent
//! assignment of values to TeX’s internal registers or tables.
//! Codes that are [`max_internal`] or less represent internal quantities
//! that might be expanded by ‘`\the`’.
//!
//! ## §213
//!
//! The remaining command codes are extra special, since they cannot get through
//! TeX’s scanner to the main control routine. They have been given values higher
//! than [`max_command`] so that their special nature is easily discernible.
//! The “expandable” commands come first.
//!
//! # Introduction to the syntactic routines
//!
//! Part 21 of the book, §300 to §302.
//!
//! ## §300
//!
//! Let’s pause a moment now and try to look at the Big Picture.
//! The TeX program consists of three main parts: syntactic routines,
//! semantic routines, and output routines. The chief purpose of the
//! syntactic routines is to deliver the user’s input to the semantic routines,
//! one token at a time. The semantic routines act as an interpreter
//! responding to these tokens, which may be regarded as commands. And the
//! output routines are periodically called on to convert box-and-glue
//! lists into a compact set of instructions that will be sent
//! to a typesetter. We have discussed the basic data structures and utility
//! routines of TeX, so we are good and ready to plunge into the real activity by
//! considering the syntactic routines.
//!
//! Our current goal is to come to grips with the [`get_next`] procedure,
//! which is the keystone of TeX’s input mechanism. Each call of [`get_next`]
//! sets the value of three variables [`cur_cmd`], [`cur_chr`], and [`cur_cs`],
//! representing the next input token.
//!
//! ~~~text
//! \vbox{\halign{#\hfil\cr
//!   \hbox{|cur_cmd| denotes a command code from the long list of codes
//!    given above;}\cr
//!   \hbox{|cur_chr| denotes a character code or other modifier of the command
//!    code;}\cr
//!   \hbox{|cur_cs| is the |eqtb| location of the current control sequence,}\cr
//!   \hbox{\qquad if the current token was a control sequence,
//!    otherwise it's zero.}\cr}}
//! ~~~
//!
//! Underlying this external behavior of [`get_next`] is all the machinery
//! necessary to convert from character files to tokens. At a given time we
//! may be only partially finished with the reading of several files (for
//! which `\input` was specified), and partially finished with the expansion
//! of some user-defined macros and/or some macro parameters, and partially
//! finished with the generation of some text in a template for `\halign`,
//! and so on. When reading a character file, special characters must be
//! classified as math delimiters, etc.; comments and extra blank spaces must
//! be removed, paragraphs must be recognized, and control sequences must be
//! found in the hash table. Furthermore there are occasions in which the
//! scanning routines have looked ahead for a word like ‘`plus`’ but only
//! part of that word was found, hence a few characters must be put back
//! into the input and scanned again.
//!
//! To handle these situations, which might all be present simultaneously,
//! TeX uses various stacks that hold information about the incomplete
//! activities, and there is a finite state control for each level of the
//! input mechanism. These stacks record the current state of an implicitly
//! recursive process, but the [`get_next`] procedure is not recursive.
//! Therefore it will not be difficult to translate these algorithms into
//! low-level languages that do not support recursion.
//!
//! [`cur_chr`]: field@crate::input::Input::cur_chr
//! [`cur_cmd`]: field@crate::input::Input::cur_cmd
//! [`cur_cs`]: field@crate::input::Input::cur_cs
//! [`get_next`]: crate::Tex::get_next
//! [`math_shift`]: crate::commands::MATH_SHIFT
//! [`max_command`]: crate::commands::MAX_COMMAND
//! [`max_internal`]: crate::commands::MAX_INTERNAL
//! [`min_internal`]: crate::commands::MIN_INTERNAL

use crate::Tex;
use crate::errors::{BATCH_MODE, NONSTOP_MODE, SCROLL_MODE};
use crate::memory::nodes::{
    A_LEADERS, C_LEADERS, GLUE_NODE, HEIGHT_OFFSET, KERN_NODE, NORMAL, WIDTH_OFFSET, X_LEADERS,
};
use crate::modes::VMODE;
use crate::equivalents::*;
use crate::equivalents::assign::{
    CHAR_DEF_CODE, COUNT_DEF_CODE, DIMEN_DEF_CODE, MATH_CHAR_DEF_CODE, MU_SKIP_DEF_CODE,
    SHOW_BOX_CODE, SHOW_LISTS_CODE, SHOW_THE_CODE, SKIP_DEF_CODE,
};
use crate::input::expand::{
    BOT_MARK_CODE, FIRST_MARK_CODE, SPLIT_BOT_MARK_CODE, SPLIT_FIRST_MARK_CODE,
};
use crate::input::conditionals::*;
use crate::input::scan::{DIMEN_VAL, GLUE_VAL, INPUT_LINE_NO_CODE, INT_VAL};
use crate::input::toks::{
    FONT_NAME_CODE, MEANING_CODE, NUMBER_CODE, ROMAN_NUMERAL_CODE, STRING_CODE,
};
use crate::build::{
    BOX_CODE, COPY_CODE, FILL_CODE, FIL_CODE, LAST_BOX_CODE, SKIP_CODE, SS_CODE, VSPLIT_CODE,
    VTOP_CODE,
};
use crate::build::align::{CR_CODE, SPAN_CODE};
use crate::math::{
    BIN_NOAD, CLOSE_NOAD, INNER_NOAD, LEFT_NOAD, LIMITS, NO_LIMITS, OPEN_NOAD, OP_NOAD, ORD_NOAD,
    PUNCT_NOAD, REL_NOAD, UNDER_NOAD,
};
use crate::math::build::{ATOP_CODE, OVER_CODE};
use crate::extensions::{
    CLOSE_NODE, IMMEDIATE_CODE, OPEN_NODE, SET_LANGUAGE_CODE, SPECIAL_NODE, WRITE_NODE,
};

/// Generalized fraction ( `\above`, `\atop`, etc. ).
///
/// §211
pub const ABOVE: i32 = 52;

/// Attach accent in text ( `\accent` ).
///
/// §211
pub const ACCENT: i32 = 45;

/// Characters that invoke macros ( `~` ).
///
/// §210
pub const ACTIVE_CHAR: i32 = 13;

/// Advance a register or parameter ( `\advance` ).
///
/// §212
pub const ADVANCE: i32 = 90;

/// Save till assignment is done ( `\afterassignment` ).
///
/// §211
pub const AFTER_ASSIGNMENT: i32 = 40;

/// Save till group is done ( `\aftergroup` ).
///
/// §211
pub const AFTER_GROUP: i32 = 41;

/// User-defined length ( `\hsize`, etc. ).
///
/// §212
pub const ASSIGN_DIMEN: i32 = 74;

/// User-defined font dimension ( `\fontdimen` ).
///
/// §212
pub const ASSIGN_FONT_DIMEN: i32 = 77;

/// User-defined font integer ( `\hyphenchar`, `\skewchar` ).
///
/// §212
pub const ASSIGN_FONT_INT: i32 = 78;

/// User-defined glue ( `\baselineskip`, etc. ).
///
/// §212
pub const ASSIGN_GLUE: i32 = 75;

/// User-defined integer ( `\tolerance`, `\day`, etc. ).
///
/// §212
pub const ASSIGN_INT: i32 = 73;

/// User-defined muglue ( `\thinmuskip`, etc. ).
///
/// §212
pub const ASSIGN_MU_GLUE: i32 = 76;

/// Special token list ( `\output`, `\everypar`, etc. ).
///
/// §212
pub const ASSIGN_TOKS: i32 = 72;

/// Begin local grouping ( `\begingroup` ).
///
/// §211
pub const BEGIN_GROUP: i32 = 61;

/// The equivalent points to a box node, or is `null`.
///
/// §213
pub const BOX_REF: i32 = 119;

/// Additional badness ( `\penalty` ).
///
/// §211
pub const BREAK_PENALTY: i32 = 42;

/// Non-long, non-outer control sequence.
///
/// §213
pub const CALL: i32 = 111;

/// End of line ( [`carriage_return`], `\cr`, `\crcr` ).
///
/// §210
///
/// [`carriage_return`]: crate::strings::chars::CARRIAGE_RETURN
pub const CAR_RET: i32 = 5;

/// Force specific case ( `\lowercase`, `\uppercase` ).
///
/// §211
pub const CASE_SHIFT: i32 = 57;

/// Character code defined by `\chardef`.
///
/// §211
pub const CHAR_GIVEN: i32 = 68;

/// Character specified numerically ( `\char` ).
///
/// §211
pub const CHAR_NUM: i32 = 16;

/// Characters that introduce comments ( `%` ).
///
/// §210
pub const COMMENT: i32 = 14;

/// Convert to text ( `\number`, `\string`, etc. ).
///
/// §213
pub const CONVERT: i32 = 108;

/// Make a control sequence from tokens ( `\csname` ).
///
/// §213
pub const CS_NAME: i32 = 107;

/// The equivalent is simply a halfword number.
///
/// §213
pub const DATA: i32 = 120;

/// Macro definition ( `\def`, `\gdef`, `\xdef`, `\edef` ).
///
/// §212
pub const DEF: i32 = 97;

/// Define a character code ( `\catcode`, etc. ).
///
/// §212
pub const DEF_CODE: i32 = 85;

/// Declare math fonts ( `\textfont`, etc. ).
///
/// §212
pub const DEF_FAMILY: i32 = 86;

/// Define a font file ( `\font` ).
///
/// §212
pub const DEF_FONT: i32 = 88;

/// Specify delimiter numerically ( `\delimiter` ).
///
/// §210
pub const DELIM_NUM: i32 = 15;

/// Discretionary texts ( `\-`, `\discretionary` ).
///
/// §211
pub const DISCRETIONARY: i32 = 47;

/// Divide a register or parameter ( `\divide` ).
///
/// §212
pub const DIVIDE: i32 = 92;

/// The following token was marked by `\noexpand`.
///
/// §213
pub const DONT_EXPAND: i32 = 116;

/// End of `⟨v_j⟩` list in alignment template.
///
/// §210
pub const ENDV: i32 = 9;

/// End control sequence ( `\endcsname` ).
///
/// §211
pub const END_CS_NAME: i32 = 67;

/// End local grouping ( `\endgroup` ).
///
/// §211
pub const END_GROUP: i32 = 62;

/// End of parameters to macro.
///
/// §210
pub const END_MATCH: i32 = 14;

/// End of an alignment template.
///
/// §213
pub const END_TEMPLATE: i32 = 115;

/// Equation number ( `\eqno`, `\leqno` ).
///
/// §211
pub const EQ_NO: i32 = 48;

/// Escape delimiter (called `\` in *The TeXbook*).
///
/// §210
pub const ESCAPE: i32 = 0;

/// Special expansion ( `\expandafter` ).
///
/// §213
pub const EXPAND_AFTER: i32 = 102;

/// Extensions to TeX ( `\write`, `\special`, etc. ).
///
/// §211
pub const EXTENSION: i32 = 59;

/// Explicit space ( `\` ).
///
/// §211
pub const EX_SPACE: i32 = 64;

/// Delimiters for conditionals ( `\else`, etc. ).
///
/// §213
pub const FI_OR_ELSE: i32 = 106;

/// The equivalent points to a glue specification.
///
/// §213
pub const GLUE_REF: i32 = 117;

/// Horizontal table alignment ( `\halign` ).
///
/// §211
pub const HALIGN: i32 = 32;

/// Horizontal motion ( `\moveleft`, `\moveright` ).
///
/// §211
pub const HMOVE: i32 = 21;

/// Horizontal rule ( `\hrule` ).
///
/// §211
pub const HRULE: i32 = 36;

/// Horizontal glue ( `\hskip`, `\hfil`, etc. ).
///
/// §211
pub const HSKIP: i32 = 26;

/// Hyphenation data ( `\hyphenation`, `\patterns` ).
///
/// §212
pub const HYPH_DATA: i32 = 99;

/// Conditional text ( `\if`, `\ifcase`, etc. ).
///
/// §213
pub const IF_TEST: i32 = 105;

/// Characters to ignore ( `^^@` ).
///
/// §210
pub const IGNORE: i32 = 9;

/// Gobble [`spacer`] tokens ( `\ignorespaces` ).
///
/// §211
///
/// [`spacer`]: crate::commands::SPACER
pub const IGNORE_SPACES: i32 = 39;

/// Input a source file ( `\input`, `\endinput` ).
///
/// §213
pub const INPUT: i32 = 104;

/// Vlist inserted in box ( `\insert` ).
///
/// §211
pub const INSERT: i32 = 37;

/// Characters that shouldn’t appear ( `^^?` ).
///
/// §210
pub const INVALID_CHAR: i32 = 15;

/// Files for reading ( `\openin`, `\closein` ).
///
/// §211
pub const IN_STREAM: i32 = 60;

/// Italic correction ( `\/` ).
///
/// §211
pub const ITAL_CORR: i32 = 44;

/// Fixed space ( `\kern` ).
///
/// §211
pub const KERN: i32 = 29;

/// Most recent item ( `\lastpenalty`, `\lastkern`, `\lastskip` ).
///
/// §211
pub const LAST_ITEM: i32 = 70;

/// Use a box ( `\shipout`, `\leaders`, etc. ).
///
/// §211
pub const LEADER_SHIP: i32 = 31;

/// Beginning of a group ( `{` ).
///
/// §210
pub const LEFT_BRACE: i32 = 1;

/// Variable delimiter ( `\left`, `\right` ).
///
/// §211
pub const LEFT_RIGHT: i32 = 49;

/// Assign a command code ( `\let`, `\futurelet` ).
///
/// §212
pub const LET: i32 = 94;

/// Characters regarded as letters ( `A..Z`, `a..z` ).
///
/// §210
pub const LETTER: i32 = 11;

/// Diddle limit conventions ( `\displaylimits`, etc. ).
///
/// §211
pub const LIMIT_SWITCH: i32 = 51;

/// Long, non-outer control sequence.
///
/// §213
pub const LONG_CALL: i32 = 112;

/// Long, outer control sequence.
///
/// §213
pub const LONG_OUTER_CALL: i32 = 114;

/// Macro parameter symbol ( `#` ).
///
/// §210
pub const MAC_PARAM: i32 = 6;

/// Make a box ( `\box`, `\copy`, `\hbox`, etc. ).
///
/// §211
pub const MAKE_BOX: i32 = 20;

/// Mark definition ( `\mark` ).
///
/// §211
pub const MARK: i32 = 18;

/// Match a macro parameter.
///
/// §210
pub const MATCH: i32 = 13;

/// Attach accent in math ( `\mathaccent` ).
///
/// §211
pub const MATH_ACCENT: i32 = 46;

/// Explicit math code ( `\mathchar` ).
///
/// §211
pub const MATH_CHAR_NUM: i32 = 17;

/// Choice specification ( `\mathchoice` ).
///
/// §211
pub const MATH_CHOICE: i32 = 54;

/// Component of formula ( `\mathbin`, etc. ).
///
/// §211
pub const MATH_COMP: i32 = 50;

/// Math code defined by `\mathchardef`.
///
/// §211
pub const MATH_GIVEN: i32 = 69;

/// Mathematics shift character ( `$` ).
///
/// §210
pub const MATH_SHIFT: i32 = 3;

/// Style specification ( `\displaystyle`, etc. ).
///
/// §211
pub const MATH_STYLE: i32 = 53;

/// Largest catcode for individual characters.
///
/// §210
pub const MAX_CHAR_CODE: i32 = 15;

/// The largest command code seen at `big_switch`.
///
/// §212
pub const MAX_COMMAND: i32 = 100;

/// The largest code that can follow `\the`.
///
/// §212
pub const MAX_INTERNAL: i32 = 89;

/// Largest command code that can’t be `\global`.
///
/// §211
pub const MAX_NON_PREFIXED_COMMAND: i32 = 70;

/// Send to user ( `\message`, `\errmessage` ).
///
/// §211
pub const MESSAGE: i32 = 58;

/// The smallest code that can follow `\the`.
///
/// §211
pub const MIN_INTERNAL: i32 = 68;

/// Math kern ( `\mkern` ).
///
/// §211
pub const MKERN: i32 = 30;

/// Math glue ( `\mskip` ).
///
/// §211
pub const MSKIP: i32 = 28;

/// Multiply a register or parameter ( `\multiply` ).
///
/// §212
pub const MULTIPLY: i32 = 91;

/// Conditional math glue ( `\nonscript` ).
///
/// §211
pub const NON_SCRIPT: i32 = 55;

/// Temporary escape from alignment ( `\noalign` ).
///
/// §211
pub const NO_ALIGN: i32 = 34;

/// Suppress boundary ligatures ( `\noboundary` ).
///
/// §211
pub const NO_BOUNDARY: i32 = 65;

/// Special nonexpansion ( `\noexpand` ).
///
/// §213
pub const NO_EXPAND: i32 = 103;

/// Omit alignment template ( `\omit` ).
///
/// §211
pub const OMIT: i32 = 63;

/// None of the special character types.
///
/// §210
pub const OTHER_CHAR: i32 = 12;

/// Non-long, outer control sequence.
///
/// §213
pub const OUTER_CALL: i32 = 113;

/// Output a macro parameter.
///
/// §210
pub const OUT_PARAM: i32 = 5;

/// End of paragraph ( `\par` ).
///
/// §210
pub const PAR_END: i32 = 13;

/// Qualify a definition ( `\global`, `\long`, `\outer` ).
///
/// §212
pub const PREFIX: i32 = 93;

/// Square root and similar signs ( `\radical` ).
///
/// §211
pub const RADICAL: i32 = 66;

/// Read into a control sequence ( `\read` ).
///
/// §212
pub const READ_TO_CS: i32 = 96;

/// Internal register ( `\count`, `\dimen`, etc. ).
///
/// §212
pub const REGISTER: i32 = 89;

/// Do nothing ( `\relax` ).
///
/// §210
pub const RELAX: i32 = 0;

/// Nullify last item ( `\unpenalty`, `\unkern`, `\unskip` ).
///
/// §211
pub const REMOVE_ITEM: i32 = 25;

/// Ending of a group ( `}` ).
///
/// §210
pub const RIGHT_BRACE: i32 = 2;

/// Specify state info ( `\spacefactor`, `\prevdepth` ).
///
/// §212
pub const SET_AUX: i32 = 79;

/// Set a box ( `\setbox` ).
///
/// §212
pub const SET_BOX: i32 = 98;

/// Change dimension of box ( `\wd`, `\ht`, `\dp` ).
///
/// §212
pub const SET_BOX_DIMEN: i32 = 83;

/// Set current font ( font identifiers ).
///
/// §212
pub const SET_FONT: i32 = 87;

/// Define level of interaction ( `\batchmode`, etc. ).
///
/// §212
pub const SET_INTERACTION: i32 = 100;

/// Specify state info ( `\pagegoal`, etc. ).
///
/// §212
pub const SET_PAGE_DIMEN: i32 = 81;

/// Specify state info ( `\deadcycles`, `\insertpenalties` ).
///
/// §212
pub const SET_PAGE_INT: i32 = 82;

/// Specify state info ( `\prevgraf` ).
///
/// §212
pub const SET_PREV_GRAF: i32 = 80;

/// Specify fancy paragraph shape ( `\parshape` ).
///
/// §212
pub const SET_SHAPE: i32 = 84;

/// The equivalent points to a parshape specification.
///
/// §213
pub const SHAPE_REF: i32 = 118;

/// Code definition ( `\chardef`, `\countdef`, etc. ).
///
/// §212
pub const SHORTHAND_DEF: i32 = 95;

/// Characters equivalent to blank space ( ).
///
/// §210
pub const SPACER: i32 = 10;

/// Begin paragraph ( `\indent`, `\noindent` ).
///
/// §211
pub const START_PAR: i32 = 43;

/// End of job ( `\end`, `\dump` ).
///
/// §210
pub const STOP: i32 = 14;

/// Subscript ( `_` ).
///
/// §210
pub const SUB_MARK: i32 = 8;

/// Superscript ( `^` ).
///
/// §210
pub const SUP_MARK: i32 = 7;

/// Alignment delimiter ( `&`, `\span` ).
///
/// §210
pub const TAB_MARK: i32 = 4;

/// Expand an internal quantity ( `\the` ).
///
/// §213
pub const THE: i32 = 109;

/// Token list register ( `\toks` ).
///
/// §212
pub const TOKS_REGISTER: i32 = 71;

/// Inserted mark ( `\topmark`, etc. ).
///
/// §213
pub const TOP_BOT_MARK: i32 = 110;

/// Initial state of most [`eq_type`] fields.
///
/// §213
///
/// [`eq_type`]: crate::equivalents::Equivalents::eq_type
pub const UNDEFINED_CS: i32 = 101;

/// Unglue a box ( `\unhbox`, `\unhcopy` ).
///
/// §211
pub const UN_HBOX: i32 = 23;

/// Unglue a box ( `\unvbox`, `\unvcopy` ).
///
/// §211
pub const UN_VBOX: i32 = 24;

/// Vlist inserted in enclosing paragraph ( `\vadjust` ).
///
/// §211
pub const VADJUST: i32 = 38;

/// Vertical table alignment ( `\valign` ).
///
/// §211
pub const VALIGN: i32 = 33;

/// Vertically center a vbox ( `\vcenter` ).
///
/// §211
pub const VCENTER: i32 = 56;

/// Vertical motion ( `\raise`, `\lower` ).
///
/// §211
pub const VMOVE: i32 = 22;

/// Vertical rule ( `\vrule` ).
///
/// §211
pub const VRULE: i32 = 35;

/// Vertical glue ( `\vskip`, `\vfil`, etc. ).
///
/// §211
pub const VSKIP: i32 = 27;

/// Peek inside of TeX ( `\show`, `\showbox`, etc. ).
///
/// §211
pub const XRAY: i32 = 19;

/// # The command codes, and how commands are shown
///
/// See [`commands`](crate::commands).
impl Tex {
    /// The `print_cmd_chr` routine prints a symbolic interpretation of a
    /// command code and its modifier. This is used in certain ‘`You can't`’
    /// error messages, and in the implementation of diagnostic routines like
    /// `\show`.
    ///
    /// The body of `print_cmd_chr` is a rather tedious listing of print
    /// commands, and most of it is essentially an inverse to the [`primitive`]
    /// routine that enters a TeX primitive into [`eqtb`]. Therefore much of
    /// this procedure appears elsewhere in the program,
    /// together with the corresponding [`primitive`] calls.
    ///
    /// §301
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`primitive`]: crate::Tex::primitive
    pub fn print_cmd_chr(&mut self, mut cmd: i32, mut chr_code: i32) {
        match cmd {
            LEFT_BRACE => {
                self.print(556);
                self.print(chr_code);
            }
            RIGHT_BRACE => {
                self.print(557);
                self.print(chr_code);
            }
            MATH_SHIFT => {
                self.print(558);
                self.print(chr_code);
            }
            MAC_PARAM => {
                self.print(559);
                self.print(chr_code);
            }
            SUP_MARK => {
                self.print(560);
                self.print(chr_code);
            }
            SUB_MARK => {
                self.print(561);
                self.print(chr_code);
            }
            ENDV => {
                self.print(562);
            }
            SPACER => {
                self.print(563);
                self.print(chr_code);
            }
            LETTER => {
                self.print(564);
                self.print(chr_code);
            }
            OTHER_CHAR => {
                self.print(565);
                self.print(chr_code);
            }
            ASSIGN_GLUE | ASSIGN_MU_GLUE => {
                if chr_code < SKIP_BASE {
                    self.print_skip_param(chr_code - GLUE_BASE);
                } else if chr_code < MU_SKIP_BASE {
                    self.print_esc(394);
                    self.print_int(chr_code - SKIP_BASE);
                } else {
                    self.print_esc(395);
                    self.print_int(chr_code - MU_SKIP_BASE);
                };
            }
            ASSIGN_TOKS => {
                if chr_code >= TOKS_BASE {
                    self.print_esc(406);
                    self.print_int(chr_code - TOKS_BASE);
                } else {
                    match chr_code {
                        OUTPUT_ROUTINE_LOC => {
                            self.print_esc(397);
                        }
                        EVERY_PAR_LOC => {
                            self.print_esc(398);
                        }
                        EVERY_MATH_LOC => {
                            self.print_esc(399);
                        }
                        EVERY_DISPLAY_LOC => {
                            self.print_esc(400);
                        }
                        EVERY_HBOX_LOC => {
                            self.print_esc(401);
                        }
                        EVERY_VBOX_LOC => {
                            self.print_esc(402);
                        }
                        EVERY_JOB_LOC => {
                            self.print_esc(403);
                        }
                        EVERY_CR_LOC => {
                            self.print_esc(404);
                        }
                        _ => {
                            self.print_esc(405);
                        }
                    };
                };
            }
            ASSIGN_INT => {
                if chr_code < COUNT_BASE {
                    self.print_param(chr_code - INT_BASE);
                } else {
                    self.print_esc(475);
                    self.print_int(chr_code - COUNT_BASE);
                };
            }
            ASSIGN_DIMEN => {
                if chr_code < SCALED_BASE {
                    self.print_length_param(chr_code - DIMEN_BASE);
                } else {
                    self.print_esc(499);
                    self.print_int(chr_code - SCALED_BASE);
                };
            }
            ACCENT => {
                self.print_esc(507);
            }
            ADVANCE => {
                self.print_esc(508);
            }
            AFTER_ASSIGNMENT => {
                self.print_esc(509);
            }
            AFTER_GROUP => {
                self.print_esc(510);
            }
            ASSIGN_FONT_DIMEN => {
                self.print_esc(518);
            }
            BEGIN_GROUP => {
                self.print_esc(511);
            }
            BREAK_PENALTY => {
                self.print_esc(530);
            }
            CHAR_NUM => {
                self.print_esc(512);
            }
            CS_NAME => {
                self.print_esc(503);
            }
            DEF_FONT => {
                self.print_esc(517);
            }
            DELIM_NUM => {
                self.print_esc(513);
            }
            DIVIDE => {
                self.print_esc(514);
            }
            END_CS_NAME => {
                self.print_esc(504);
            }
            END_GROUP => {
                self.print_esc(515);
            }
            EX_SPACE => {
                self.print_esc(32);
            }
            EXPAND_AFTER => {
                self.print_esc(516);
            }
            HALIGN => {
                self.print_esc(519);
            }
            HRULE => {
                self.print_esc(520);
            }
            IGNORE_SPACES => {
                self.print_esc(521);
            }
            INSERT => {
                self.print_esc(329);
            }
            ITAL_CORR => {
                self.print_esc(47);
            }
            MARK => {
                self.print_esc(350);
            }
            MATH_ACCENT => {
                self.print_esc(522);
            }
            MATH_CHAR_NUM => {
                self.print_esc(523);
            }
            MATH_CHOICE => {
                self.print_esc(524);
            }
            MULTIPLY => {
                self.print_esc(525);
            }
            NO_ALIGN => {
                self.print_esc(526);
            }
            NO_BOUNDARY => {
                self.print_esc(527);
            }
            NO_EXPAND => {
                self.print_esc(528);
            }
            NON_SCRIPT => {
                self.print_esc(334);
            }
            OMIT => {
                self.print_esc(529);
            }
            RADICAL => {
                self.print_esc(532);
            }
            READ_TO_CS => {
                self.print_esc(533);
            }
            RELAX => {
                self.print_esc(534);
            }
            SET_BOX => {
                self.print_esc(535);
            }
            SET_PREV_GRAF => {
                self.print_esc(531);
            }
            SET_SHAPE => {
                self.print_esc(407);
            }
            THE => {
                self.print_esc(536);
            }
            TOKS_REGISTER => {
                self.print_esc(406);
            }
            VADJUST => {
                self.print_esc(351);
            }
            VALIGN => {
                self.print_esc(537);
            }
            VCENTER => {
                self.print_esc(538);
            }
            VRULE => {
                self.print_esc(539);
            }
            PAR_END => {
                self.print_esc(596);
            }
            INPUT => {
                if chr_code == 0 {
                    self.print_esc(628);
                } else {
                    self.print_esc(629);
                };
            }
            TOP_BOT_MARK => {
                match chr_code {
                    FIRST_MARK_CODE => {
                        self.print_esc(631);
                    }
                    BOT_MARK_CODE => {
                        self.print_esc(632);
                    }
                    SPLIT_FIRST_MARK_CODE => {
                        self.print_esc(633);
                    }
                    SPLIT_BOT_MARK_CODE => {
                        self.print_esc(634);
                    }
                    _ => {
                        self.print_esc(630);
                    }
                };
            }
            REGISTER => {
                if chr_code == INT_VAL {
                    self.print_esc(475);
                } else if chr_code == DIMEN_VAL {
                    self.print_esc(499);
                } else if chr_code == GLUE_VAL {
                    self.print_esc(394);
                } else {
                    self.print_esc(395);
                };
            }
            SET_AUX => {
                if chr_code == VMODE {
                    self.print_esc(668);
                } else {
                    self.print_esc(667);
                };
            }
            SET_PAGE_INT => {
                if chr_code == 0 {
                    self.print_esc(669);
                } else {
                    self.print_esc(670);
                };
            }
            SET_BOX_DIMEN => {
                if chr_code == WIDTH_OFFSET {
                    self.print_esc(671);
                } else if chr_code == HEIGHT_OFFSET {
                    self.print_esc(672);
                } else {
                    self.print_esc(673);
                };
            }
            LAST_ITEM => {
                match chr_code {
                    INT_VAL => {
                        self.print_esc(674);
                    }
                    DIMEN_VAL => {
                        self.print_esc(675);
                    }
                    GLUE_VAL => {
                        self.print_esc(676);
                    }
                    INPUT_LINE_NO_CODE => {
                        self.print_esc(677);
                    }
                    _ => {
                        self.print_esc(678);
                    }
                };
            }
            CONVERT => {
                match chr_code {
                    NUMBER_CODE => {
                        self.print_esc(734);
                    }
                    ROMAN_NUMERAL_CODE => {
                        self.print_esc(735);
                    }
                    STRING_CODE => {
                        self.print_esc(736);
                    }
                    MEANING_CODE => {
                        self.print_esc(737);
                    }
                    FONT_NAME_CODE => {
                        self.print_esc(738);
                    }
                    _ => {
                        self.print_esc(739);
                    }
                };
            }
            IF_TEST => {
                match chr_code {
                    IF_CAT_CODE => {
                        self.print_esc(757);
                    }
                    IF_INT_CODE => {
                        self.print_esc(758);
                    }
                    IF_DIM_CODE => {
                        self.print_esc(759);
                    }
                    IF_ODD_CODE => {
                        self.print_esc(760);
                    }
                    IF_VMODE_CODE => {
                        self.print_esc(761);
                    }
                    IF_HMODE_CODE => {
                        self.print_esc(762);
                    }
                    IF_MMODE_CODE => {
                        self.print_esc(763);
                    }
                    IF_INNER_CODE => {
                        self.print_esc(764);
                    }
                    IF_VOID_CODE => {
                        self.print_esc(765);
                    }
                    IF_HBOX_CODE => {
                        self.print_esc(766);
                    }
                    IF_VBOX_CODE => {
                        self.print_esc(767);
                    }
                    IFX_CODE => {
                        self.print_esc(768);
                    }
                    IF_EOF_CODE => {
                        self.print_esc(769);
                    }
                    IF_TRUE_CODE => {
                        self.print_esc(770);
                    }
                    IF_FALSE_CODE => {
                        self.print_esc(771);
                    }
                    IF_CASE_CODE => {
                        self.print_esc(772);
                    }
                    _ => {
                        self.print_esc(756);
                    }
                };
            }
            FI_OR_ELSE => {
                if chr_code == FI_CODE {
                    self.print_esc(773);
                } else if chr_code == OR_CODE {
                    self.print_esc(774);
                } else {
                    self.print_esc(775);
                };
            }
            TAB_MARK => {
                if chr_code == SPAN_CODE {
                    self.print_esc(900);
                } else {
                    self.print(904);
                    self.print(chr_code);
                };
            }
            CAR_RET => {
                if chr_code == CR_CODE {
                    self.print_esc(901);
                } else {
                    self.print_esc(902);
                };
            }
            SET_PAGE_DIMEN => {
                match chr_code {
                    0 => {
                        self.print_esc(972);
                    }
                    1 => {
                        self.print_esc(973);
                    }
                    2 => {
                        self.print_esc(974);
                    }
                    3 => {
                        self.print_esc(975);
                    }
                    4 => {
                        self.print_esc(976);
                    }
                    5 => {
                        self.print_esc(977);
                    }
                    6 => {
                        self.print_esc(978);
                    }
                    _ => {
                        self.print_esc(979);
                    }
                };
            }
            STOP => {
                if chr_code == 1 {
                    self.print_esc(1028);
                } else {
                    self.print_esc(1027);
                };
            }
            HSKIP => {
                match chr_code {
                    SKIP_CODE => {
                        self.print_esc(1029);
                    }
                    FIL_CODE => {
                        self.print_esc(1030);
                    }
                    FILL_CODE => {
                        self.print_esc(1031);
                    }
                    SS_CODE => {
                        self.print_esc(1032);
                    }
                    _ => {
                        self.print_esc(1033);
                    }
                };
            }
            VSKIP => {
                match chr_code {
                    SKIP_CODE => {
                        self.print_esc(1034);
                    }
                    FIL_CODE => {
                        self.print_esc(1035);
                    }
                    FILL_CODE => {
                        self.print_esc(1036);
                    }
                    SS_CODE => {
                        self.print_esc(1037);
                    }
                    _ => {
                        self.print_esc(1038);
                    }
                };
            }
            MSKIP => {
                self.print_esc(335);
            }
            KERN => {
                self.print_esc(339);
            }
            MKERN => {
                self.print_esc(341);
            }
            HMOVE => {
                if chr_code == 1 {
                    self.print_esc(1056);
                } else {
                    self.print_esc(1057);
                };
            }
            VMOVE => {
                if chr_code == 1 {
                    self.print_esc(1058);
                } else {
                    self.print_esc(1059);
                };
            }
            MAKE_BOX => {
                match chr_code {
                    BOX_CODE => {
                        self.print_esc(408);
                    }
                    COPY_CODE => {
                        self.print_esc(1060);
                    }
                    LAST_BOX_CODE => {
                        self.print_esc(1061);
                    }
                    VSPLIT_CODE => {
                        self.print_esc(967);
                    }
                    VTOP_CODE => {
                        self.print_esc(1062);
                    }
                    5 => {
                        self.print_esc(969);
                    }
                    _ => {
                        self.print_esc(1063);
                    }
                };
            }
            LEADER_SHIP => {
                if chr_code == A_LEADERS {
                    self.print_esc(1065);
                } else if chr_code == C_LEADERS {
                    self.print_esc(1066);
                } else if chr_code == X_LEADERS {
                    self.print_esc(1067);
                } else {
                    self.print_esc(1064);
                };
            }
            START_PAR => {
                if chr_code == 0 {
                    self.print_esc(1083);
                } else {
                    self.print_esc(1082);
                };
            }
            REMOVE_ITEM => {
                if chr_code == GLUE_NODE {
                    self.print_esc(1094);
                } else if chr_code == KERN_NODE {
                    self.print_esc(1093);
                } else {
                    self.print_esc(1092);
                };
            }
            UN_HBOX => {
                if chr_code == COPY_CODE {
                    self.print_esc(1096);
                } else {
                    self.print_esc(1095);
                };
            }
            UN_VBOX => {
                if chr_code == COPY_CODE {
                    self.print_esc(1098);
                } else {
                    self.print_esc(1097);
                };
            }
            DISCRETIONARY => {
                if chr_code == 1 {
                    self.print_esc(45);
                } else {
                    self.print_esc(348);
                };
            }
            EQ_NO => {
                if chr_code == 1 {
                    self.print_esc(1130);
                } else {
                    self.print_esc(1129);
                };
            }
            MATH_COMP => {
                match chr_code {
                    ORD_NOAD => {
                        self.print_esc(868);
                    }
                    OP_NOAD => {
                        self.print_esc(869);
                    }
                    BIN_NOAD => {
                        self.print_esc(870);
                    }
                    REL_NOAD => {
                        self.print_esc(871);
                    }
                    OPEN_NOAD => {
                        self.print_esc(872);
                    }
                    CLOSE_NOAD => {
                        self.print_esc(873);
                    }
                    PUNCT_NOAD => {
                        self.print_esc(874);
                    }
                    INNER_NOAD => {
                        self.print_esc(875);
                    }
                    UNDER_NOAD => {
                        self.print_esc(877);
                    }
                    _ => {
                        self.print_esc(876);
                    }
                };
            }
            LIMIT_SWITCH => {
                if chr_code == LIMITS {
                    self.print_esc(880);
                } else if chr_code == NO_LIMITS {
                    self.print_esc(881);
                } else {
                    self.print_esc(1131);
                };
            }
            MATH_STYLE => {
                self.print_style(chr_code);
            }
            ABOVE => {
                match chr_code {
                    OVER_CODE => {
                        self.print_esc(1150);
                    }
                    ATOP_CODE => {
                        self.print_esc(1151);
                    }
                    3 => {
                        self.print_esc(1152);
                    }
                    4 => {
                        self.print_esc(1153);
                    }
                    5 => {
                        self.print_esc(1154);
                    }
                    _ => {
                        self.print_esc(1149);
                    }
                };
            }
            LEFT_RIGHT => {
                if chr_code == LEFT_NOAD {
                    self.print_esc(878);
                } else {
                    self.print_esc(879);
                };
            }
            PREFIX => {
                if chr_code == 1 {
                    self.print_esc(1173);
                } else if chr_code == 2 {
                    self.print_esc(1174);
                } else {
                    self.print_esc(1175);
                };
            }
            DEF => {
                if chr_code == 0 {
                    self.print_esc(1176);
                } else if chr_code == 1 {
                    self.print_esc(1177);
                } else if chr_code == 2 {
                    self.print_esc(1178);
                } else {
                    self.print_esc(1179);
                };
            }
            LET => {
                if chr_code != NORMAL {
                    self.print_esc(1194);
                } else {
                    self.print_esc(1193);
                };
            }
            SHORTHAND_DEF => {
                match chr_code {
                    CHAR_DEF_CODE => {
                        self.print_esc(1195);
                    }
                    MATH_CHAR_DEF_CODE => {
                        self.print_esc(1196);
                    }
                    COUNT_DEF_CODE => {
                        self.print_esc(1197);
                    }
                    DIMEN_DEF_CODE => {
                        self.print_esc(1198);
                    }
                    SKIP_DEF_CODE => {
                        self.print_esc(1199);
                    }
                    MU_SKIP_DEF_CODE => {
                        self.print_esc(1200);
                    }
                    _ => {
                        self.print_esc(1201);
                    }
                };
            }
            CHAR_GIVEN => {
                self.print_esc(512);
                self.print_hex(chr_code);
            }
            MATH_GIVEN => {
                self.print_esc(523);
                self.print_hex(chr_code);
            }
            DEF_CODE => {
                if chr_code == CAT_CODE_BASE {
                    self.print_esc(414);
                } else if chr_code == MATH_CODE_BASE {
                    self.print_esc(418);
                } else if chr_code == LC_CODE_BASE {
                    self.print_esc(415);
                } else if chr_code == UC_CODE_BASE {
                    self.print_esc(416);
                } else if chr_code == SF_CODE_BASE {
                    self.print_esc(417);
                } else {
                    self.print_esc(476);
                };
            }
            DEF_FAMILY => {
                self.print_size(chr_code - MATH_FONT_BASE);
            }
            HYPH_DATA => {
                if chr_code == 1 {
                    self.print_esc(955);
                } else {
                    self.print_esc(943);
                };
            }
            ASSIGN_FONT_INT => {
                if chr_code == 0 {
                    self.print_esc(1219);
                } else {
                    self.print_esc(1220);
                };
            }
            SET_FONT => {
                self.print(1228);
                self.slow_print(self.fonts.font_name[chr_code as usize]);
                if self.fonts.font_size[chr_code as usize]
                    != self.fonts.font_dsize[chr_code as usize]
                {
                    self.print(740);
                    self.print_scaled(self.fonts.font_size[chr_code as usize]);
                    self.print(396);
                }
            }
            SET_INTERACTION => {
                match chr_code {
                    BATCH_MODE => {
                        self.print_esc(274);
                    }
                    NONSTOP_MODE => {
                        self.print_esc(275);
                    }
                    SCROLL_MODE => {
                        self.print_esc(276);
                    }
                    _ => {
                        self.print_esc(1229);
                    }
                };
            }
            IN_STREAM => {
                if chr_code == 0 {
                    self.print_esc(1231);
                } else {
                    self.print_esc(1230);
                };
            }
            MESSAGE => {
                if chr_code == 0 {
                    self.print_esc(1232);
                } else {
                    self.print_esc(1233);
                };
            }
            CASE_SHIFT => {
                if chr_code == LC_CODE_BASE {
                    self.print_esc(1239);
                } else {
                    self.print_esc(1240);
                };
            }
            XRAY => {
                match chr_code {
                    SHOW_BOX_CODE => {
                        self.print_esc(1242);
                    }
                    SHOW_THE_CODE => {
                        self.print_esc(1243);
                    }
                    SHOW_LISTS_CODE => {
                        self.print_esc(1244);
                    }
                    _ => {
                        self.print_esc(1241);
                    }
                };
            }
            UNDEFINED_CS => {
                self.print(1251);
            }
            CALL => {
                self.print(1252);
            }
            LONG_CALL => {
                self.print_esc(1253);
            }
            OUTER_CALL => {
                self.print_esc(1254);
            }
            LONG_OUTER_CALL => {
                self.print_esc(1173);
                self.print_esc(1254);
            }
            END_TEMPLATE => {
                self.print_esc(1255);
            }
            EXTENSION => {
                match chr_code {
                    OPEN_NODE => {
                        self.print_esc(1287);
                    }
                    WRITE_NODE => {
                        self.print_esc(593);
                    }
                    CLOSE_NODE => {
                        self.print_esc(1288);
                    }
                    SPECIAL_NODE => {
                        self.print_esc(1289);
                    }
                    IMMEDIATE_CODE => {
                        self.print_esc(1290);
                    }
                    SET_LANGUAGE_CODE => {
                        self.print_esc(1291);
                    }
                    _ => {
                        self.print(1292);
                    }
                };
            }
            _ => {
                self.print(566);
            }
        };
    }

    /// Here is a procedure that displays the current command.
    ///
    /// §302
    pub fn show_cur_cmd_chr(&mut self) {
        self.begin_diagnostic();
        self.print_nl(123);
        if self.modes.mode() != self.modes.shown_mode {
            self.print_mode(self.modes.mode());
            self.print(567);
            self.modes.shown_mode = self.modes.mode();
        }
        self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
        self.print_char(125);
        self.end_diagnostic(false);
    }
}
