//! The command codes, and how commands are shown.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_cmd_chr`](crate::Tex::print_cmd_chr): The `print_cmd_chr` routine prints a symbolic interpretation of a command code and its modifier.
//! - [`show_cur_cmd_chr`](crate::Tex::show_cur_cmd_chr): Here is a procedure that displays the current command.
//!
//! # The command codes
//!
//! Part 15 of the book, §231 to §234.
//!
//! ## §231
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
//! ## §232
//!
//! Next are the ordinary run-of-the-mill command codes.  Codes that are
//! [`min_internal`] or more represent internal quantities that might be
//! expanded by ‘`\the`’.
//!
//! ## §233
//!
//! The next codes are special; they all relate to mode-independent
//! assignment of values to TeX’s internal registers or tables.
//! Codes that are [`max_internal`] or less represent internal quantities
//! that might be expanded by ‘`\the`’.
//!
//! ## §234
//!
//! The remaining command codes are extra special, since they cannot get through
//! TeX’s scanner to the main control routine. They have been given values higher
//! than [`max_command`] so that their special nature is easily discernible.
//! The “expandable” commands come first.
//!
//! # Introduction to the syntactic routines
//!
//! Part 21 of the book, §325 to §327.
//!
//! ## §325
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
use crate::config::MEM_BOT;
use crate::strings::StrNumber;
use crate::errors::{BATCH_MODE, Interaction, NONSTOP_MODE, SCROLL_MODE};
use crate::memory::Pointer;
use crate::memory::nodes::{
    A_LEADERS, BEGIN_L_CODE, BEGIN_R_CODE, C_LEADERS, END_L_CODE, GLUE_NODE, HEIGHT_OFFSET,
    KERN_NODE, NORMAL, Type, WIDTH_OFFSET, X_LEADERS,
};
use crate::memory::tokens::PROTECTED_TOKEN;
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
use crate::input::scan::*;
use crate::input::toks::*;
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
use crate::etex::*;
use pascal_rt::{code, odd};

/// Generalized fraction ( `\above`, `\atop`, etc. ).
///
/// §232
pub const ABOVE: CurCmd = CurCmd(52);

/// Attach accent in text ( `\accent` ).
///
/// §232
pub const ACCENT: CurCmd = CurCmd(45);

/// Characters that invoke macros ( `~` ).
///
/// §231
pub const ACTIVE_CHAR: CurCmd = CurCmd(13);

/// Advance a register or parameter ( `\advance` ).
///
/// §233
pub const ADVANCE: CurCmd = CurCmd(90);

/// Save till assignment is done ( `\afterassignment` ).
///
/// §232
pub const AFTER_ASSIGNMENT: CurCmd = CurCmd(40);

/// Save till group is done ( `\aftergroup` ).
///
/// §232
pub const AFTER_GROUP: CurCmd = CurCmd(41);

/// User-defined length ( `\hsize`, etc. ).
///
/// §233
pub const ASSIGN_DIMEN: CurCmd = CurCmd(74);

/// User-defined font dimension ( `\fontdimen` ).
///
/// §233
pub const ASSIGN_FONT_DIMEN: CurCmd = CurCmd(77);

/// User-defined font integer ( `\hyphenchar`, `\skewchar` ).
///
/// §233
pub const ASSIGN_FONT_INT: CurCmd = CurCmd(78);

/// User-defined glue ( `\baselineskip`, etc. ).
///
/// §233
pub const ASSIGN_GLUE: CurCmd = CurCmd(75);

/// User-defined integer ( `\tolerance`, `\day`, etc. ).
///
/// §233
pub const ASSIGN_INT: CurCmd = CurCmd(73);

/// User-defined muglue ( `\thinmuskip`, etc. ).
///
/// §233
pub const ASSIGN_MU_GLUE: CurCmd = CurCmd(76);

/// Special token list ( `\output`, `\everypar`, etc. ).
///
/// §233
pub const ASSIGN_TOKS: CurCmd = CurCmd(72);

/// Begin local grouping ( `\begingroup` ).
///
/// §232
pub const BEGIN_GROUP: CurCmd = CurCmd(61);

/// The equivalent points to a box node, or is `null`.
///
/// §234
pub const BOX_REF: CurCmd = CurCmd(121);

/// Additional badness ( `\penalty` ).
///
/// §232
pub const BREAK_PENALTY: CurCmd = CurCmd(42);

/// Non-long, non-outer control sequence.
///
/// §234
pub const CALL: CurCmd = CurCmd(113);

/// End of line ( [`carriage_return`], `\cr`, `\crcr` ).
///
/// §231
///
/// [`carriage_return`]: crate::strings::chars::CARRIAGE_RETURN
pub const CAR_RET: CurCmd = CurCmd(5);

/// Force specific case ( `\lowercase`, `\uppercase` ).
///
/// §232
pub const CASE_SHIFT: CurCmd = CurCmd(57);

/// Character code defined by `\chardef`.
///
/// §232
pub const CHAR_GIVEN: CurCmd = CurCmd(68);

/// Character specified numerically ( `\char` ).
///
/// §232
pub const CHAR_NUM: CurCmd = CurCmd(16);

/// Characters that introduce comments ( `%` ).
///
/// §231
pub const COMMENT: CurCmd = CurCmd(14);

/// Convert to text ( `\number`, `\string`, etc. ).
///
/// §234
pub const CONVERT: CurCmd = CurCmd(110);

/// Make a control sequence from tokens ( `\csname` ).
///
/// §234
pub const CS_NAME: CurCmd = CurCmd(109);

/// The equivalent is simply a halfword number.
///
/// §234
pub const DATA: CurCmd = CurCmd(122);

/// Macro definition ( `\def`, `\gdef`, `\xdef`, `\edef` ).
///
/// §233
pub const DEF: CurCmd = CurCmd(97);

/// Define a character code ( `\catcode`, etc. ).
///
/// §233
pub const DEF_CODE: CurCmd = CurCmd(85);

/// Declare math fonts ( `\textfont`, etc. ).
///
/// §233
pub const DEF_FAMILY: CurCmd = CurCmd(86);

/// Define a font file ( `\font` ).
///
/// §233
pub const DEF_FONT: CurCmd = CurCmd(88);

/// Specify delimiter numerically ( `\delimiter` ).
///
/// §231
pub const DELIM_NUM: CurCmd = CurCmd(15);

/// Discretionary texts ( `\-`, `\discretionary` ).
///
/// §232
pub const DISCRETIONARY: CurCmd = CurCmd(47);

/// Divide a register or parameter ( `\divide` ).
///
/// §233
pub const DIVIDE: CurCmd = CurCmd(92);

/// The following token was marked by `\noexpand`.
///
/// §234
pub const DONT_EXPAND: CurCmd = CurCmd(118);

/// End of `⟨v_j⟩` list in alignment template.
///
/// §231
pub const ENDV: CurCmd = CurCmd(9);

/// End control sequence ( `\endcsname` ).
///
/// §232
pub const END_CS_NAME: CurCmd = CurCmd(67);

/// End local grouping ( `\endgroup` ).
///
/// §232
pub const END_GROUP: CurCmd = CurCmd(62);

/// End of parameters to macro.
///
/// §231
pub const END_MATCH: i32 = 14;

/// End of an alignment template.
///
/// §234
pub const END_TEMPLATE: CurCmd = CurCmd(117);

/// Equation number ( `\eqno`, `\leqno` ).
///
/// §232
pub const EQ_NO: CurCmd = CurCmd(48);

/// Escape delimiter (called `\` in *The TeXbook*).
///
/// §231
pub const ESCAPE: CurCmd = CurCmd(0);

/// Special expansion ( `\expandafter` ).
///
/// §234
pub const EXPAND_AFTER: CurCmd = CurCmd(104);

