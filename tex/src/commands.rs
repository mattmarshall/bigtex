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
use crate::strings::StrNumber;
use crate::errors::{BATCH_MODE, Interaction, NONSTOP_MODE, SCROLL_MODE};
use crate::memory::nodes::{
    A_LEADERS, C_LEADERS, GLUE_NODE, HEIGHT_OFFSET, KERN_NODE, NORMAL, Type, WIDTH_OFFSET,
    X_LEADERS,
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
use crate::input::scan::{CurValLevel, DIMEN_VAL, GLUE_VAL, INPUT_LINE_NO_CODE, INT_VAL};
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
use pascal_rt::code;

/// Generalized fraction ( `\above`, `\atop`, etc. ).
///
/// §211
pub const ABOVE: CurCmd = CurCmd(52);

/// Attach accent in text ( `\accent` ).
///
/// §211
pub const ACCENT: CurCmd = CurCmd(45);

/// Characters that invoke macros ( `~` ).
///
/// §210
pub const ACTIVE_CHAR: CurCmd = CurCmd(13);

/// Advance a register or parameter ( `\advance` ).
///
/// §212
pub const ADVANCE: CurCmd = CurCmd(90);

/// Save till assignment is done ( `\afterassignment` ).
///
/// §211
pub const AFTER_ASSIGNMENT: CurCmd = CurCmd(40);

/// Save till group is done ( `\aftergroup` ).
///
/// §211
pub const AFTER_GROUP: CurCmd = CurCmd(41);

/// User-defined length ( `\hsize`, etc. ).
///
/// §212
pub const ASSIGN_DIMEN: CurCmd = CurCmd(74);

/// User-defined font dimension ( `\fontdimen` ).
///
/// §212
pub const ASSIGN_FONT_DIMEN: CurCmd = CurCmd(77);

/// User-defined font integer ( `\hyphenchar`, `\skewchar` ).
///
/// §212
pub const ASSIGN_FONT_INT: CurCmd = CurCmd(78);

/// User-defined glue ( `\baselineskip`, etc. ).
///
/// §212
pub const ASSIGN_GLUE: CurCmd = CurCmd(75);

/// User-defined integer ( `\tolerance`, `\day`, etc. ).
///
/// §212
pub const ASSIGN_INT: CurCmd = CurCmd(73);

/// User-defined muglue ( `\thinmuskip`, etc. ).
///
/// §212
pub const ASSIGN_MU_GLUE: CurCmd = CurCmd(76);

/// Special token list ( `\output`, `\everypar`, etc. ).
///
/// §212
pub const ASSIGN_TOKS: CurCmd = CurCmd(72);

/// Begin local grouping ( `\begingroup` ).
///
/// §211
pub const BEGIN_GROUP: CurCmd = CurCmd(61);

/// The equivalent points to a box node, or is `null`.
///
/// §213
pub const BOX_REF: CurCmd = CurCmd(119);

/// Additional badness ( `\penalty` ).
///
/// §211
pub const BREAK_PENALTY: CurCmd = CurCmd(42);

/// Non-long, non-outer control sequence.
///
/// §213
pub const CALL: CurCmd = CurCmd(111);

/// End of line ( [`carriage_return`], `\cr`, `\crcr` ).
///
/// §210
///
/// [`carriage_return`]: crate::strings::chars::CARRIAGE_RETURN
pub const CAR_RET: CurCmd = CurCmd(5);

/// Force specific case ( `\lowercase`, `\uppercase` ).
///
/// §211
pub const CASE_SHIFT: CurCmd = CurCmd(57);

/// Character code defined by `\chardef`.
///
/// §211
pub const CHAR_GIVEN: CurCmd = CurCmd(68);

/// Character specified numerically ( `\char` ).
///
/// §211
pub const CHAR_NUM: CurCmd = CurCmd(16);

/// Characters that introduce comments ( `%` ).
///
/// §210
pub const COMMENT: CurCmd = CurCmd(14);

/// Convert to text ( `\number`, `\string`, etc. ).
///
/// §213
pub const CONVERT: CurCmd = CurCmd(108);

/// Make a control sequence from tokens ( `\csname` ).
///
/// §213
pub const CS_NAME: CurCmd = CurCmd(107);

/// The equivalent is simply a halfword number.
///
/// §213
pub const DATA: CurCmd = CurCmd(120);

/// Macro definition ( `\def`, `\gdef`, `\xdef`, `\edef` ).
///
/// §212
pub const DEF: CurCmd = CurCmd(97);

/// Define a character code ( `\catcode`, etc. ).
///
/// §212
pub const DEF_CODE: CurCmd = CurCmd(85);

/// Declare math fonts ( `\textfont`, etc. ).
///
/// §212
pub const DEF_FAMILY: CurCmd = CurCmd(86);

/// Define a font file ( `\font` ).
///
/// §212
pub const DEF_FONT: CurCmd = CurCmd(88);

/// Specify delimiter numerically ( `\delimiter` ).
///
/// §210
pub const DELIM_NUM: CurCmd = CurCmd(15);

/// Discretionary texts ( `\-`, `\discretionary` ).
///
/// §211
pub const DISCRETIONARY: CurCmd = CurCmd(47);

/// Divide a register or parameter ( `\divide` ).
///
/// §212
pub const DIVIDE: CurCmd = CurCmd(92);

/// The following token was marked by `\noexpand`.
///
/// §213
pub const DONT_EXPAND: CurCmd = CurCmd(116);

/// End of `⟨v_j⟩` list in alignment template.
///
/// §210
pub const ENDV: CurCmd = CurCmd(9);

/// End control sequence ( `\endcsname` ).
///
/// §211
pub const END_CS_NAME: CurCmd = CurCmd(67);

/// End local grouping ( `\endgroup` ).
///
/// §211
pub const END_GROUP: CurCmd = CurCmd(62);

/// End of parameters to macro.
///
/// §210
pub const END_MATCH: i32 = 14;

/// End of an alignment template.
///
/// §213
pub const END_TEMPLATE: CurCmd = CurCmd(115);

/// Equation number ( `\eqno`, `\leqno` ).
///
/// §211
pub const EQ_NO: CurCmd = CurCmd(48);

/// Escape delimiter (called `\` in *The TeXbook*).
///
/// §210
pub const ESCAPE: CurCmd = CurCmd(0);

/// Special expansion ( `\expandafter` ).
///
/// §213
pub const EXPAND_AFTER: CurCmd = CurCmd(102);

/// Extensions to TeX ( `\write`, `\special`, etc. ).
///
/// §211
pub const EXTENSION: CurCmd = CurCmd(59);

/// Explicit space ( `\` ).
///
/// §211
pub const EX_SPACE: CurCmd = CurCmd(64);

/// Delimiters for conditionals ( `\else`, etc. ).
///
/// §213
pub const FI_OR_ELSE: CurCmd = CurCmd(106);

/// The equivalent points to a glue specification.
///
/// §213
pub const GLUE_REF: CurCmd = CurCmd(117);

/// Horizontal table alignment ( `\halign` ).
///
/// §211
pub const HALIGN: CurCmd = CurCmd(32);

/// Horizontal motion ( `\moveleft`, `\moveright` ).
///
/// §211
pub const HMOVE: CurCmd = CurCmd(21);

/// Horizontal rule ( `\hrule` ).
///
/// §211
pub const HRULE: CurCmd = CurCmd(36);

/// Horizontal glue ( `\hskip`, `\hfil`, etc. ).
///
/// §211
pub const HSKIP: CurCmd = CurCmd(26);

/// Hyphenation data ( `\hyphenation`, `\patterns` ).
///
/// §212
pub const HYPH_DATA: CurCmd = CurCmd(99);

/// Conditional text ( `\if`, `\ifcase`, etc. ).
///
/// §213
pub const IF_TEST: CurCmd = CurCmd(105);

/// Characters to ignore ( `^^@` ).
///
/// §210
pub const IGNORE: CurCmd = CurCmd(9);

/// Gobble [`spacer`] tokens ( `\ignorespaces` ).
///
/// §211
///
/// [`spacer`]: crate::commands::SPACER
pub const IGNORE_SPACES: CurCmd = CurCmd(39);

/// Input a source file ( `\input`, `\endinput` ).
///
/// §213
pub const INPUT: CurCmd = CurCmd(104);

/// Vlist inserted in box ( `\insert` ).
///
/// §211
pub const INSERT: CurCmd = CurCmd(37);

/// Characters that shouldn’t appear ( `^^?` ).
///
/// §210
pub const INVALID_CHAR: CurCmd = CurCmd(15);

/// Files for reading ( `\openin`, `\closein` ).
///
/// §211
pub const IN_STREAM: CurCmd = CurCmd(60);

/// Italic correction ( `\/` ).
///
/// §211
pub const ITAL_CORR: CurCmd = CurCmd(44);

/// Fixed space ( `\kern` ).
///
/// §211
pub const KERN: CurCmd = CurCmd(29);

/// Most recent item ( `\lastpenalty`, `\lastkern`, `\lastskip` ).
///
/// §211
pub const LAST_ITEM: CurCmd = CurCmd(70);

/// Use a box ( `\shipout`, `\leaders`, etc. ).
///
/// §211
pub const LEADER_SHIP: CurCmd = CurCmd(31);

/// Beginning of a group ( `{` ).
///
/// §210
pub const LEFT_BRACE: CurCmd = CurCmd(1);

/// Variable delimiter ( `\left`, `\right` ).
///
/// §211
pub const LEFT_RIGHT: CurCmd = CurCmd(49);

/// Assign a command code ( `\let`, `\futurelet` ).
///
/// §212
pub const LET: CurCmd = CurCmd(94);

/// Characters regarded as letters ( `A..Z`, `a..z` ).
///
/// §210
pub const LETTER: CurCmd = CurCmd(11);

/// Diddle limit conventions ( `\displaylimits`, etc. ).
///
/// §211
pub const LIMIT_SWITCH: CurCmd = CurCmd(51);

/// Long, non-outer control sequence.
///
/// §213
pub const LONG_CALL: CurCmd = CurCmd(112);

/// Long, outer control sequence.
///
/// §213
pub const LONG_OUTER_CALL: CurCmd = CurCmd(114);

/// Macro parameter symbol ( `#` ).
///
/// §210
pub const MAC_PARAM: CurCmd = CurCmd(6);

/// Make a box ( `\box`, `\copy`, `\hbox`, etc. ).
///
/// §211
pub const MAKE_BOX: CurCmd = CurCmd(20);

/// Mark definition ( `\mark` ).
///
/// §211
pub const MARK: CurCmd = CurCmd(18);

/// Match a macro parameter.
///
/// §210
pub const MATCH: i32 = 13;

/// Attach accent in math ( `\mathaccent` ).
///
/// §211
pub const MATH_ACCENT: CurCmd = CurCmd(46);

/// Explicit math code ( `\mathchar` ).
///
/// §211
pub const MATH_CHAR_NUM: CurCmd = CurCmd(17);

/// Choice specification ( `\mathchoice` ).
///
/// §211
pub const MATH_CHOICE: CurCmd = CurCmd(54);

/// Component of formula ( `\mathbin`, etc. ).
///
/// §211
pub const MATH_COMP: CurCmd = CurCmd(50);

/// Math code defined by `\mathchardef`.
///
/// §211
pub const MATH_GIVEN: CurCmd = CurCmd(69);

/// Mathematics shift character ( `$` ).
///
/// §210
pub const MATH_SHIFT: CurCmd = CurCmd(3);

/// Style specification ( `\displaystyle`, etc. ).
///
/// §211
pub const MATH_STYLE: CurCmd = CurCmd(53);

/// Largest catcode for individual characters.
///
/// §210
pub const MAX_CHAR_CODE: i32 = 15;

/// The largest command code seen at `big_switch`.
///
/// §212
pub const MAX_COMMAND: CurCmd = CurCmd(100);

/// The largest code that can follow `\the`.
///
/// §212
pub const MAX_INTERNAL: CurCmd = CurCmd(89);

/// Largest command code that can’t be `\global`.
///
/// §211
pub const MAX_NON_PREFIXED_COMMAND: CurCmd = CurCmd(70);

/// Send to user ( `\message`, `\errmessage` ).
///
/// §211
pub const MESSAGE: CurCmd = CurCmd(58);

/// The smallest code that can follow `\the`.
///
/// §211
pub const MIN_INTERNAL: CurCmd = CurCmd(68);

/// Math kern ( `\mkern` ).
///
/// §211
pub const MKERN: CurCmd = CurCmd(30);

/// Math glue ( `\mskip` ).
///
/// §211
pub const MSKIP: CurCmd = CurCmd(28);

/// Multiply a register or parameter ( `\multiply` ).
///
/// §212
pub const MULTIPLY: i32 = 91;

/// Conditional math glue ( `\nonscript` ).
///
/// §211
pub const NON_SCRIPT: CurCmd = CurCmd(55);

/// Temporary escape from alignment ( `\noalign` ).
///
/// §211
pub const NO_ALIGN: CurCmd = CurCmd(34);

/// Suppress boundary ligatures ( `\noboundary` ).
///
/// §211
pub const NO_BOUNDARY: CurCmd = CurCmd(65);

/// Special nonexpansion ( `\noexpand` ).
///
/// §213
pub const NO_EXPAND: CurCmd = CurCmd(103);

/// Omit alignment template ( `\omit` ).
///
/// §211
pub const OMIT: CurCmd = CurCmd(63);

/// None of the special character types.
///
/// §210
pub const OTHER_CHAR: CurCmd = CurCmd(12);

/// Non-long, outer control sequence.
///
/// §213
pub const OUTER_CALL: CurCmd = CurCmd(113);

/// Output a macro parameter.
///
/// §210
pub const OUT_PARAM: i32 = 5;

/// End of paragraph ( `\par` ).
///
/// §210
pub const PAR_END: CurCmd = CurCmd(13);

/// Qualify a definition ( `\global`, `\long`, `\outer` ).
///
/// §212
pub const PREFIX: CurCmd = CurCmd(93);

/// Square root and similar signs ( `\radical` ).
///
/// §211
pub const RADICAL: CurCmd = CurCmd(66);

/// Read into a control sequence ( `\read` ).
///
/// §212
pub const READ_TO_CS: CurCmd = CurCmd(96);

/// Internal register ( `\count`, `\dimen`, etc. ).
///
/// §212
pub const REGISTER: CurCmd = CurCmd(89);

/// Do nothing ( `\relax` ).
///
/// §210
pub const RELAX: CurCmd = CurCmd(0);

/// Nullify last item ( `\unpenalty`, `\unkern`, `\unskip` ).
///
/// §211
pub const REMOVE_ITEM: CurCmd = CurCmd(25);

/// Ending of a group ( `}` ).
///
/// §210
pub const RIGHT_BRACE: CurCmd = CurCmd(2);

/// Specify state info ( `\spacefactor`, `\prevdepth` ).
///
/// §212
pub const SET_AUX: CurCmd = CurCmd(79);

/// Set a box ( `\setbox` ).
///
/// §212
pub const SET_BOX: CurCmd = CurCmd(98);

/// Change dimension of box ( `\wd`, `\ht`, `\dp` ).
///
/// §212
pub const SET_BOX_DIMEN: CurCmd = CurCmd(83);

/// Set current font ( font identifiers ).
///
/// §212
pub const SET_FONT: CurCmd = CurCmd(87);

/// Define level of interaction ( `\batchmode`, etc. ).
///
/// §212
pub const SET_INTERACTION: CurCmd = CurCmd(100);

/// Specify state info ( `\pagegoal`, etc. ).
///
/// §212
pub const SET_PAGE_DIMEN: CurCmd = CurCmd(81);

/// Specify state info ( `\deadcycles`, `\insertpenalties` ).
///
/// §212
pub const SET_PAGE_INT: CurCmd = CurCmd(82);

/// Specify state info ( `\prevgraf` ).
///
/// §212
pub const SET_PREV_GRAF: CurCmd = CurCmd(80);

/// Specify fancy paragraph shape ( `\parshape` ).
///
/// §212
pub const SET_SHAPE: CurCmd = CurCmd(84);

/// The equivalent points to a parshape specification.
///
/// §213
pub const SHAPE_REF: CurCmd = CurCmd(118);

/// Code definition ( `\chardef`, `\countdef`, etc. ).
///
/// §212
pub const SHORTHAND_DEF: CurCmd = CurCmd(95);

/// Characters equivalent to blank space ( ).
///
/// §210
pub const SPACER: CurCmd = CurCmd(10);

/// Begin paragraph ( `\indent`, `\noindent` ).
///
/// §211
pub const START_PAR: CurCmd = CurCmd(43);

/// End of job ( `\end`, `\dump` ).
///
/// §210
pub const STOP: CurCmd = CurCmd(14);

/// Subscript ( `_` ).
///
/// §210
pub const SUB_MARK: i32 = 8;

/// Superscript ( `^` ).
///
/// §210
pub const SUP_MARK: CurCmd = CurCmd(7);

/// Alignment delimiter ( `&`, `\span` ).
///
/// §210
pub const TAB_MARK: CurCmd = CurCmd(4);

/// Expand an internal quantity ( `\the` ).
///
/// §213
pub const THE: CurCmd = CurCmd(109);

/// Token list register ( `\toks` ).
///
/// §212
pub const TOKS_REGISTER: CurCmd = CurCmd(71);

/// Inserted mark ( `\topmark`, etc. ).
///
/// §213
pub const TOP_BOT_MARK: CurCmd = CurCmd(110);

/// Initial state of most [`eq_type`] fields.
///
/// §213
///
/// [`eq_type`]: crate::equivalents::Equivalents::eq_type
pub const UNDEFINED_CS: CurCmd = CurCmd(101);

/// Unglue a box ( `\unhbox`, `\unhcopy` ).
///
/// §211
pub const UN_HBOX: CurCmd = CurCmd(23);

/// Unglue a box ( `\unvbox`, `\unvcopy` ).
///
/// §211
pub const UN_VBOX: CurCmd = CurCmd(24);

/// Vlist inserted in enclosing paragraph ( `\vadjust` ).
///
/// §211
pub const VADJUST: CurCmd = CurCmd(38);

/// Vertical table alignment ( `\valign` ).
///
/// §211
pub const VALIGN: CurCmd = CurCmd(33);

/// Vertically center a vbox ( `\vcenter` ).
///
/// §211
pub const VCENTER: CurCmd = CurCmd(56);

/// Vertical motion ( `\raise`, `\lower` ).
///
/// §211
pub const VMOVE: CurCmd = CurCmd(22);

/// Vertical rule ( `\vrule` ).
///
/// §211
pub const VRULE: CurCmd = CurCmd(35);

/// Vertical glue ( `\vskip`, `\vfil`, etc. ).
///
/// §211
pub const VSKIP: CurCmd = CurCmd(27);

/// Peek inside of TeX ( `\show`, `\showbox`, etc. ).
///
/// §211
pub const XRAY: CurCmd = CurCmd(19);

/// Current command set by `get_next`.
///
/// §300
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurCmd(pub i32);

code!(CurCmd);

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
    pub fn print_cmd_chr(&mut self, mut cmd: CurCmd, mut chr_code: i32) {
        match cmd {
            LEFT_BRACE => {
                self.printer.print(556, &mut self.equivalents, &mut self.strings);
                self.printer.print(chr_code, &mut self.equivalents, &mut self.strings);
            }
            RIGHT_BRACE => {
                self.printer.print(557, &mut self.equivalents, &mut self.strings);
                self.printer.print(chr_code, &mut self.equivalents, &mut self.strings);
            }
            MATH_SHIFT => {
                self.printer.print(558, &mut self.equivalents, &mut self.strings);
                self.printer.print(chr_code, &mut self.equivalents, &mut self.strings);
            }
            MAC_PARAM => {
                self.printer.print(559, &mut self.equivalents, &mut self.strings);
                self.printer.print(chr_code, &mut self.equivalents, &mut self.strings);
            }
            SUP_MARK => {
                self.printer.print(560, &mut self.equivalents, &mut self.strings);
                self.printer.print(chr_code, &mut self.equivalents, &mut self.strings);
            }
            CurCmd(SUB_MARK) => {
                self.printer.print(561, &mut self.equivalents, &mut self.strings);
                self.printer.print(chr_code, &mut self.equivalents, &mut self.strings);
            }
            ENDV => {
                self.printer.print(562, &mut self.equivalents, &mut self.strings);
            }
            SPACER => {
                self.printer.print(563, &mut self.equivalents, &mut self.strings);
                self.printer.print(chr_code, &mut self.equivalents, &mut self.strings);
            }
            LETTER => {
                self.printer.print(564, &mut self.equivalents, &mut self.strings);
                self.printer.print(chr_code, &mut self.equivalents, &mut self.strings);
            }
            OTHER_CHAR => {
                self.printer.print(565, &mut self.equivalents, &mut self.strings);
                self.printer.print(chr_code, &mut self.equivalents, &mut self.strings);
            }
            ASSIGN_GLUE | ASSIGN_MU_GLUE => {
                if chr_code < SKIP_BASE {
                    self.equivalents
                        .print_skip_param(
                            chr_code - GLUE_BASE,
                            &mut self.printer,
                            &mut self.strings,
                        );
                } else if chr_code < MU_SKIP_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(394),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            chr_code - SKIP_BASE,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(395),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            chr_code - MU_SKIP_BASE,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            ASSIGN_TOKS => {
                if chr_code >= TOKS_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(406),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            chr_code - TOKS_BASE,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    match chr_code {
                        OUTPUT_ROUTINE_LOC => {
                            self.printer
                                .print_esc(
                                    StrNumber(397),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        EVERY_PAR_LOC => {
                            self.printer
                                .print_esc(
                                    StrNumber(398),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        EVERY_MATH_LOC => {
                            self.printer
                                .print_esc(
                                    StrNumber(399),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        EVERY_DISPLAY_LOC => {
                            self.printer
                                .print_esc(
                                    StrNumber(400),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        EVERY_HBOX_LOC => {
                            self.printer
                                .print_esc(
                                    StrNumber(401),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        EVERY_VBOX_LOC => {
                            self.printer
                                .print_esc(
                                    StrNumber(402),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        EVERY_JOB_LOC => {
                            self.printer
                                .print_esc(
                                    StrNumber(403),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        EVERY_CR_LOC => {
                            self.printer
                                .print_esc(
                                    StrNumber(404),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        _ => {
                            self.printer
                                .print_esc(
                                    StrNumber(405),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                    };
                };
            }
            ASSIGN_INT => {
                if chr_code < COUNT_BASE {
                    self.equivalents
                        .print_param(
                            chr_code - INT_BASE,
                            &mut self.printer,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(475),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            chr_code - COUNT_BASE,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            ASSIGN_DIMEN => {
                if chr_code < SCALED_BASE {
                    self.equivalents
                        .print_length_param(
                            chr_code - DIMEN_BASE,
                            &mut self.printer,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(499),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(
                            chr_code - SCALED_BASE,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            ACCENT => {
                self.printer
                    .print_esc(StrNumber(507), &mut self.equivalents, &mut self.strings);
            }
            ADVANCE => {
                self.printer
                    .print_esc(StrNumber(508), &mut self.equivalents, &mut self.strings);
            }
            AFTER_ASSIGNMENT => {
                self.printer
                    .print_esc(StrNumber(509), &mut self.equivalents, &mut self.strings);
            }
            AFTER_GROUP => {
                self.printer
                    .print_esc(StrNumber(510), &mut self.equivalents, &mut self.strings);
            }
            ASSIGN_FONT_DIMEN => {
                self.printer
                    .print_esc(StrNumber(518), &mut self.equivalents, &mut self.strings);
            }
            BEGIN_GROUP => {
                self.printer
                    .print_esc(StrNumber(511), &mut self.equivalents, &mut self.strings);
            }
            BREAK_PENALTY => {
                self.printer
                    .print_esc(StrNumber(530), &mut self.equivalents, &mut self.strings);
            }
            CHAR_NUM => {
                self.printer
                    .print_esc(StrNumber(512), &mut self.equivalents, &mut self.strings);
            }
            CS_NAME => {
                self.printer
                    .print_esc(StrNumber(503), &mut self.equivalents, &mut self.strings);
            }
            DEF_FONT => {
                self.printer
                    .print_esc(StrNumber(517), &mut self.equivalents, &mut self.strings);
            }
            DELIM_NUM => {
                self.printer
                    .print_esc(StrNumber(513), &mut self.equivalents, &mut self.strings);
            }
            DIVIDE => {
                self.printer
                    .print_esc(StrNumber(514), &mut self.equivalents, &mut self.strings);
            }
            END_CS_NAME => {
                self.printer
                    .print_esc(StrNumber(504), &mut self.equivalents, &mut self.strings);
            }
            END_GROUP => {
                self.printer
                    .print_esc(StrNumber(515), &mut self.equivalents, &mut self.strings);
            }
            EX_SPACE => {
                self.printer
                    .print_esc(StrNumber(32), &mut self.equivalents, &mut self.strings);
            }
            EXPAND_AFTER => {
                self.printer
                    .print_esc(StrNumber(516), &mut self.equivalents, &mut self.strings);
            }
            HALIGN => {
                self.printer
                    .print_esc(StrNumber(519), &mut self.equivalents, &mut self.strings);
            }
            HRULE => {
                self.printer
                    .print_esc(StrNumber(520), &mut self.equivalents, &mut self.strings);
            }
            IGNORE_SPACES => {
                self.printer
                    .print_esc(StrNumber(521), &mut self.equivalents, &mut self.strings);
            }
            INSERT => {
                self.printer
                    .print_esc(StrNumber(329), &mut self.equivalents, &mut self.strings);
            }
            ITAL_CORR => {
                self.printer
                    .print_esc(StrNumber(47), &mut self.equivalents, &mut self.strings);
            }
            MARK => {
                self.printer
                    .print_esc(StrNumber(350), &mut self.equivalents, &mut self.strings);
            }
            MATH_ACCENT => {
                self.printer
                    .print_esc(StrNumber(522), &mut self.equivalents, &mut self.strings);
            }
            MATH_CHAR_NUM => {
                self.printer
                    .print_esc(StrNumber(523), &mut self.equivalents, &mut self.strings);
            }
            MATH_CHOICE => {
                self.printer
                    .print_esc(StrNumber(524), &mut self.equivalents, &mut self.strings);
            }
            CurCmd(MULTIPLY) => {
                self.printer
                    .print_esc(StrNumber(525), &mut self.equivalents, &mut self.strings);
            }
            NO_ALIGN => {
                self.printer
                    .print_esc(StrNumber(526), &mut self.equivalents, &mut self.strings);
            }
            NO_BOUNDARY => {
                self.printer
                    .print_esc(StrNumber(527), &mut self.equivalents, &mut self.strings);
            }
            NO_EXPAND => {
                self.printer
                    .print_esc(StrNumber(528), &mut self.equivalents, &mut self.strings);
            }
            NON_SCRIPT => {
                self.printer
                    .print_esc(StrNumber(334), &mut self.equivalents, &mut self.strings);
            }
            OMIT => {
                self.printer
                    .print_esc(StrNumber(529), &mut self.equivalents, &mut self.strings);
            }
            RADICAL => {
                self.printer
                    .print_esc(StrNumber(532), &mut self.equivalents, &mut self.strings);
            }
            READ_TO_CS => {
                self.printer
                    .print_esc(StrNumber(533), &mut self.equivalents, &mut self.strings);
            }
            RELAX => {
                self.printer
                    .print_esc(StrNumber(534), &mut self.equivalents, &mut self.strings);
            }
            SET_BOX => {
                self.printer
                    .print_esc(StrNumber(535), &mut self.equivalents, &mut self.strings);
            }
            SET_PREV_GRAF => {
                self.printer
                    .print_esc(StrNumber(531), &mut self.equivalents, &mut self.strings);
            }
            SET_SHAPE => {
                self.printer
                    .print_esc(StrNumber(407), &mut self.equivalents, &mut self.strings);
            }
            THE => {
                self.printer
                    .print_esc(StrNumber(536), &mut self.equivalents, &mut self.strings);
            }
            TOKS_REGISTER => {
                self.printer
                    .print_esc(StrNumber(406), &mut self.equivalents, &mut self.strings);
            }
            VADJUST => {
                self.printer
                    .print_esc(StrNumber(351), &mut self.equivalents, &mut self.strings);
            }
            VALIGN => {
                self.printer
                    .print_esc(StrNumber(537), &mut self.equivalents, &mut self.strings);
            }
            VCENTER => {
                self.printer
                    .print_esc(StrNumber(538), &mut self.equivalents, &mut self.strings);
            }
            VRULE => {
                self.printer
                    .print_esc(StrNumber(539), &mut self.equivalents, &mut self.strings);
            }
            PAR_END => {
                self.printer
                    .print_esc(StrNumber(596), &mut self.equivalents, &mut self.strings);
            }
            INPUT => {
                if chr_code == 0 {
                    self.printer
                        .print_esc(
                            StrNumber(628),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(629),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            TOP_BOT_MARK => {
                match chr_code {
                    FIRST_MARK_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(631),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    BOT_MARK_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(632),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SPLIT_FIRST_MARK_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(633),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SPLIT_BOT_MARK_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(634),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(630),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            REGISTER => {
                if chr_code == INT_VAL.0 {
                    self.printer
                        .print_esc(
                            StrNumber(475),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == DIMEN_VAL.0 {
                    self.printer
                        .print_esc(
                            StrNumber(499),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == GLUE_VAL.0 {
                    self.printer
                        .print_esc(
                            StrNumber(394),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(395),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            SET_AUX => {
                if chr_code == VMODE {
                    self.printer
                        .print_esc(
                            StrNumber(668),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(667),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            SET_PAGE_INT => {
                if chr_code == 0 {
                    self.printer
                        .print_esc(
                            StrNumber(669),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(670),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            SET_BOX_DIMEN => {
                if chr_code == WIDTH_OFFSET {
                    self.printer
                        .print_esc(
                            StrNumber(671),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == HEIGHT_OFFSET {
                    self.printer
                        .print_esc(
                            StrNumber(672),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(673),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            LAST_ITEM => {
                match CurValLevel(chr_code) {
                    INT_VAL => {
                        self.printer
                            .print_esc(
                                StrNumber(674),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    DIMEN_VAL => {
                        self.printer
                            .print_esc(
                                StrNumber(675),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    GLUE_VAL => {
                        self.printer
                            .print_esc(
                                StrNumber(676),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    CurValLevel(INPUT_LINE_NO_CODE) => {
                        self.printer
                            .print_esc(
                                StrNumber(677),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(678),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            CONVERT => {
                match chr_code {
                    NUMBER_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(734),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    ROMAN_NUMERAL_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(735),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    STRING_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(736),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    MEANING_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(737),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    FONT_NAME_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(738),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(739),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            IF_TEST => {
                match chr_code {
                    IF_CAT_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(757),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_INT_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(758),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_DIM_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(759),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_ODD_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(760),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_VMODE_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(761),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_HMODE_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(762),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_MMODE_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(763),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_INNER_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(764),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_VOID_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(765),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_HBOX_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(766),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_VBOX_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(767),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IFX_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(768),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_EOF_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(769),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_TRUE_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(770),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_FALSE_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(771),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IF_CASE_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(772),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(756),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            FI_OR_ELSE => {
                if chr_code == FI_CODE {
                    self.printer
                        .print_esc(
                            StrNumber(773),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == OR_CODE {
                    self.printer
                        .print_esc(
                            StrNumber(774),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(775),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            TAB_MARK => {
                if chr_code == SPAN_CODE {
                    self.printer
                        .print_esc(
                            StrNumber(900),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer.print(904, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print(chr_code, &mut self.equivalents, &mut self.strings);
                };
            }
            CAR_RET => {
                if chr_code == CR_CODE {
                    self.printer
                        .print_esc(
                            StrNumber(901),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(902),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            SET_PAGE_DIMEN => {
                match chr_code {
                    0 => {
                        self.printer
                            .print_esc(
                                StrNumber(972),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    1 => {
                        self.printer
                            .print_esc(
                                StrNumber(973),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    2 => {
                        self.printer
                            .print_esc(
                                StrNumber(974),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    3 => {
                        self.printer
                            .print_esc(
                                StrNumber(975),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    4 => {
                        self.printer
                            .print_esc(
                                StrNumber(976),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    5 => {
                        self.printer
                            .print_esc(
                                StrNumber(977),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    6 => {
                        self.printer
                            .print_esc(
                                StrNumber(978),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(979),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            STOP => {
                if chr_code == 1 {
                    self.printer
                        .print_esc(
                            StrNumber(1028),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1027),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            HSKIP => {
                match chr_code {
                    SKIP_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1029),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    FIL_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1030),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    FILL_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1031),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SS_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1032),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(1033),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            VSKIP => {
                match chr_code {
                    SKIP_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1034),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    FIL_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1035),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    FILL_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1036),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SS_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1037),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(1038),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            MSKIP => {
                self.printer
                    .print_esc(StrNumber(335), &mut self.equivalents, &mut self.strings);
            }
            KERN => {
                self.printer
                    .print_esc(StrNumber(339), &mut self.equivalents, &mut self.strings);
            }
            MKERN => {
                self.printer
                    .print_esc(StrNumber(341), &mut self.equivalents, &mut self.strings);
            }
            HMOVE => {
                if chr_code == 1 {
                    self.printer
                        .print_esc(
                            StrNumber(1056),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1057),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            VMOVE => {
                if chr_code == 1 {
                    self.printer
                        .print_esc(
                            StrNumber(1058),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1059),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            MAKE_BOX => {
                match chr_code {
                    BOX_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(408),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    COPY_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1060),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    LAST_BOX_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1061),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    VSPLIT_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(967),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    VTOP_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1062),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    5 => {
                        self.printer
                            .print_esc(
                                StrNumber(969),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(1063),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            LEADER_SHIP => {
                if chr_code == A_LEADERS {
                    self.printer
                        .print_esc(
                            StrNumber(1065),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == C_LEADERS {
                    self.printer
                        .print_esc(
                            StrNumber(1066),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == X_LEADERS {
                    self.printer
                        .print_esc(
                            StrNumber(1067),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1064),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            START_PAR => {
                if chr_code == 0 {
                    self.printer
                        .print_esc(
                            StrNumber(1083),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1082),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            REMOVE_ITEM => {
                if chr_code == GLUE_NODE.0 {
                    self.printer
                        .print_esc(
                            StrNumber(1094),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == KERN_NODE.0 {
                    self.printer
                        .print_esc(
                            StrNumber(1093),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1092),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            UN_HBOX => {
                if chr_code == COPY_CODE {
                    self.printer
                        .print_esc(
                            StrNumber(1096),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1095),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            UN_VBOX => {
                if chr_code == COPY_CODE {
                    self.printer
                        .print_esc(
                            StrNumber(1098),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1097),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            DISCRETIONARY => {
                if chr_code == 1 {
                    self.printer
                        .print_esc(
                            StrNumber(45),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(348),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            EQ_NO => {
                if chr_code == 1 {
                    self.printer
                        .print_esc(
                            StrNumber(1130),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1129),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            MATH_COMP => {
                match Type(chr_code) {
                    ORD_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(868),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    OP_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(869),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    BIN_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(870),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    REL_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(871),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    OPEN_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(872),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    CLOSE_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(873),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    PUNCT_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(874),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    INNER_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(875),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    UNDER_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(877),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(876),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            LIMIT_SWITCH => {
                if chr_code == LIMITS {
                    self.printer
                        .print_esc(
                            StrNumber(880),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == NO_LIMITS {
                    self.printer
                        .print_esc(
                            StrNumber(881),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1131),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            MATH_STYLE => {
                self.equivalents
                    .print_style(chr_code, &mut self.printer, &mut self.strings);
            }
            ABOVE => {
                match chr_code {
                    OVER_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1150),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    ATOP_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1151),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    3 => {
                        self.printer
                            .print_esc(
                                StrNumber(1152),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    4 => {
                        self.printer
                            .print_esc(
                                StrNumber(1153),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    5 => {
                        self.printer
                            .print_esc(
                                StrNumber(1154),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(1149),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            LEFT_RIGHT => {
                if chr_code == LEFT_NOAD.0 {
                    self.printer
                        .print_esc(
                            StrNumber(878),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(879),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            PREFIX => {
                if chr_code == 1 {
                    self.printer
                        .print_esc(
                            StrNumber(1173),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == 2 {
                    self.printer
                        .print_esc(
                            StrNumber(1174),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1175),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            DEF => {
                if chr_code == 0 {
                    self.printer
                        .print_esc(
                            StrNumber(1176),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == 1 {
                    self.printer
                        .print_esc(
                            StrNumber(1177),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == 2 {
                    self.printer
                        .print_esc(
                            StrNumber(1178),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1179),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            LET => {
                if chr_code != NORMAL {
                    self.printer
                        .print_esc(
                            StrNumber(1194),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1193),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            SHORTHAND_DEF => {
                match chr_code {
                    CHAR_DEF_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1195),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    MATH_CHAR_DEF_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1196),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    COUNT_DEF_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1197),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    DIMEN_DEF_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1198),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SKIP_DEF_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1199),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    MU_SKIP_DEF_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1200),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(1201),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            CHAR_GIVEN => {
                self.printer
                    .print_esc(StrNumber(512), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_hex(chr_code, &mut self.equivalents, &mut self.strings);
            }
            MATH_GIVEN => {
                self.printer
                    .print_esc(StrNumber(523), &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_hex(chr_code, &mut self.equivalents, &mut self.strings);
            }
            DEF_CODE => {
                if chr_code == CAT_CODE_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(414),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == MATH_CODE_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(418),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == LC_CODE_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(415),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == UC_CODE_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(416),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else if chr_code == SF_CODE_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(417),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(476),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            DEF_FAMILY => {
                self.equivalents
                    .print_size(
                        chr_code - MATH_FONT_BASE,
                        &mut self.printer,
                        &mut self.strings,
                    );
            }
            HYPH_DATA => {
                if chr_code == 1 {
                    self.printer
                        .print_esc(
                            StrNumber(955),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(943),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            ASSIGN_FONT_INT => {
                if chr_code == 0 {
                    self.printer
                        .print_esc(
                            StrNumber(1219),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1220),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            SET_FONT => {
                self.printer.print(1228, &mut self.equivalents, &mut self.strings);
                self.printer
                    .slow_print(
                        self.fonts.font_name[chr_code as usize].0,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                if self.fonts.font_size[chr_code as usize]
                    != self.fonts.font_dsize[chr_code as usize]
                {
                    self.printer.print(740, &mut self.equivalents, &mut self.strings);
                    self.equivalents
                        .print_scaled(
                            self.fonts.font_size[chr_code as usize],
                            &mut self.printer,
                            &mut self.strings,
                        );
                    self.printer.print(396, &mut self.equivalents, &mut self.strings);
                }
            }
            SET_INTERACTION => {
                match Interaction(chr_code) {
                    BATCH_MODE => {
                        self.printer
                            .print_esc(
                                StrNumber(274),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    NONSTOP_MODE => {
                        self.printer
                            .print_esc(
                                StrNumber(275),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SCROLL_MODE => {
                        self.printer
                            .print_esc(
                                StrNumber(276),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(1229),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            IN_STREAM => {
                if chr_code == 0 {
                    self.printer
                        .print_esc(
                            StrNumber(1231),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1230),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            MESSAGE => {
                if chr_code == 0 {
                    self.printer
                        .print_esc(
                            StrNumber(1232),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1233),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            CASE_SHIFT => {
                if chr_code == LC_CODE_BASE {
                    self.printer
                        .print_esc(
                            StrNumber(1239),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1240),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                };
            }
            XRAY => {
                match chr_code {
                    SHOW_BOX_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1242),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SHOW_THE_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1243),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SHOW_LISTS_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1244),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print_esc(
                                StrNumber(1241),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                };
            }
            UNDEFINED_CS => {
                self.printer.print(1251, &mut self.equivalents, &mut self.strings);
            }
            CALL => {
                self.printer.print(1252, &mut self.equivalents, &mut self.strings);
            }
            LONG_CALL => {
                self.printer
                    .print_esc(
                        StrNumber(1253),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            OUTER_CALL => {
                self.printer
                    .print_esc(
                        StrNumber(1254),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            LONG_OUTER_CALL => {
                self.printer
                    .print_esc(
                        StrNumber(1173),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer
                    .print_esc(
                        StrNumber(1254),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            END_TEMPLATE => {
                self.printer
                    .print_esc(
                        StrNumber(1255),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            EXTENSION => {
                match chr_code {
                    OPEN_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1287),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    WRITE_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(593),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    CLOSE_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1288),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SPECIAL_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1289),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    IMMEDIATE_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1290),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    SET_LANGUAGE_CODE => {
                        self.printer
                            .print_esc(
                                StrNumber(1291),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    _ => {
                        self.printer
                            .print(1292, &mut self.equivalents, &mut self.strings);
                    }
                };
            }
            _ => {
                self.printer.print(566, &mut self.equivalents, &mut self.strings);
            }
        };
    }

    /// Here is a procedure that displays the current command.
    ///
    /// §302
    pub fn show_cur_cmd_chr(&mut self) {
        self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
        self.printer.print_nl(StrNumber(123), &mut self.equivalents, &mut self.strings);
        if self.modes.mode() != self.modes.shown_mode {
            self.equivalents
                .print_mode(self.modes.mode(), &mut self.printer, &mut self.strings);
            self.printer.print(567, &mut self.equivalents, &mut self.strings);
            self.modes.shown_mode = self.modes.mode();
        }
        self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
        self.printer.print_char(125, &mut self.equivalents, &mut self.strings);
        self.equivalents.end_diagnostic(false, &mut self.printer, &mut self.strings);
    }
}