/// Extensions to TeX ( `\write`, `\special`, etc. ).
///
/// §232
pub const EXTENSION: CurCmd = CurCmd(59);

/// Explicit space ( `\` ).
///
/// §232
pub const EX_SPACE: CurCmd = CurCmd(64);

/// Delimiters for conditionals ( `\else`, etc. ).
///
/// §234
pub const FI_OR_ELSE: CurCmd = CurCmd(108);

/// The equivalent points to a glue specification.
///
/// §234
pub const GLUE_REF: CurCmd = CurCmd(119);

/// Horizontal table alignment ( `\halign` ).
///
/// §232
pub const HALIGN: CurCmd = CurCmd(32);

/// Horizontal motion ( `\moveleft`, `\moveright` ).
///
/// §232
pub const HMOVE: CurCmd = CurCmd(21);

/// Horizontal rule ( `\hrule` ).
///
/// §232
pub const HRULE: CurCmd = CurCmd(36);

/// Horizontal glue ( `\hskip`, `\hfil`, etc. ).
///
/// §232
pub const HSKIP: CurCmd = CurCmd(26);

/// Hyphenation data ( `\hyphenation`, `\patterns` ).
///
/// §233
pub const HYPH_DATA: CurCmd = CurCmd(99);

/// Conditional text ( `\if`, `\ifcase`, etc. ).
///
/// §234
pub const IF_TEST: CurCmd = CurCmd(107);

/// Characters to ignore ( `^^@` ).
///
/// §231
pub const IGNORE: CurCmd = CurCmd(9);

/// Gobble [`spacer`] tokens ( `\ignorespaces` ).
///
/// §232
///
/// [`spacer`]: crate::commands::SPACER
pub const IGNORE_SPACES: CurCmd = CurCmd(39);

/// Input a source file ( `\input`, `\endinput` ).
///
/// §234
pub const INPUT: CurCmd = CurCmd(106);

/// Vlist inserted in box ( `\insert` ).
///
/// §232
pub const INSERT: CurCmd = CurCmd(37);

/// Characters that shouldn’t appear ( `^^?` ).
///
/// §231
pub const INVALID_CHAR: CurCmd = CurCmd(15);

/// Files for reading ( `\openin`, `\closein` ).
///
/// §232
pub const IN_STREAM: CurCmd = CurCmd(60);

/// Italic correction ( `\/` ).
///
/// §232
pub const ITAL_CORR: CurCmd = CurCmd(44);

/// Fixed space ( `\kern` ).
///
/// §232
pub const KERN: CurCmd = CurCmd(29);

/// Most recent item ( `\lastpenalty`, `\lastkern`, `\lastskip` ).
///
/// §232
pub const LAST_ITEM: CurCmd = CurCmd(70);

/// Use a box ( `\shipout`, `\leaders`, etc. ).
///
/// §232
pub const LEADER_SHIP: CurCmd = CurCmd(31);

/// Beginning of a group ( `{` ).
///
/// §231
pub const LEFT_BRACE: CurCmd = CurCmd(1);

/// Variable delimiter ( `\left`, `\right` ).
///
/// §232
pub const LEFT_RIGHT: CurCmd = CurCmd(49);

/// Assign a command code ( `\let`, `\futurelet` ).
///
/// §233
pub const LET: CurCmd = CurCmd(94);

/// Characters regarded as letters ( `A..Z`, `a..z` ).
///
/// §231
pub const LETTER: CurCmd = CurCmd(11);

/// Letterspace a font ( `\letterspacefont` ).
///
/// §233
pub const LETTERSPACE_FONT: CurCmd = CurCmd(101);

/// Diddle limit conventions ( `\displaylimits`, etc. ).
///
/// §232
pub const LIMIT_SWITCH: CurCmd = CurCmd(51);

/// Long, non-outer control sequence.
///
/// §234
pub const LONG_CALL: CurCmd = CurCmd(114);

/// Long, outer control sequence.
///
/// §234
pub const LONG_OUTER_CALL: CurCmd = CurCmd(116);

/// Macro parameter symbol ( `#` ).
///
/// §231
pub const MAC_PARAM: CurCmd = CurCmd(6);

/// Make a box ( `\box`, `\copy`, `\hbox`, etc. ).
///
/// §232
pub const MAKE_BOX: CurCmd = CurCmd(20);

/// Mark definition ( `\mark` ).
///
/// §232
pub const MARK: CurCmd = CurCmd(18);

/// Match a macro parameter.
///
/// §231
pub const MATCH: i32 = 13;

/// Attach accent in math ( `\mathaccent` ).
///
/// §232
pub const MATH_ACCENT: CurCmd = CurCmd(46);

/// Explicit math code ( `\mathchar` ).
///
/// §232
pub const MATH_CHAR_NUM: CurCmd = CurCmd(17);

/// Choice specification ( `\mathchoice` ).
///
/// §232
pub const MATH_CHOICE: CurCmd = CurCmd(54);

/// Component of formula ( `\mathbin`, etc. ).
///
/// §232
pub const MATH_COMP: CurCmd = CurCmd(50);

/// Math code defined by `\mathchardef`.
///
/// §232
pub const MATH_GIVEN: CurCmd = CurCmd(69);

/// Mathematics shift character ( `$` ).
///
/// §231
pub const MATH_SHIFT: CurCmd = CurCmd(3);

/// Style specification ( `\displaystyle`, etc. ).
///
/// §232
pub const MATH_STYLE: CurCmd = CurCmd(53);

/// Largest catcode for individual characters.
///
/// §231
pub const MAX_CHAR_CODE: i32 = 15;

/// The largest command code seen at `big_switch`.
///
/// §233
pub const MAX_COMMAND: CurCmd = CurCmd(102);

/// The largest code that can follow `\the`.
///
/// §233
pub const MAX_INTERNAL: CurCmd = CurCmd(89);

/// Largest command code that can’t be `\global`.
///
/// §232
pub const MAX_NON_PREFIXED_COMMAND: CurCmd = CurCmd(70);

/// Send to user ( `\message`, `\errmessage` ).
///
/// §232
pub const MESSAGE: CurCmd = CurCmd(58);

/// The smallest code that can follow `\the`.
///
/// §232
pub const MIN_INTERNAL: CurCmd = CurCmd(68);

/// Math kern ( `\mkern` ).
///
/// §232
pub const MKERN: CurCmd = CurCmd(30);

/// Math glue ( `\mskip` ).
///
/// §232
pub const MSKIP: CurCmd = CurCmd(28);

/// Multiply a register or parameter ( `\multiply` ).
///
/// §233
pub const MULTIPLY: i32 = 91;

/// Conditional math glue ( `\nonscript` ).
///
/// §232
pub const NON_SCRIPT: CurCmd = CurCmd(55);

/// Temporary escape from alignment ( `\noalign` ).
///
/// §232
pub const NO_ALIGN: CurCmd = CurCmd(34);

/// Suppress boundary ligatures ( `\noboundary` ).
///
/// §232
pub const NO_BOUNDARY: CurCmd = CurCmd(65);

/// Special nonexpansion ( `\noexpand` ).
///
/// §234
pub const NO_EXPAND: CurCmd = CurCmd(105);

/// Omit alignment template ( `\omit` ).
///
/// §232
pub const OMIT: CurCmd = CurCmd(63);

/// None of the special character types.
///
/// §231
pub const OTHER_CHAR: CurCmd = CurCmd(12);

/// Non-long, outer control sequence.
///
/// §234
pub const OUTER_CALL: CurCmd = CurCmd(115);

/// Output a macro parameter.
///
/// §231
pub const OUT_PARAM: i32 = 5;

/// End of paragraph ( `\par` ).
///
/// §231
pub const PAR_END: CurCmd = CurCmd(13);

/// Create a new font instance ( `\pdfcopyfont` ).
///
/// §233
pub const PDF_COPY_FONT: CurCmd = CurCmd(102);

/// Qualify a definition ( `\global`, `\long`, `\outer` ).
///
/// §233
pub const PREFIX: CurCmd = CurCmd(93);

/// Square root and similar signs ( `\radical` ).
///
/// §232
pub const RADICAL: CurCmd = CurCmd(66);

/// Read into a control sequence ( `\read` ).
///
/// §233
pub const READ_TO_CS: CurCmd = CurCmd(96);

/// Internal register ( `\count`, `\dimen`, etc. ).
///
/// §233
pub const REGISTER: CurCmd = CurCmd(89);

/// Do nothing ( `\relax` ).
///
/// §231
pub const RELAX: CurCmd = CurCmd(0);

/// Nullify last item ( `\unpenalty`, `\unkern`, `\unskip` ).
///
/// §232
pub const REMOVE_ITEM: CurCmd = CurCmd(25);

/// Ending of a group ( `}` ).
///
/// §231
pub const RIGHT_BRACE: CurCmd = CurCmd(2);

/// Specify state info ( `\spacefactor`, `\prevdepth` ).
///
/// §233
pub const SET_AUX: CurCmd = CurCmd(79);

/// Set a box ( `\setbox` ).
///
/// §233
pub const SET_BOX: CurCmd = CurCmd(98);

/// Change dimension of box ( `\wd`, `\ht`, `\dp` ).
///
/// §233
pub const SET_BOX_DIMEN: CurCmd = CurCmd(83);

/// Set current font ( font identifiers ).
///
/// §233
pub const SET_FONT: CurCmd = CurCmd(87);

/// Define level of interaction ( `\batchmode`, etc. ).
///
/// §233
pub const SET_INTERACTION: CurCmd = CurCmd(100);

/// Specify state info ( `\pagegoal`, etc. ).
///
/// §233
pub const SET_PAGE_DIMEN: CurCmd = CurCmd(81);

/// Specify state info ( `\deadcycles`, `\insertpenalties` ).
///
/// §233
pub const SET_PAGE_INT: CurCmd = CurCmd(82);

/// Specify state info ( `\prevgraf` ).
///
/// §233
pub const SET_PREV_GRAF: CurCmd = CurCmd(80);

/// Specify fancy paragraph shape ( `\parshape` ).
///
/// §233
pub const SET_SHAPE: CurCmd = CurCmd(84);

/// The equivalent points to a parshape specification.
///
/// §234
pub const SHAPE_REF: CurCmd = CurCmd(120);

/// Code definition ( `\chardef`, `\countdef`, etc. ).
///
/// §233
pub const SHORTHAND_DEF: CurCmd = CurCmd(95);

/// Characters equivalent to blank space ( ).
///
/// §231
pub const SPACER: CurCmd = CurCmd(10);

/// Begin paragraph ( `\indent`, `\noindent` ).
///
/// §232
pub const START_PAR: CurCmd = CurCmd(43);

/// End of job ( `\end`, `\dump` ).
///
/// §231
pub const STOP: CurCmd = CurCmd(14);

/// Subscript ( `_` ).
///
/// §231
pub const SUB_MARK: i32 = 8;

/// Superscript ( `^` ).
///
/// §231
pub const SUP_MARK: CurCmd = CurCmd(7);

/// Alignment delimiter ( `&`, `\span` ).
///
/// §231
pub const TAB_MARK: CurCmd = CurCmd(4);

/// Expand an internal quantity ( `\the` ).
///
/// §234
pub const THE: CurCmd = CurCmd(111);

/// Token list register ( `\toks` ).
///
/// §233
pub const TOKS_REGISTER: CurCmd = CurCmd(71);

/// Inserted mark ( `\topmark`, etc. ).
///
/// §234
pub const TOP_BOT_MARK: CurCmd = CurCmd(112);

/// Initial state of most [`eq_type`] fields.
///
/// §234
///
/// [`eq_type`]: crate::equivalents::Equivalents::eq_type
pub const UNDEFINED_CS: CurCmd = CurCmd(103);

/// Unglue a box ( `\unhbox`, `\unhcopy` ).
///
/// §232
pub const UN_HBOX: CurCmd = CurCmd(23);

/// Unglue a box ( `\unvbox`, `\unvcopy` ).
///
/// §232
pub const UN_VBOX: CurCmd = CurCmd(24);

/// Vlist inserted in enclosing paragraph ( `\vadjust` ).
///
/// §232
pub const VADJUST: CurCmd = CurCmd(38);

/// Vertical table alignment ( `\valign` ).
///
/// §232
pub const VALIGN: CurCmd = CurCmd(33);

/// Vertically center a vbox ( `\vcenter` ).
///
/// §232
pub const VCENTER: CurCmd = CurCmd(56);

/// Vertical motion ( `\raise`, `\lower` ).
///
/// §232
pub const VMOVE: CurCmd = CurCmd(22);

/// Vertical rule ( `\vrule` ).
///
/// §232
pub const VRULE: CurCmd = CurCmd(35);

/// Vertical glue ( `\vskip`, `\vfil`, etc. ).
///
/// §232
pub const VSKIP: CurCmd = CurCmd(27);

/// Peek inside of TeX ( `\show`, `\showbox`, etc. ).
///
/// §232
pub const XRAY: CurCmd = CurCmd(19);

/// Current command set by `get_next`.
///
/// §325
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
    /// §326
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`primitive`]: crate::Tex::primitive
    pub fn print_cmd_chr(&mut self, mut cmd: CurCmd, mut chr_code: i32) {
        let mut n: i32 = 0;
        match cmd {
            LEFT_BRACE => {
                self.print(631);
                self.print(chr_code);
            }
            RIGHT_BRACE => {
                self.print(632);
                self.print(chr_code);
            }
            MATH_SHIFT => {
                self.print(633);
                self.print(chr_code);
            }
            MAC_PARAM => {
                self.print(634);
                self.print(chr_code);
            }
            SUP_MARK => {
                self.print(635);
                self.print(chr_code);
            }
            CurCmd(SUB_MARK) => {
                self.print(636);
                self.print(chr_code);
            }
            ENDV => {
                self.print(637);
            }
            SPACER => {
                self.print(638);
                self.print(chr_code);
            }
            LETTER => {
                self.print(639);
                self.print(chr_code);
            }
            OTHER_CHAR => {
                self.print(640);
                self.print(chr_code);
            }
            ASSIGN_GLUE | ASSIGN_MU_GLUE => {
                if chr_code < SKIP_BASE {
                    self.print_skip_param(chr_code - GLUE_BASE);
                } else if chr_code < MU_SKIP_BASE {
                    self.print_esc(StrNumber(407));
                    self.print_int(chr_code - SKIP_BASE);
                } else {
                    self.print_esc(StrNumber(408));
                    self.print_int(chr_code - MU_SKIP_BASE);
                };
            }
            ASSIGN_TOKS => {
                if chr_code >= TOKS_BASE {
                    self.print_esc(StrNumber(422));
                    self.print_int(chr_code - TOKS_BASE);
                } else {
                    match chr_code {
                        OUTPUT_ROUTINE_LOC => {
                            self.print_esc(StrNumber(409));
                        }
                        EVERY_PAR_LOC => {
                            self.print_esc(StrNumber(410));
                        }
                        EVERY_MATH_LOC => {
                            self.print_esc(StrNumber(411));
                        }
                        EVERY_DISPLAY_LOC => {
                            self.print_esc(StrNumber(412));
                        }
                        EVERY_HBOX_LOC => {
                            self.print_esc(StrNumber(413));
                        }
                        EVERY_VBOX_LOC => {
                            self.print_esc(StrNumber(414));
                        }
                        EVERY_JOB_LOC => {
                            self.print_esc(StrNumber(415));
                        }
                        EVERY_CR_LOC => {
                            self.print_esc(StrNumber(416));
                        }
                        EVERY_EOF_LOC => {
                            self.print_esc(StrNumber(1950));
                        }
                        PDF_PAGES_ATTR_LOC => {
                            self.print_esc(StrNumber(418));
                        }
                        PDF_PAGE_ATTR_LOC => {
                            self.print_esc(StrNumber(419));
                        }
                        PDF_PAGE_RESOURCES_LOC => {
                            self.print_esc(StrNumber(420));
                        }
                        PDF_PK_MODE_LOC => {
                            self.print_esc(StrNumber(421));
                        }
                        _ => {
                            self.print_esc(StrNumber(417));
                        }
                    };
                };
            }
            ASSIGN_INT => {
                if chr_code < COUNT_BASE {
                    self.print_param(chr_code - INT_BASE);
                } else {
                    self.print_esc(StrNumber(529));
                    self.print_int(chr_code - COUNT_BASE);
                };
            }
            ASSIGN_DIMEN => {
                if chr_code < SCALED_BASE {
                    self.print_length_param(chr_code - DIMEN_BASE);
                } else {
                    self.print_esc(StrNumber(566));
                    self.print_int(chr_code - SCALED_BASE);
                };
            }
            ACCENT => {
                self.print_esc(StrNumber(576));
            }
            ADVANCE => {
                self.print_esc(StrNumber(577));
            }
            AFTER_ASSIGNMENT => {
                self.print_esc(StrNumber(578));
            }
            AFTER_GROUP => {
                self.print_esc(StrNumber(579));
            }
            ASSIGN_FONT_DIMEN => {
                self.print_esc(StrNumber(589));
            }
            BEGIN_GROUP => {
                self.print_esc(StrNumber(580));
            }
            BREAK_PENALTY => {
                self.print_esc(StrNumber(602));
            }
            CHAR_NUM => {
                self.print_esc(StrNumber(581));
            }
            CS_NAME => {
                self.print_esc(StrNumber(572));
            }
            DEF_FONT => {
                self.print_esc(StrNumber(586));
            }
            LETTERSPACE_FONT => {
                self.print_esc(StrNumber(587));
            }
            PDF_COPY_FONT => {
                self.print_esc(StrNumber(588));
            }
            DELIM_NUM => {
                self.print_esc(StrNumber(582));
            }
            DIVIDE => {
                self.print_esc(StrNumber(583));
            }
            END_CS_NAME => {
                self.print_esc(StrNumber(573));
            }
            END_GROUP => {
                self.print_esc(StrNumber(584));
            }
            EX_SPACE => {
                self.print_esc(StrNumber(32));
            }
            EXPAND_AFTER => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(585));
                } else {
                    self.print_esc(StrNumber(918));
                };
            }
            HALIGN => {
                self.print_esc(StrNumber(590));
            }
            HRULE => {
                self.print_esc(StrNumber(591));
            }
            IGNORE_SPACES => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(592));
                } else {
                    self.print_esc(StrNumber(569));
                };
            }
            INSERT => {
                self.print_esc(StrNumber(339));
            }
            ITAL_CORR => {
                self.print_esc(StrNumber(47));
            }
            MARK => {
                self.print_esc(StrNumber(362));
                if chr_code > 0 {
                    self.print_char(115);
                }
            }
            MATH_ACCENT => {
                self.print_esc(StrNumber(593));
            }
            MATH_CHAR_NUM => {
                self.print_esc(StrNumber(594));
            }
            MATH_CHOICE => {
                self.print_esc(StrNumber(595));
            }
            CurCmd(MULTIPLY) => {
                self.print_esc(StrNumber(596));
            }
            NO_ALIGN => {
                self.print_esc(StrNumber(597));
            }
            NO_BOUNDARY => {
                self.print_esc(StrNumber(598));
            }
            NO_EXPAND => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(599));
                } else {
                    self.print_esc(StrNumber(569));
                };
            }
            NON_SCRIPT => {
                self.print_esc(StrNumber(344));
            }
            OMIT => {
                self.print_esc(StrNumber(600));
            }
            RADICAL => {
                self.print_esc(StrNumber(604));
            }
            READ_TO_CS => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(605));
                } else {
                    self.print_esc(StrNumber(2014));
                };
            }
            RELAX => {
                self.print_esc(StrNumber(606));
            }
            SET_BOX => {
                self.print_esc(StrNumber(607));
            }
            SET_PREV_GRAF => {
                self.print_esc(StrNumber(603));
            }
            SET_SHAPE => {
                match chr_code {
                    PAR_SHAPE_LOC => {
                        self.print_esc(StrNumber(601));
                    }
                    INTER_LINE_PENALTIES_LOC => {
                        self.print_esc(StrNumber(2051));
                    }
                    CLUB_PENALTIES_LOC => {
                        self.print_esc(StrNumber(2052));
                    }
                    WIDOW_PENALTIES_LOC => {
                        self.print_esc(StrNumber(2053));
                    }
                    DISPLAY_WIDOW_PENALTIES_LOC => {
                        self.print_esc(StrNumber(2054));
                    }
                    _ => {}
                };
            }
            THE => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(608));
                } else if chr_code == 1 {
                    self.print_esc(StrNumber(1989));
                } else {
                    self.print_esc(StrNumber(1990));
                };
            }
            TOKS_REGISTER => {
                self.print_esc(StrNumber(422));
                if chr_code != MEM_BOT {
                    self.print_sa_num(Pointer(chr_code));
                }
            }
            VADJUST => {
                self.print_esc(StrNumber(363));
            }
            VALIGN => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(609));
                } else {
                    match chr_code {
                        BEGIN_L_CODE => {
                            self.print_esc(StrNumber(2000));
                        }
                        END_L_CODE => {
                            self.print_esc(StrNumber(2001));
                        }
                        BEGIN_R_CODE => {
                            self.print_esc(StrNumber(2002));
                        }
                        _ => {
                            self.print_esc(StrNumber(2003));
                        }
                    };
                };
            }
            VCENTER => {
                self.print_esc(StrNumber(610));
            }
            VRULE => {
                self.print_esc(StrNumber(611));
            }
            PAR_END => {
                self.print_esc(StrNumber(673));
            }
            INPUT => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(705));
                } else if chr_code == 2 {
                    self.print_esc(StrNumber(2012));
                } else {
                    self.print_esc(StrNumber(706));
                };
            }
            TOP_BOT_MARK => {
                match chr_code % 5 {
                    FIRST_MARK_CODE => {
                        self.print_esc(StrNumber(708));
                    }
                    BOT_MARK_CODE => {
                        self.print_esc(StrNumber(709));
                    }
                    SPLIT_FIRST_MARK_CODE => {
                        self.print_esc(StrNumber(710));
                    }
                    SPLIT_BOT_MARK_CODE => {
                        self.print_esc(StrNumber(711));
                    }
                    _ => {
                        self.print_esc(StrNumber(707));
                    }
                };
                if chr_code >= 5 {
                    self.print_char(115);
                }
            }
            REGISTER => {
                if chr_code < MEM_BOT || chr_code > 19 {
                    cmd = CurCmd(self.memory.sa_type(Pointer(chr_code)).0);
                } else {
                    cmd = CurCmd(chr_code);
                    chr_code = 0;
                };
                if cmd.0 == INT_VAL.0 {
                    self.print_esc(StrNumber(529));
                } else if cmd.0 == DIMEN_VAL.0 {
                    self.print_esc(StrNumber(566));
                } else if cmd.0 == GLUE_VAL.0 {
                    self.print_esc(StrNumber(407));
                } else {
                    self.print_esc(StrNumber(408));
                };
                if chr_code != 0 {
                    self.print_sa_num(Pointer(chr_code));
                }
            }
            SET_AUX => {
                if chr_code == VMODE {
                    self.print_esc(StrNumber(745));
                } else {
                    self.print_esc(StrNumber(744));
                };
            }
            SET_PAGE_INT => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(746));
                } else if chr_code == 2 {
                    self.print_esc(StrNumber(1995));
                } else {
                    self.print_esc(StrNumber(747));
                };
            }
            SET_BOX_DIMEN => {
                if chr_code == WIDTH_OFFSET {
                    self.print_esc(StrNumber(748));
                } else if chr_code == HEIGHT_OFFSET {
                    self.print_esc(StrNumber(749));
                } else {
                    self.print_esc(StrNumber(750));
                };
            }
            LAST_ITEM => {
                match CurValLevel(chr_code) {
                    INT_VAL => {
                        self.print_esc(StrNumber(751));
                    }
                    DIMEN_VAL => {
                        self.print_esc(StrNumber(752));
                    }
                    GLUE_VAL => {
                        self.print_esc(StrNumber(753));
                    }
                    CurValLevel(INPUT_LINE_NO_CODE) => {
                        self.print_esc(StrNumber(754));
                    }
                    CurValLevel(LAST_NODE_TYPE_CODE) => {
                        self.print_esc(StrNumber(1947));
                    }
                    CurValLevel(ETEX_VERSION_CODE) => {
                        self.print_esc(StrNumber(1948));
                    }
                    CurValLevel(CURRENT_GROUP_LEVEL_CODE) => {
                        self.print_esc(StrNumber(1974));
                    }
                    CurValLevel(CURRENT_GROUP_TYPE_CODE) => {
                        self.print_esc(StrNumber(1975));
                    }
                    CurValLevel(CURRENT_IF_LEVEL_CODE) => {
                        self.print_esc(StrNumber(1976));
                    }
                    CurValLevel(CURRENT_IF_TYPE_CODE) => {
                        self.print_esc(StrNumber(1977));
                    }
                    CurValLevel(CURRENT_IF_BRANCH_CODE) => {
                        self.print_esc(StrNumber(1978));
                    }
                    CurValLevel(FONT_CHAR_WD_CODE) => {
                        self.print_esc(StrNumber(1979));
                    }
                    CurValLevel(FONT_CHAR_HT_CODE) => {
                        self.print_esc(StrNumber(1980));
                    }
                    CurValLevel(FONT_CHAR_DP_CODE) => {
                        self.print_esc(StrNumber(1981));
                    }
                    CurValLevel(FONT_CHAR_IC_CODE) => {
                        self.print_esc(StrNumber(1982));
                    }
                    CurValLevel(PAR_SHAPE_LENGTH_CODE) => {
                        self.print_esc(StrNumber(1983));
                    }
                    CurValLevel(PAR_SHAPE_INDENT_CODE) => {
                        self.print_esc(StrNumber(1984));
                    }
                    CurValLevel(PAR_SHAPE_DIMEN_CODE) => {
                        self.print_esc(StrNumber(1985));
                    }
                    CurValLevel(39) => {
                        self.print_esc(StrNumber(2026));
                    }
                    CurValLevel(40) => {
                        self.print_esc(StrNumber(2027));
                    }
                    CurValLevel(41) => {
                        self.print_esc(StrNumber(2028));
                    }
                    CurValLevel(42) => {
                        self.print_esc(StrNumber(2029));
                    }
                    CurValLevel(GLUE_STRETCH_ORDER_CODE) => {
                        self.print_esc(StrNumber(2034));
                    }
                    CurValLevel(GLUE_SHRINK_ORDER_CODE) => {
                        self.print_esc(StrNumber(2035));
                    }
                    CurValLevel(GLUE_STRETCH_CODE) => {
                        self.print_esc(StrNumber(2036));
                    }
                    CurValLevel(GLUE_SHRINK_CODE) => {
                        self.print_esc(StrNumber(2037));
                    }
                    CurValLevel(MU_TO_GLUE_CODE) => {
                        self.print_esc(StrNumber(2038));
                    }
                    CurValLevel(GLUE_TO_MU_CODE) => {
                        self.print_esc(StrNumber(2039));
                    }
                    CurValLevel(PDFTEX_VERSION_CODE) => {
                        self.print_esc(StrNumber(756));
                    }
                    CurValLevel(PDF_LAST_OBJ_CODE) => {
                        self.print_esc(StrNumber(757));
                    }
                    CurValLevel(PDF_LAST_XFORM_CODE) => {
                        self.print_esc(StrNumber(758));
                    }
                    CurValLevel(PDF_LAST_XIMAGE_CODE) => {
                        self.print_esc(StrNumber(759));
                    }
                    CurValLevel(PDF_LAST_XIMAGE_PAGES_CODE) => {
                        self.print_esc(StrNumber(760));
                    }
                    CurValLevel(PDF_LAST_ANNOT_CODE) => {
                        self.print_esc(StrNumber(761));
                    }
                    CurValLevel(PDF_LAST_X_POS_CODE) => {
                        self.print_esc(StrNumber(762));
                    }
                    CurValLevel(PDF_LAST_Y_POS_CODE) => {
                        self.print_esc(StrNumber(763));
                    }
                    CurValLevel(PDF_RETVAL_CODE) => {
                        self.print_esc(StrNumber(764));
                    }
                    CurValLevel(PDF_LAST_XIMAGE_COLORDEPTH_CODE) => {
                        self.print_esc(StrNumber(765));
                    }
                    CurValLevel(ELAPSED_TIME_CODE) => {
                        self.print_esc(StrNumber(766));
                    }
                    CurValLevel(PDF_SHELL_ESCAPE_CODE) => {
                        self.print_esc(StrNumber(767));
                    }
                    CurValLevel(RANDOM_SEED_CODE) => {
                        self.print_esc(StrNumber(768));
                    }
                    CurValLevel(PDF_LAST_LINK_CODE) => {
                        self.print_esc(StrNumber(769));
                    }
                    _ => {
                        self.print_esc(StrNumber(755));
                    }
                };
            }
            CONVERT => {
                match chr_code {
                    NUMBER_CODE => {
                        self.print_esc(StrNumber(828));
                    }
                    ROMAN_NUMERAL_CODE => {
                        self.print_esc(StrNumber(829));
                    }
                    STRING_CODE => {
                        self.print_esc(StrNumber(830));
                    }
                    MEANING_CODE => {
                        self.print_esc(StrNumber(831));
                    }
                    FONT_NAME_CODE => {
                        self.print_esc(StrNumber(832));
                    }
                    ETEX_REVISION_CODE => {
                        self.print_esc(StrNumber(861));
                    }
                    EXPANDED_CODE => {
                        self.print_esc(StrNumber(833));
                    }
                    PDFTEX_REVISION_CODE => {
                        self.print_esc(StrNumber(834));
                    }
                    PDFTEX_BANNER_CODE => {
                        self.print_esc(StrNumber(835));
                    }
                    PDF_FONT_NAME_CODE => {
                        self.print_esc(StrNumber(836));
                    }
                    PDF_FONT_OBJNUM_CODE => {
                        self.print_esc(StrNumber(837));
                    }
                    PDF_FONT_SIZE_CODE => {
                        self.print_esc(StrNumber(838));
                    }
                    PDF_PAGE_REF_CODE => {
                        self.print_esc(StrNumber(839));
                    }
                    LEFT_MARGIN_KERN_CODE => {
                        self.print_esc(StrNumber(840));
                    }
                    RIGHT_MARGIN_KERN_CODE => {
                        self.print_esc(StrNumber(841));
                    }
                    PDF_XFORM_NAME_CODE => {
                        self.print_esc(StrNumber(842));
                    }
                    PDF_ESCAPE_STRING_CODE => {
                        self.print_esc(StrNumber(843));
                    }
                    PDF_ESCAPE_NAME_CODE => {
                        self.print_esc(StrNumber(844));
                    }
                    PDF_ESCAPE_HEX_CODE => {
                        self.print_esc(StrNumber(845));
                    }
                    PDF_UNESCAPE_HEX_CODE => {
                        self.print_esc(StrNumber(846));
                    }
                    PDF_CREATION_DATE_CODE => {
                        self.print_esc(StrNumber(847));
                    }
                    PDF_FILE_MOD_DATE_CODE => {
                        self.print_esc(StrNumber(848));
                    }
                    PDF_FILE_SIZE_CODE => {
                        self.print_esc(StrNumber(849));
                    }
                    PDF_MDFIVE_SUM_CODE => {
                        self.print_esc(StrNumber(850));
                    }
                    PDF_FILE_DUMP_CODE => {
                        self.print_esc(StrNumber(851));
                    }
                    PDF_MATCH_CODE => {
                        self.print_esc(StrNumber(852));
                    }
                    PDF_LAST_MATCH_CODE => {
                        self.print_esc(StrNumber(853));
                    }
                    PDF_STRCMP_CODE => {
                        self.print_esc(StrNumber(854));
                    }
                    PDF_COLORSTACK_INIT_CODE => {
                        self.print_esc(StrNumber(855));
                    }
                    UNIFORM_DEVIATE_CODE => {
                        self.print_esc(StrNumber(856));
                    }
                    NORMAL_DEVIATE_CODE => {
                        self.print_esc(StrNumber(857));
                    }
                    PDF_INSERT_HT_CODE => {
                        self.print_esc(StrNumber(859));
                    }
                    PDF_XIMAGE_BBOX_CODE => {
                        self.print_esc(StrNumber(860));
                    }
                    _ => {
                        self.print_esc(StrNumber(858));
                    }
                };
            }
            IF_TEST => {
                if chr_code >= UNLESS_CODE {
                    self.print_esc(StrNumber(918));
                }
                match chr_code % UNLESS_CODE {
                    IF_CAT_CODE => {
                        self.print_esc(StrNumber(901));
                    }
                    IF_INT_CODE => {
                        self.print_esc(StrNumber(902));
                    }
                    IF_DIM_CODE => {
                        self.print_esc(StrNumber(903));
                    }
                    IF_ODD_CODE => {
                        self.print_esc(StrNumber(904));
                    }
                    IF_VMODE_CODE => {
                        self.print_esc(StrNumber(905));
                    }
                    IF_HMODE_CODE => {
                        self.print_esc(StrNumber(906));
                    }
                    IF_MMODE_CODE => {
                        self.print_esc(StrNumber(907));
                    }
                    IF_INNER_CODE => {
                        self.print_esc(StrNumber(908));
                    }
                    IF_VOID_CODE => {
                        self.print_esc(StrNumber(909));
                    }
                    IF_HBOX_CODE => {
                        self.print_esc(StrNumber(910));
                    }
                    IF_VBOX_CODE => {
                        self.print_esc(StrNumber(911));
                    }
                    IFX_CODE => {
                        self.print_esc(StrNumber(912));
                    }
                    IF_EOF_CODE => {
                        self.print_esc(StrNumber(913));
                    }
                    IF_TRUE_CODE => {
                        self.print_esc(StrNumber(914));
                    }
                    IF_FALSE_CODE => {
                        self.print_esc(StrNumber(915));
                    }
                    IF_CASE_CODE => {
                        self.print_esc(StrNumber(916));
                    }
                    IF_PDFPRIMITIVE_CODE => {
                        self.print_esc(StrNumber(917));
                    }
                    IF_DEF_CODE => {
                        self.print_esc(StrNumber(2015));
                    }
                    IF_CS_CODE => {
                        self.print_esc(StrNumber(2016));
                    }
                    IF_FONT_CHAR_CODE => {
                        self.print_esc(StrNumber(2017));
                    }
                    IF_IN_CSNAME_CODE => {
                        self.print_esc(StrNumber(2018));
                    }
                    IF_PDFABS_NUM_CODE => {
                        self.print_esc(StrNumber(2019));
                    }
                    IF_PDFABS_DIM_CODE => {
                        self.print_esc(StrNumber(2020));
                    }
                    _ => {
                        self.print_esc(StrNumber(900));
                    }
                };
            }
            FI_OR_ELSE => {
                if chr_code == FI_CODE {
                    self.print_esc(StrNumber(919));
                } else if chr_code == OR_CODE {
                    self.print_esc(StrNumber(920));
                } else {
                    self.print_esc(StrNumber(921));
                };
            }
            TAB_MARK => {
                if chr_code == SPAN_CODE {
                    self.print_esc(StrNumber(1297));
                } else {
                    self.print(1301);
                    self.print(chr_code);
                };
            }
            CAR_RET => {
                if chr_code == CR_CODE {
                    self.print_esc(StrNumber(1298));
                } else {
                    self.print_esc(StrNumber(1299));
                };
            }
            SET_PAGE_DIMEN => {
                match chr_code {
                    0 => {
                        self.print_esc(StrNumber(1375));
                    }
                    1 => {
                        self.print_esc(StrNumber(1376));
                    }
                    2 => {
                        self.print_esc(StrNumber(1377));
                    }
                    3 => {
                        self.print_esc(StrNumber(1378));
                    }
                    4 => {
                        self.print_esc(StrNumber(1379));
                    }
                    5 => {
                        self.print_esc(StrNumber(1380));
                    }
                    6 => {
                        self.print_esc(StrNumber(1381));
                    }
                    _ => {
                        self.print_esc(StrNumber(1382));
                    }
                };
            }
            STOP => {
                if chr_code == 1 {
                    self.print_esc(StrNumber(1429));
                } else {
                    self.print_esc(StrNumber(352));
                };
            }
            HSKIP => {
                match chr_code {
                    SKIP_CODE => {
                        self.print_esc(StrNumber(1430));
                    }
                    FIL_CODE => {
                        self.print_esc(StrNumber(1431));
                    }
                    FILL_CODE => {
                        self.print_esc(StrNumber(1432));
                    }
                    SS_CODE => {
                        self.print_esc(StrNumber(1433));
                    }
                    _ => {
                        self.print_esc(StrNumber(1434));
                    }
                };
            }
            VSKIP => {
                match chr_code {
                    SKIP_CODE => {
                        self.print_esc(StrNumber(1435));
                    }
                    FIL_CODE => {
                        self.print_esc(StrNumber(1436));
                    }
                    FILL_CODE => {
                        self.print_esc(StrNumber(1437));
                    }
                    SS_CODE => {
                        self.print_esc(StrNumber(1438));
                    }
                    _ => {
                        self.print_esc(StrNumber(1439));
                    }
                };
            }
            MSKIP => {
                self.print_esc(StrNumber(345));
            }
            KERN => {
                self.print_esc(StrNumber(324));
            }
            MKERN => {
                self.print_esc(StrNumber(351));
            }
            HMOVE => {
                if chr_code == 1 {
                    self.print_esc(StrNumber(1457));
                } else {
                    self.print_esc(StrNumber(1458));
                };
            }
            VMOVE => {
                if chr_code == 1 {
                    self.print_esc(StrNumber(1459));
                } else {
                    self.print_esc(StrNumber(1460));
                };
            }
            MAKE_BOX => {
                match chr_code {
                    BOX_CODE => {
                        self.print_esc(StrNumber(424));
                    }
                    COPY_CODE => {
                        self.print_esc(StrNumber(1461));
                    }
                    LAST_BOX_CODE => {
                        self.print_esc(StrNumber(1462));
                    }
                    VSPLIT_CODE => {
                        self.print_esc(StrNumber(1370));
                    }
                    VTOP_CODE => {
                        self.print_esc(StrNumber(1463));
                    }
                    5 => {
                        self.print_esc(StrNumber(1372));
                    }
                    _ => {
                        self.print_esc(StrNumber(1464));
                    }
                };
            }
            LEADER_SHIP => {
                if chr_code == A_LEADERS {
                    self.print_esc(StrNumber(1466));
                } else if chr_code == C_LEADERS {
                    self.print_esc(StrNumber(1467));
                } else if chr_code == X_LEADERS {
                    self.print_esc(StrNumber(1468));
                } else {
                    self.print_esc(StrNumber(1465));
                };
            }
            START_PAR => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(1485));
                } else if chr_code == 1 {
                    self.print_esc(StrNumber(1484));
                } else {
                    self.print_esc(StrNumber(1486));
                };
            }
            REMOVE_ITEM => {
                if chr_code == GLUE_NODE.0 {
                    self.print_esc(StrNumber(1498));
                } else if chr_code == KERN_NODE.0 {
                    self.print_esc(StrNumber(1497));
                } else {
                    self.print_esc(StrNumber(1496));
                };
            }
            UN_HBOX => {
                if chr_code == COPY_CODE {
                    self.print_esc(StrNumber(1500));
                } else {
                    self.print_esc(StrNumber(1499));
                };
            }
            UN_VBOX => {
                if chr_code == COPY_CODE {
                    self.print_esc(StrNumber(1502));
                } else if chr_code == LAST_BOX_CODE {
                    self.print_esc(StrNumber(2049));
                } else if chr_code == VSPLIT_CODE {
                    self.print_esc(StrNumber(2050));
                } else {
                    self.print_esc(StrNumber(1501));
                };
            }
            DISCRETIONARY => {
                if chr_code == 1 {
                    self.print_esc(StrNumber(45));
                } else {
                    self.print_esc(StrNumber(360));
                };
            }
            EQ_NO => {
                if chr_code == 1 {
                    self.print_esc(StrNumber(1534));
                } else {
                    self.print_esc(StrNumber(1533));
                };
            }
            MATH_COMP => {
                match Type(chr_code) {
                    ORD_NOAD => {
                        self.print_esc(StrNumber(1264));
                    }
                    OP_NOAD => {
                        self.print_esc(StrNumber(1265));
                    }
                    BIN_NOAD => {
                        self.print_esc(StrNumber(1266));
                    }
                    REL_NOAD => {
                        self.print_esc(StrNumber(1267));
                    }
                    OPEN_NOAD => {
                        self.print_esc(StrNumber(1268));
                    }
                    CLOSE_NOAD => {
                        self.print_esc(StrNumber(1269));
                    }
                    PUNCT_NOAD => {
                        self.print_esc(StrNumber(1270));
                    }
                    INNER_NOAD => {
                        self.print_esc(StrNumber(1271));
                    }
                    UNDER_NOAD => {
                        self.print_esc(StrNumber(1273));
                    }
                    _ => {
                        self.print_esc(StrNumber(1272));
                    }
                };
            }
            LIMIT_SWITCH => {
                if chr_code == LIMITS {
                    self.print_esc(StrNumber(1277));
                } else if chr_code == NO_LIMITS {
                    self.print_esc(StrNumber(1278));
                } else {
                    self.print_esc(StrNumber(1535));
                };
            }
            MATH_STYLE => {
                self.print_style(chr_code);
            }
            ABOVE => {
                match chr_code {
                    OVER_CODE => {
                        self.print_esc(StrNumber(1554));
                    }
                    ATOP_CODE => {
                        self.print_esc(StrNumber(1555));
                    }
                    3 => {
                        self.print_esc(StrNumber(1556));
                    }
                    4 => {
                        self.print_esc(StrNumber(1557));
                    }
                    5 => {
                        self.print_esc(StrNumber(1558));
                    }
                    _ => {
                        self.print_esc(StrNumber(1553));
                    }
                };
            }
            LEFT_RIGHT => {
                if chr_code == LEFT_NOAD.0 {
                    self.print_esc(StrNumber(1274));
                } else if chr_code == 1 {
                    self.print_esc(StrNumber(1276));
                } else {
                    self.print_esc(StrNumber(1275));
                };
            }
            PREFIX => {
                if chr_code == 1 {
                    self.print_esc(StrNumber(1578));
                } else if chr_code == 2 {
                    self.print_esc(StrNumber(1579));
                } else if chr_code == 8 {
                    self.print_esc(StrNumber(1592));
                } else {
                    self.print_esc(StrNumber(1580));
                };
            }
            DEF => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(1581));
                } else if chr_code == 1 {
                    self.print_esc(StrNumber(1582));
                } else if chr_code == 2 {
                    self.print_esc(StrNumber(1583));
                } else {
                    self.print_esc(StrNumber(1584));
                };
            }
            LET => {
                if chr_code != NORMAL {
                    self.print_esc(StrNumber(1602));
                } else {
                    self.print_esc(StrNumber(1601));
                };
            }
            SHORTHAND_DEF => {
                match chr_code {
                    CHAR_DEF_CODE => {
                        self.print_esc(StrNumber(1603));
                    }
                    MATH_CHAR_DEF_CODE => {
                        self.print_esc(StrNumber(1604));
                    }
                    COUNT_DEF_CODE => {
                        self.print_esc(StrNumber(1605));
                    }
                    DIMEN_DEF_CODE => {
                        self.print_esc(StrNumber(1606));
                    }
                    SKIP_DEF_CODE => {
                        self.print_esc(StrNumber(1607));
                    }
                    MU_SKIP_DEF_CODE => {
                        self.print_esc(StrNumber(1608));
                    }
                    _ => {
                        self.print_esc(StrNumber(1609));
                    }
                };
            }
            CHAR_GIVEN => {
                self.print_esc(StrNumber(581));
                self.print_hex(chr_code);
            }
            MATH_GIVEN => {
                self.print_esc(StrNumber(594));
                self.print_hex(chr_code);
            }
            DEF_CODE => {
                if chr_code == CAT_CODE_BASE {
                    self.print_esc(StrNumber(430));
                } else if chr_code == MATH_CODE_BASE {
                    self.print_esc(StrNumber(434));
                } else if chr_code == LC_CODE_BASE {
                    self.print_esc(StrNumber(431));
                } else if chr_code == UC_CODE_BASE {
                    self.print_esc(StrNumber(432));
                } else if chr_code == SF_CODE_BASE {
                    self.print_esc(StrNumber(433));
                } else {
                    self.print_esc(StrNumber(530));
                };
            }
            DEF_FAMILY => {
                self.print_size(chr_code - MATH_FONT_BASE);
            }
            HYPH_DATA => {
                if chr_code == 1 {
                    self.print_esc(StrNumber(1356));
                } else {
                    self.print_esc(StrNumber(1344));
                };
            }
            ASSIGN_FONT_INT => {
                match chr_code {
                    0 => {
                        self.print_esc(StrNumber(1627));
                    }
                    1 => {
                        self.print_esc(StrNumber(1628));
                    }
                    2 => {
                        self.print_esc(StrNumber(1629));
                    }
                    3 => {
                        self.print_esc(StrNumber(1630));
                    }
                    4 => {
                        self.print_esc(StrNumber(1631));
                    }
                    5 => {
                        self.print_esc(StrNumber(1632));
                    }
                    7 => {
                        self.print_esc(StrNumber(1633));
                    }
                    8 => {
                        self.print_esc(StrNumber(1634));
                    }
                    9 => {
                        self.print_esc(StrNumber(1635));
                    }
                    10 => {
                        self.print_esc(StrNumber(1636));
                    }
                    11 => {
                        self.print_esc(StrNumber(1637));
                    }
                    6 => {
                        self.print_esc(StrNumber(1638));
                    }
                    _ => {}
                };
            }
            SET_FONT => {
                self.print(1645);
                self.slow_print(self.fonts.font_name[chr_code as usize].0);
                if self.fonts.font_size[chr_code as usize]
                    != self.fonts.font_dsize[chr_code as usize]
                {
                    self.print(884);
                    self.print_scaled(self.fonts.font_size[chr_code as usize]);
                    self.print(314);
                }
            }
            SET_INTERACTION => {
                match Interaction(chr_code) {
                    BATCH_MODE => {
                        self.print_esc(StrNumber(276));
                    }
                    NONSTOP_MODE => {
                        self.print_esc(StrNumber(277));
                    }
                    SCROLL_MODE => {
                        self.print_esc(StrNumber(278));
                    }
                    _ => {
                        self.print_esc(StrNumber(1646));
                    }
                };
            }
            IN_STREAM => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(1648));
                } else {
                    self.print_esc(StrNumber(1647));
                };
            }
            MESSAGE => {
                if chr_code == 0 {
                    self.print_esc(StrNumber(1649));
                } else {
                    self.print_esc(StrNumber(1650));
                };
            }
            CASE_SHIFT => {
                if chr_code == LC_CODE_BASE {
                    self.print_esc(StrNumber(1656));
                } else {
                    self.print_esc(StrNumber(1657));
                };
            }
            XRAY => {
                match chr_code {
                    SHOW_BOX_CODE => {
                        self.print_esc(StrNumber(1659));
                    }
                    SHOW_THE_CODE => {
                        self.print_esc(StrNumber(1660));
                    }
                    SHOW_LISTS_CODE => {
                        self.print_esc(StrNumber(1661));
                    }
                    SHOW_GROUPS => {
                        self.print_esc(StrNumber(1986));
                    }
                    SHOW_TOKENS => {
                        self.print_esc(StrNumber(1988));
                    }
                    SHOW_IFS => {
                        self.print_esc(StrNumber(1991));
                    }
                    _ => {
                        self.print_esc(StrNumber(1658));
                    }
                };
            }
            UNDEFINED_CS => {
                self.print(1668);
            }
            CALL | LONG_CALL | OUTER_CALL | LONG_OUTER_CALL => {
                n = cmd.0 - CALL.0;
                if self.memory.info(self.memory.link(Pointer(chr_code)))
                    == PROTECTED_TOKEN
                {
                    n += 4;
                }
                if odd(n / 4) {
                    self.print_esc(StrNumber(1592));
                }
                if odd(n) {
                    self.print_esc(StrNumber(1578));
                }
                if odd(n / 2) {
                    self.print_esc(StrNumber(1579));
                }
                if n > 0 {
                    self.print_char(32);
                }
                self.print(1669);
            }
            END_TEMPLATE => {
                self.print_esc(StrNumber(1670));
            }
            EXTENSION => {
                match chr_code {
                    OPEN_NODE => {
                        self.print_esc(StrNumber(1705));
                    }
                    WRITE_NODE => {
                        self.print_esc(StrNumber(670));
                    }
                    CLOSE_NODE => {
                        self.print_esc(StrNumber(1706));
                    }
                    SPECIAL_NODE => {
                        self.print_esc(StrNumber(1707));
                    }
                    IMMEDIATE_CODE => {
                        self.print_esc(StrNumber(1708));
                    }
                    SET_LANGUAGE_CODE => {
                        self.print_esc(StrNumber(1709));
                    }
                    15 => {
                        self.print_esc(StrNumber(1720));
                    }
                    25 => {
                        self.print_esc(StrNumber(1733));
                    }
                    19 => {
                        self.print_esc(StrNumber(1724));
                    }
                    17 => {
                        self.print_esc(StrNumber(1722));
                    }
                    22 => {
                        self.print_esc(StrNumber(1727));
                    }
                    27 => {
                        self.print_esc(StrNumber(1736));
                    }
                    34 => {
                        self.print_esc(StrNumber(1743));
                    }
                    28 => {
                        self.print_esc(StrNumber(1735));
                    }
                    24 => {
                        self.print_esc(StrNumber(1732));
                    }
                    7 => {
                        self.print_esc(StrNumber(1710));
                    }
                    40 => {
                        self.print_esc(StrNumber(1121));
                    }
                    41 => {
                        self.print_esc(StrNumber(1711));
                    }
                    42 => {
                        self.print_esc(StrNumber(1712));
                    }
                    43 => {
                        self.print_esc(StrNumber(1713));
                    }
                    29 => {
                        self.print_esc(StrNumber(1737));
                    }
                    30 => {
                        self.print_esc(StrNumber(1738));
                    }
                    26 => {
                        self.print_esc(StrNumber(1734));
                    }
                    9 => {
                        self.print_esc(StrNumber(1714));
                    }
                    18 => {
                        self.print_esc(StrNumber(1723));
                    }
                    10 => {
                        self.print_esc(StrNumber(1715));
                    }
                    12 => {
                        self.print_esc(StrNumber(1717));
                    }
                    14 => {
                        self.print_esc(StrNumber(1719));
                    }
                    23 => {
                        self.print_esc(StrNumber(1728));
                    }
                    36 => {
                        self.print_esc(StrNumber(1729));
                    }
                    38 => {
                        self.print_esc(StrNumber(1731));
                    }
                    37 => {
                        self.print_esc(StrNumber(1730));
                    }
                    16 => {
                        self.print_esc(StrNumber(1721));
                    }
                    21 => {
                        self.print_esc(StrNumber(1726));
                    }
                    20 => {
                        self.print_esc(StrNumber(1725));
                    }
                    31 => {
                        self.print_esc(StrNumber(1739));
                    }
                    32 => {
                        self.print_esc(StrNumber(1740));
                    }
                    11 => {
                        self.print_esc(StrNumber(1716));
                    }
                    13 => {
                        self.print_esc(StrNumber(1718));
                    }
                    33 => {
                        self.print_esc(StrNumber(1741));
                    }
                    35 => {
                        self.print_esc(StrNumber(1742));
                    }
                    44 => {
                        self.print_esc(StrNumber(1745));
                    }
                    39 => {
                        self.print_esc(StrNumber(1744));
                    }
                    45 => {
                        self.print_esc(StrNumber(1746));
                    }
                    46 => {
                        self.print_esc(StrNumber(1747));
                    }
                    47 => {
                        self.print_esc(StrNumber(1748));
                    }
                    48 => {
                        self.print_esc(StrNumber(1749));
                    }
                    49 => {
                        self.print_esc(StrNumber(1750));
                    }
                    50 => {
                        self.print_esc(StrNumber(1751));
                    }
                    _ => {
                        self.print(1752);
                    }
                };
            }
            _ => {
                self.print(641);
            }
        };
    }

    /// Here is a procedure that displays the current command.
    ///
    /// §327
    pub fn show_cur_cmd_chr(&mut self) {
        let mut n: i32 = 0;
        let mut l: i32 = 0;
        let mut p: Pointer = Pointer(0);
        self.begin_diagnostic();
        self.print_nl(StrNumber(123));
        if self.modes.mode() != self.modes.shown_mode {
            self.print_mode(self.modes.mode());
            self.print(642);
            self.modes.shown_mode = self.modes.mode();
        }
        self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
        if self.equivalents.tracing_ifs() > 0 {
            if self.input.cur_cmd >= IF_TEST {
                if self.input.cur_cmd <= FI_OR_ELSE {
                    self.print(642);
                    if self.input.cur_cmd == FI_OR_ELSE {
                        self.print_cmd_chr(IF_TEST, self.conditionals.cur_if);
                        self.print_char(32);
                        n = 0;
                        l = self.conditionals.if_line;
                    } else {
                        n = 1;
                        l = self.input.line;
                    };
                    p = self.conditionals.cond_ptr;
                    while p != 0 {
                        n += 1;
                        p = self.memory.link(p);
                    }
                    self.print(643);
                    self.print_int(n);
                    self.print_char(41);
                    if l != 0 {
                        self.print(1992);
                        self.print_int(l);
                    }
                }
            }
        }
        self.print_char(125);
        self.end_diagnostic(false);
    }
}
