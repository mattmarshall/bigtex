//! The command codes and the internal quantities.
//!
//! Methods of [`Mf`]:
//!
//! - [`print_type`](crate::Mf::print_type): Variables and capsules in METAFONT have a variety of “types,” distinguished by the following code numbers:
//! - [`end_diagnostic`](crate::Mf::end_diagnostic): Restore proper conditions after tracing.
//! - [`print_diagnostic`](crate::Mf::print_diagnostic): We will occasionally use `begin_diagnostic` in connection with line-number printing, as follows. (The parameter `s` is typically `"Path"` or `"Cycle spec"`, etc.)
//! - [`print_op`](crate::Mf::print_op): Primitive operations that produce values have a secondary identification code in addition to their command code; it’s something like genera and species.
//!
//! # The command codes
//!
//! Part 12 of the book, §186 to §199.
//!
//! ## §186
//!
//! Before we can go much further, we need to define symbolic names for the internal
//! code numbers that represent the various commands obeyed by METAFONT. These codes
//! are somewhat arbitrary, but not completely so. For example,
//! some codes have been made adjacent so that `case` statements in the
//! program need not consider cases that are widely spaced, or so that `case`
//! statements can be replaced by `if` statements. A command can begin an
//! expression if and only if its code lies between [`min_primary_command`] and
//! [`max_primary_command`], inclusive. The first token of a statement that doesn’t
//! begin with an expression has a command code between [`min_command`] and
//! [`max_statement_command`], inclusive. The ordering of the highest-numbered
//! commands (`comma<semicolon<end_group<stop`) is crucial for the parsing
//! and error-recovery methods of this program.
//!
//! At any rate, here is the list, for future reference.
//!
//! ## §188
//!
//! Values inside METAFONT are stored in two-word nodes that have a [`name_type`]
//! as well as a [`type`]. The possibilities for [`name_type`] are defined
//! here; they will be explained in more detail later.
//!
//! ## §190
//!
//! METAFONT also has a bunch of internal parameters that a user might want to
//! fuss with. Every such parameter has an identifying code number, defined here.
//!
//! ## §192
//!
//! The symbolic names for internal quantities are put into METAFONT’s hash table
//! by using a routine called [`primitive`], which will be defined later. Let us
//! enter them now, so that we don’t have to list all those names again
//! anywhere else.
//!
//! ## §193
//!
//! Well, we do have to list the names one more time, for use in symbolic
//! printouts.
//!
//! ## §196
//!
//! Of course we had better declare a few more global variables, if the previous
//! routines are going to work.
//!
//! ## §198
//!
//! The 256 `ASCII_code` characters are grouped into classes by means of
//! the [`char_class`] table. Individual class numbers have no semantic
//! or syntactic significance, except in a few instances defined here.
//! There’s also `max_class`, which can be used as a basis for additional
//! class numbers in nonstandard extensions of METAFONT.
//!
//! ## §199
//!
//! If changes are made to accommodate non-ASCII character sets, they should
//! follow the guidelines in Appendix C of *The METAFONTbook*.
//!
//! [`char_class`]: field@crate::symbols::commands::Internals::char_class
//! [`max_primary_command`]: crate::symbols::commands::MAX_PRIMARY_COMMAND
//! [`max_statement_command`]: crate::symbols::commands::MAX_STATEMENT_COMMAND
//! [`min_command`]: crate::symbols::commands::MIN_COMMAND
//! [`min_primary_command`]: crate::symbols::commands::MIN_PRIMARY_COMMAND
//! [`name_type`]: crate::memory::Memory::name_type
//! [`primitive`]: crate::Mf::primitive
//! [`type`]: crate::memory::Memory::type_

use crate::Mf;
use crate::arith::Scaled;
use crate::print::{Printer, Selector, TERM_AND_LOG};
use crate::errors::{ErrorState, SPOTLESS, WARNING_ISSUED};
use crate::memory::tokens::{NameType, Type};
use crate::input::lexer::CurCmd;
use pascal_rt::boxed;

/// Add to edges (`addto`).
///
/// §186
pub const ADD_TO_COMMAND: CurCmd = CurCmd(18);

/// The operator ‘`&`’.
///
/// §186
pub const AMPERSAND: CurCmd = CurCmd(48);

/// The operator ‘`and`’.
///
/// §186
pub const AND_COMMAND: CurCmd = CurCmd(52);

/// Operation code for `and`.
///
/// §189
pub const AND_OP: i32 = 76;

/// Operation code for `angle`.
///
/// §189
pub const ANGLE_OP: i32 = 67;

/// Operation code for `ASCII`.
///
/// §189
pub const ASCII_OP: i32 = 49;

/// The operator ‘`:=`’.
///
/// §186
pub const ASSIGNMENT: CurCmd = CurCmd(77);

/// [`name_type`] in an attribute node.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const ATTR: NameType = NameType(4);

/// Bounded tension value (`atleast`).
///
/// §186
pub const AT_LEAST: i32 = 59;

/// The operator ‘`at`’.
///
/// §186
pub const AT_TOKEN: i32 = 72;

/// Controls path modification to “good” points.
///
/// §190
pub const AUTOROUNDING: i32 = 36;

/// The operator ‘`||:`’.
///
/// §186
pub const BCHAR_LABEL: CurCmd = CurCmd(79);

/// Beginning of a group (`begingroup`).
///
/// §186
pub const BEGIN_GROUP: CurCmd = CurCmd(32);

/// `boolean` with a known value.
///
/// §187
pub const BOOLEAN_TYPE: Type = Type(2);

/// The boundary character for ligatures.
///
/// §190
pub const BOUNDARY_CHAR: i32 = 41;

/// [`name_type`] in stashed-away subexpressions.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const CAPSULE: NameType = NameType(11);

/// A value that has been put into a token list.
///
/// §186
pub const CAPSULE_TOKEN: CurCmd = CurCmd(38);

/// The number of the next character to be output.
///
/// §190
pub const CHAR_CODE: i32 = 18;

/// The depth of the next character to be output.
///
/// §190
pub const CHAR_DP: i32 = 22;

/// The device’s `x` movement for the next character, in pixels.
///
/// §190
pub const CHAR_DX: i32 = 24;

/// The device’s `y` movement for the next character, in pixels.
///
/// §190
pub const CHAR_DY: i32 = 25;

/// Operation code for `charexists`.
///
/// §189
pub const CHAR_EXISTS_OP: i32 = 66;

/// The extension code of the next character to be output.
///
/// §190
pub const CHAR_EXT: i32 = 19;

/// The height of the next character to be output.
///
/// §190
pub const CHAR_HT: i32 = 21;

/// The italic correction of the next character to be output.
///
/// §190
pub const CHAR_IC: i32 = 23;

/// Operation code for `char`.
///
/// §189
pub const CHAR_OP: i32 = 50;

/// The width of the next character to be output.
///
/// §190
pub const CHAR_WD: i32 = 20;

/// The operator ‘`:`’.
///
/// §186
pub const COLON: CurCmd = CurCmd(81);

/// The operator ‘`,`’, must be `colon+1`.
///
/// §186
pub const COMMA: CurCmd = CurCmd(82);

/// Operation code for `&`.
///
/// §189
pub const CONCATENATE: i32 = 83;

/// Specify control points explicitly (`controls`).
///
/// §186
pub const CONTROLS: CurCmd = CurCmd(57);

/// Operation code for `cosd`.
///
/// §189
pub const COS_D_OP: i32 = 63;

/// Cull and normalize edges (`cull`).
///
/// §186
pub const CULL_COMMAND: CurCmd = CurCmd(19);

/// The operator ‘`keeping`’ or ‘`dropping`’.
///
/// §186
pub const CULL_OP: CurCmd = CurCmd(67);

/// Specify curl at an end knot ([`curl`]).
///
/// §186
///
/// [`curl`]: crate::paths::CURL
pub const CURL_COMMAND: CurCmd = CurCmd(60);

/// Close a cyclic path (`cycle`).
///
/// §186
pub const CYCLE: CurCmd = CurCmd(36);

/// Operation code for [`cycle`].
///
/// §189
///
/// [`cycle`]: crate::symbols::commands::CYCLE
pub const CYCLE_OP: i32 = 68;

/// The current day of the month.
///
/// §190
pub const DAY: i32 = 16;

/// Operation code for `decimal`.
///
/// §189
pub const DECIMAL: i32 = 42;

/// A macro defined by the user.
///
/// §186
pub const DEFINED_MACRO: CurCmd = CurCmd(10);

/// Define a pair of delimiters (`delimiters`).
///
/// §186
pub const DELIMITERS: CurCmd = CurCmd(27);

/// A linear combination with [`fraction`] coefficients.
///
/// §187
///
/// [`fraction`]: crate::arith::Fraction
pub const DEPENDENT: i32 = 17;

/// The unit of measure used for `char_wd..char_ic`, in points.
///
/// §190
pub const DESIGN_SIZE: i32 = 26;

/// The class number of `0123456789`.
///
/// §198
pub const DIGIT_CLASS: i32 = 0;

/// Operation code for `directiontime`.
///
/// §189
pub const DIRECTION_TIME_OF: i32 = 96;

/// Online graphic output ([`display`]).
///
/// §186
///
/// [`display`]: crate::edges::display::Display
pub const DISPLAY_COMMAND: CurCmd = CurCmd(11);

/// The operator ‘`::`’.
///
/// §186
pub const DOUBLE_COLON: CurCmd = CurCmd(80);

/// End a group (`endgroup`), must be `semicolon+1`.
///
/// §186
pub const END_GROUP: CurCmd = CurCmd(84);

/// The operator ‘`=`’.
///
/// §186
pub const EQUALS: CurCmd = CurCmd(51);

/// Operation code for `=`.
///
/// §189
pub const EQUAL_TO: i32 = 81;

/// Designate a starting token (`everyjob`).
///
/// §186
pub const EVERY_JOB_COMMAND: CurCmd = CurCmd(26);

/// Premature exit from a loop (`exitif`).
///
/// §186
pub const EXIT_TEST: CurCmd = CurCmd(6);

/// Look ahead one token.
///
/// §186
pub const EXPAND_AFTER: CurCmd = CurCmd(9);

/// An operator at the expression level (e.g., ‘`<`’).
///
/// §186
pub const EXPRESSION_BINARY: CurCmd = CurCmd(50);

/// A macro defined by `tertiarydef`.
///
/// §186
pub const EXPRESSION_TERTIARY_MACRO: i32 = 49;

/// Operation code for `false`.
///
/// §189
pub const FALSE_CODE: i32 = 31;

/// Extra darkness of diagonal lines.
///
/// §190
pub const FILLIN: i32 = 38;

/// Delimiters for conditionals (`elseif`, `else`, `fi`).
///
/// §186
pub const FI_OR_ELSE: CurCmd = CurCmd(2);

/// Operation code for `floor`.
///
/// §189
pub const FLOOR_OP: i32 = 64;

/// Positive if font metric output is to be produced.
///
/// §190
pub const FONTMAKING: i32 = 33;

/// The operator ‘`from`’.
///
/// §186
pub const FROM_TOKEN: i32 = 70;

/// Subexpression that will become a `pen` at a higher level.
///
/// §187
pub const FUTURE_PEN: Type = Type(8);

/// Autorounding uses this pixel size.
///
/// §190
pub const GRANULARITY: i32 = 37;

/// Operation code for `>=`.
///
/// §189
pub const GREATER_OR_EQUAL: i32 = 80;

/// Operation code for `>`.
///
/// §189
pub const GREATER_THAN: i32 = 79;

/// Operation code for `hex`.
///
/// §189
pub const HEX_OP: i32 = 48;

/// The number of horizontal pixels per point.
///
/// §190
pub const HPPP: i32 = 27;

/// Conditional text (`if`).
///
/// §186
pub const IF_TEST: CurCmd = CurCmd(1);

/// `numeric` with unknown value.
///
/// §187
pub const INDEPENDENT: Type = Type(19);

/// Input a source file (`input`, `endinput`).
///
/// §186
pub const INPUT: CurCmd = CurCmd(3);

/// Save an internal quantity (`interim`).
///
/// §186
pub const INTERIM_COMMAND: CurCmd = CurCmd(13);

/// Internal numeric parameter (e.g., [`pausing`]).
///
/// §186
///
/// [`pausing`]: crate::symbols::commands::PAUSING
pub const INTERNAL_QUANTITY: CurCmd = CurCmd(40);

/// Operation code for `intersectiontimes`.
///
/// §189
pub const INTERSECT: i32 = 92;

/// Bad character in the input.
///
/// §198
pub const INVALID_CLASS: i32 = 20;

/// The operator ‘`inwindow`’.
///
/// §186
pub const IN_WINDOW: CurCmd = CurCmd(73);

/// Iterate (`for`, `forsuffixes`, `forever`, `endfor`).
///
/// §186
pub const ITERATION: CurCmd = CurCmd(4);

/// Operation code for `jobname`.
///
/// §189
pub const JOB_NAME_OP: i32 = 34;

/// `numeric` with a known value.
///
/// §187
pub const KNOWN: Type = Type(16);

/// Operation code for [`known`].
///
/// §189
///
/// [`known`]: crate::symbols::commands::KNOWN
pub const KNOWN_OP: i32 = 39;

/// The operator ‘`{`’.
///
/// §186
pub const LEFT_BRACE: CurCmd = CurCmd(46);

/// The operator ‘`[`’.
///
/// §186
pub const LEFT_BRACKET: CurCmd = CurCmd(63);

/// ‘`[`’.
///
/// §198
pub const LEFT_BRACKET_CLASS: i32 = 17;

/// The left delimiter of a matching pair.
///
/// §186
pub const LEFT_DELIMITER: CurCmd = CurCmd(31);

/// Operation code for [`length`].
///
/// §189
///
/// [`length`]: crate::strings::StringPool::length
pub const LENGTH_OP: i32 = 51;

/// Operation code for `<=`.
///
/// §189
pub const LESS_OR_EQUAL: i32 = 78;

/// Operation code for `<`.
///
/// §189
pub const LESS_THAN: i32 = 77;

/// Letters and the underline character.
///
/// §198
pub const LETTER_CLASS: i32 = 9;

/// Redefine a symbolic token (`let`).
///
/// §186
pub const LET_COMMAND: CurCmd = CurCmd(14);

/// The operators ‘[`kern`]’ and ‘`=:`’ and ‘`=:|`’, etc.
///
/// §186
///
/// [`kern`]: field@crate::output::metrics::Metrics::kern
pub const LIG_KERN_TOKEN: CurCmd = CurCmd(76);

/// Define a macro (`def`, `vardef`, etc.).
///
/// §186
pub const MACRO_DEF: CurCmd = CurCmd(16);

/// Special macro operators ([`quote`], `#@!`, etc.).
///
/// §186
///
/// [`quote`]: crate::input::macros::QUOTE
pub const MACRO_SPECIAL: CurCmd = CurCmd(61);

/// Operation code for `makepath`.
///
/// §189
pub const MAKE_PATH_OP: i32 = 44;

/// Operation code for `makepen`.
///
/// §189
pub const MAKE_PEN_OP: i32 = 45;

/// §186
pub const MAX_EXPRESSION_COMMAND: CurCmd = CurCmd(51);

/// §190
pub const MAX_GIVEN_INTERNAL: i32 = 41;

/// Should also be `numeric_token+1`.
///
/// §186
pub const MAX_PRIMARY_COMMAND: CurCmd = CurCmd(43);

/// §186
pub const MAX_SECONDARY_COMMAND: CurCmd = CurCmd(55);

/// §186
pub const MAX_STATEMENT_COMMAND: CurCmd = CurCmd(30);

/// §186
pub const MAX_SUFFIX_TOKEN: CurCmd = CurCmd(42);

/// §186
pub const MAX_TERTIARY_COMMAND: CurCmd = CurCmd(45);

/// Communicate to user (`message`, `errmessage`).
///
/// §186
pub const MESSAGE_COMMAND: CurCmd = CurCmd(25);

/// Operation code for `-`.
///
/// §189
pub const MINUS: i32 = 70;

/// §186
pub const MIN_COMMAND: CurCmd = CurCmd(11);

/// §186
pub const MIN_EXPRESSION_COMMAND: CurCmd = CurCmd(46);

/// §189
pub const MIN_OF: i32 = 94;

/// §186
pub const MIN_PRIMARY_COMMAND: CurCmd = CurCmd(30);

/// §186
pub const MIN_SECONDARY_COMMAND: CurCmd = CurCmd(52);

/// §186
pub const MIN_SUFFIX_TOKEN: CurCmd = CurCmd(40);

/// §186
pub const MIN_TERTIARY_COMMAND: CurCmd = CurCmd(43);

/// Set interaction level (`batchmode`, etc.).
///
/// §186
pub const MODE_COMMAND: CurCmd = CurCmd(23);

/// `the current month (e.g., 3 $\equiv$ March)`.
///
/// §190
pub const MONTH: i32 = 15;

/// Operation code for `mexp`.
///
/// §189
pub const M_EXP_OP: i32 = 60;

/// Operation code for `mlog`.
///
/// §189
pub const M_LOG_OP: i32 = 61;

/// Define a new internal quantity (`newinternal`).
///
/// §186
pub const NEW_INTERNAL: CurCmd = CurCmd(15);

/// Operation code for `normaldeviate`.
///
/// §189
pub const NORMAL_DEVIATE: i32 = 37;

/// Operation code for `not`.
///
/// §189
pub const NOT_OP: i32 = 41;

/// An operator without arguments (e.g., `normaldeviate`).
///
/// §186
pub const NULLARY: CurCmd = CurCmd(33);

/// Operation code for `nullpen`.
///
/// §189
pub const NULL_PEN_CODE: i32 = 33;

/// Operation code for `nullpicture`.
///
/// §189
pub const NULL_PICTURE_CODE: i32 = 32;

/// A numeric constant (e.g., `3.14159`).
///
/// §186
pub const NUMERIC_TOKEN: CurCmd = CurCmd(42);

/// Variable that has been declared `numeric` but not used.
///
/// §187
pub const NUMERIC_TYPE: Type = Type(15);

/// Operation code for `oct`.
///
/// §189
pub const OCT_OP: i32 = 47;

/// Operation code for `odd`.
///
/// §189
pub const ODD_OP: i32 = 38;

/// The operator ‘`of`’.
///
/// §186
pub const OF_TOKEN: CurCmd = CurCmd(69);

/// Define a window on the screen (`openwindow`).
///
/// §186
pub const OPEN_WINDOW: CurCmd = CurCmd(28);

/// Operation code for `or`.
///
/// §189
pub const OR_OP: i32 = 75;

/// Protection code added to command code.
///
/// §186
pub const OUTER_TAG: i32 = 86;

/// Operation code for `/`.
///
/// §189
pub const OVER: i32 = 72;

/// `pair` variable or capsule.
///
/// §187
pub const PAIR_TYPE: Type = Type(14);

/// Type of parameter (`primary`, `expr`, `suffix`, etc.).
///
/// §186
pub const PARAM_TYPE: CurCmd = CurCmd(56);

/// The operator ‘`..`’.
///
/// §186
pub const PATH_JOIN: CurCmd = CurCmd(47);

/// `path` with a known value.
///
/// §187
pub const PATH_TYPE: Type = Type(9);

/// Positive to display lines on the terminal before they are read.
///
/// §190
pub const PAUSING: i32 = 31;

/// Operation code for `pencircle`.
///
/// §189
pub const PEN_CIRCLE: i32 = 36;

/// Operation code for `penoffset`.
///
/// §189
pub const PEN_OFFSET_OF: i32 = 100;

/// `pen` with a known value.
///
/// §187
pub const PEN_TYPE: Type = Type(6);

/// The class number of ‘`%`’.
///
/// §198
pub const PERCENT_CLASS: i32 = 3;

/// The class number of ‘`.`’.
///
/// §198
pub const PERIOD_CLASS: i32 = 1;

/// `picture` with a known value.
///
/// §187
pub const PICTURE_TYPE: Type = Type(11);

/// Operation code for `+`.
///
/// §189
pub const PLUS: i32 = 69;

/// Either ‘`+`’ or ‘`-`’.
///
/// §186
pub const PLUS_OR_MINUS: CurCmd = CurCmd(43);

/// Operation code for `point`.
///
/// §189
pub const POINT_OF: i32 = 97;

/// Operation code for `postcontrol`.
///
/// §189
pub const POSTCONTROL_OF: i32 = 99;

/// Operation code for `precontrol`.
///
/// §189
pub const PRECONTROL_OF: i32 = 98;

/// Binary operation taking ‘`of`’ (e.g., `point`).
///
/// §186
pub const PRIMARY_BINARY: CurCmd = CurCmd(37);

/// Positive for proof mode, negative to suppress output.
///
/// §190
pub const PROOFING: i32 = 34;

/// Set protection flag (`outer`, `inner`).
///
/// §186
pub const PROTECTION_COMMAND: CurCmd = CurCmd(21);

/// A linear combination with [`scaled`] coefficients.
///
/// §187
///
/// [`scaled`]: crate::arith::Scaled
pub const PROTO_DEPENDENT: i32 = 18;

/// Operation code for `++`.
///
/// §189
pub const PYTHAG_ADD: i32 = 73;

/// Operation code for `+-+`.
///
/// §189
pub const PYTHAG_SUB: i32 = 74;

/// Initialize random number generator (`randomseed`).
///
/// §186
pub const RANDOM_SEED: CurCmd = CurCmd(24);

/// Operation code for `readstring`.
///
/// §189
pub const READ_STRING_OP: i32 = 35;

/// Do nothing (`\`).
///
/// §186
pub const RELAX: CurCmd = CurCmd(7);

/// Special command substituted for `endfor`.
///
/// §186
pub const REPEAT_LOOP: i32 = 5;

/// Operation code for `reverse`.
///
/// §189
pub const REVERSE: i32 = 43;

/// The operator ‘`}`’.
///
/// §186
pub const RIGHT_BRACE: CurCmd = CurCmd(65);

/// The operator ‘`]`’.
///
/// §186
pub const RIGHT_BRACKET: CurCmd = CurCmd(64);

/// ‘`]`’.
///
/// §198
pub const RIGHT_BRACKET_CLASS: i32 = 18;

/// The right delimiter of a matching pair.
///
/// §186
pub const RIGHT_DELIMITER: CurCmd = CurCmd(62);

/// The class number of ‘`)`’.
///
/// §198
pub const RIGHT_PAREN_CLASS: i32 = 8;

/// [`name_type`] at the top level of a variable.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const ROOT: NameType = NameType(0);

/// Operation code for `rotated`.
///
/// §189
pub const ROTATED_BY: i32 = 84;

/// Same, when the variable has been saved.
///
/// §188
pub const SAVED_ROOT: NameType = NameType(1);

/// Save a list of tokens (`save`).
///
/// §186
pub const SAVE_COMMAND: CurCmd = CurCmd(12);

/// Operation code for [`scaled`].
///
/// §189
///
/// [`scaled`]: crate::arith::Scaled
pub const SCALED_BY: i32 = 86;

/// Put a string into the input buffer.
///
/// §186
pub const SCAN_TOKENS: CurCmd = CurCmd(8);

/// An operator at the binary level (e.g., `shifted`).
///
/// §186
pub const SECONDARY_BINARY: CurCmd = CurCmd(55);

/// A macro defined by `primarydef`.
///
/// §186
pub const SECONDARY_PRIMARY_MACRO: i32 = 53;

/// The operator ‘`;`’, must be `comma+1`.
///
/// §186
pub const SEMICOLON: CurCmd = CurCmd(83);

/// Operation code for `shifted`.
///
/// §189
pub const SHIFTED_BY: i32 = 87;

/// Output a character (`shipout`).
///
/// §186
pub const SHIP_OUT_COMMAND: CurCmd = CurCmd(17);

/// Positive to stop after each `show` command.
///
/// §190
pub const SHOWSTOPPING: i32 = 32;

/// Diagnostic output (`show`, `showvariable`, etc.).
///
/// §186
pub const SHOW_COMMAND: CurCmd = CurCmd(22);

/// Operation code for `sind`.
///
/// §189
pub const SIN_D_OP: i32 = 62;

/// The operation ‘`skipto`’.
///
/// §186
pub const SKIP_TO: CurCmd = CurCmd(78);

/// Operation code for `slanted`.
///
/// §189
pub const SLANTED_BY: i32 = 85;

/// The operator ‘`/`’.
///
/// §186
pub const SLASH: CurCmd = CurCmd(54);

/// Positive if moves are to be “smoothed”.
///
/// §190
pub const SMOOTHING: i32 = 35;

/// The class number of spaces and nonstandard characters.
///
/// §198
pub const SPACE_CLASS: i32 = 2;

/// Output special info (`special`, `numspecial`).
///
/// §186
pub const SPECIAL_COMMAND: CurCmd = CurCmd(29);

/// Operation code for `sqrt`.
///
/// §189
pub const SQRT_OP: i32 = 59;

/// The operator ‘`step`’.
///
/// §186
pub const STEP_TOKEN: CurCmd = CurCmd(74);

/// End a job (`end`, `dump`), must be `end_group+1`.
///
/// §186
pub const STOP: CurCmd = CurCmd(85);

/// The class number of ‘`"`’.
///
/// §198
pub const STRING_CLASS: i32 = 4;

/// A string constant (e.g., `"hello"`).
///
/// §186
pub const STRING_TOKEN: CurCmd = CurCmd(39);

/// `string` with a known value.
///
/// §187
pub const STRING_TYPE: Type = Type(4);

/// Variable with subscripts and attributes.
///
/// §187
pub const STRUCTURED: Type = Type(21);

/// [`name_type`] where a [`structured`] branch occurs.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
/// [`structured`]: crate::symbols::commands::STRUCTURED
pub const STRUCTURED_ROOT: NameType = NameType(2);

/// Convert a suffix to a string (`str`).
///
/// §186
pub const STR_OP: CurCmd = CurCmd(35);

/// Operation code for `subpath`.
///
/// §189
pub const SUBPATH_OF: i32 = 95;

/// [`name_type`] in a subscript node.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const SUBSCR: NameType = NameType(3);

/// Operation code for `substring`.
///
/// §189
pub const SUBSTRING_OF: i32 = 94;

/// Variable defined with `vardef` and `@!#`.
///
/// §187
pub const SUFFIXED_MACRO: i32 = 23;

/// A symbolic token without a primitive meaning.
///
/// §186
pub const TAG_TOKEN: CurCmd = CurCmd(41);

/// Specify tension between knots (`tension`).
///
/// §186
pub const TENSION: CurCmd = CurCmd(58);

/// An operator at the tertiary level (e.g., ‘`++`’).
///
/// §186
pub const TERTIARY_BINARY: CurCmd = CurCmd(45);

/// A macro defined by `secondarydef`.
///
/// §186
pub const TERTIARY_SECONDARY_MACRO: i32 = 44;

/// Command for font metric info (`ligtable`, etc.).
///
/// §186
pub const TFM_COMMAND: CurCmd = CurCmd(20);

/// Variant of `addto` (`contour`, `doublepath`, `also`).
///
/// §186
pub const THING_TO_ADD: CurCmd = CurCmd(68);

/// The number of minutes past midnight when this job started.
///
/// §190
pub const TIME: i32 = 17;

/// Operation code for `*`.
///
/// §189
pub const TIMES: i32 = 71;

/// [`name_type`] in a numeric token or string token.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const TOKEN: NameType = NameType(12);

/// Variable name or suffix argument or text argument.
///
/// §187
pub const TOKEN_LIST: Type = Type(20);

/// Operation code for `totalweight`.
///
/// §189
pub const TOTAL_WEIGHT_OP: i32 = 46;

/// The operator ‘`to`’.
///
/// §186
pub const TO_TOKEN: i32 = 71;

/// Show capsules too.
///
/// §190
pub const TRACING_CAPSULES: i32 = 3;

/// Show the control points chosen for paths.
///
/// §190
pub const TRACING_CHOICES: i32 = 4;

/// Show commands and operations before they are performed.
///
/// §190
pub const TRACING_COMMANDS: i32 = 7;

/// Show digitized edges as they are computed.
///
/// §190
pub const TRACING_EDGES: i32 = 10;

/// Show each variable when it becomes known.
///
/// §190
pub const TRACING_EQUATIONS: i32 = 2;

/// Show macros before they are expanded.
///
/// §190
pub const TRACING_MACROS: i32 = 9;

/// Show long diagnostics on terminal and in the log file.
///
/// §190
pub const TRACING_ONLINE: i32 = 13;

/// Show digitized edges as they are output.
///
/// §190
pub const TRACING_OUTPUT: i32 = 11;

/// Show details of pens that are made.
///
/// §190
pub const TRACING_PENS: i32 = 6;

/// Show when a variable or internal is restored.
///
/// §190
pub const TRACING_RESTORES: i32 = 8;

/// Show subdivision of paths into octants before digitizing.
///
/// §190
pub const TRACING_SPECS: i32 = 5;

/// Show memory usage at end of job.
///
/// §190
pub const TRACING_STATS: i32 = 12;

/// Show titles online when they appear.
///
/// §190
pub const TRACING_TITLES: i32 = 1;

/// Operation code for `transformed`.
///
/// §189
pub const TRANSFORMED_BY: i32 = 88;

/// [`transform`] variable or capsule.
///
/// §187
///
/// [`transform`]: crate::parser::operations::Transform
pub const TRANSFORM_TYPE: Type = Type(13);

/// Operation code for `true`.
///
/// §189
pub const TRUE_CODE: i32 = 30;

/// Controls reorientation of clockwise paths.
///
/// §190
pub const TURNING_CHECK: i32 = 39;

/// Operation code for `turningnumber`.
///
/// §189
pub const TURNING_OP: i32 = 52;

/// Declare a type (`numeric`, `pair`, etc.).
///
/// §186
pub const TYPE_NAME: CurCmd = CurCmd(30);

/// An operator with one argument (e.g., `sqrt`).
///
/// §186
pub const UNARY: CurCmd = CurCmd(34);

/// No type has been declared.
///
/// §187
pub const UNDEFINED: Type = Type(0);

/// Operation code for `<>`.
///
/// §189
pub const UNEQUAL_TO: i32 = 82;

/// Operation code for `uniformdeviate`.
///
/// §189
pub const UNIFORM_DEVIATE: i32 = 65;

/// §187
pub const UNKNOWN_BOOLEAN: Type = Type(3);

/// Operation code for `unknown`.
///
/// §189
pub const UNKNOWN_OP: i32 = 40;

/// §187
pub const UNKNOWN_PATH: Type = Type(10);

/// §187
pub const UNKNOWN_PEN: Type = Type(7);

/// §187
pub const UNKNOWN_PICTURE: Type = Type(12);

/// §187
pub const UNKNOWN_STRING: Type = Type(5);

/// This constant is added to certain type codes below.
///
/// §187
pub const UNKNOWN_TAG: i32 = 1;

/// Variable defined with `vardef` but no `@!#`.
///
/// §187
pub const UNSUFFIXED_MACRO: Type = Type(22);

/// The operator ‘`until`’.
///
/// §186
pub const UNTIL_TOKEN: CurCmd = CurCmd(75);

/// No expression was present.
///
/// §187
pub const VACUOUS: Type = Type(1);

/// The number of vertical pixels per point.
///
/// §190
pub const VPPP: i32 = 28;

/// Controls error message when variable value is large.
///
/// §190
pub const WARNING_CHECK: i32 = 40;

/// Option for filling (`withpen`, `withweight`).
///
/// §186
pub const WITH_OPTION: CurCmd = CurCmd(66);

/// Operation code for `xxpart`.
///
/// §189
pub const XX_PART: i32 = 55;

/// [`name_type`] in the `xxpart` of a node.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const XX_PART_SECTOR: NameType = NameType(7);

/// Operation code for `xypart`.
///
/// §189
pub const XY_PART: i32 = 56;

/// [`name_type`] in the `xypart` of a node.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const XY_PART_SECTOR: NameType = NameType(8);

/// Horizontal displacement of shipped-out characters.
///
/// §190
pub const X_OFFSET: i32 = 29;

/// Operation code for `xpart`.
///
/// §189
pub const X_PART: i32 = 53;

/// [`name_type`] in the `xpart` of a node.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const X_PART_SECTOR: NameType = NameType(5);

/// Operation code for `xscaled`.
///
/// §189
pub const X_SCALED: i32 = 89;

/// The current year (e.g., 1984).
///
/// §190
pub const YEAR: i32 = 14;

/// Operation code for `yxpart`.
///
/// §189
pub const YX_PART: i32 = 57;

/// [`name_type`] in the `yxpart` of a node.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const YX_PART_SECTOR: NameType = NameType(9);

/// Operation code for `yypart`.
///
/// §189
pub const YY_PART: i32 = 58;

/// [`name_type`] in the `yypart` of a node.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const YY_PART_SECTOR: NameType = NameType(10);

/// Vertical displacement of shipped-out characters.
///
/// §190
pub const Y_OFFSET: i32 = 30;

/// Operation code for `ypart`.
///
/// §189
pub const Y_PART: i32 = 54;

/// [`name_type`] in the `ypart` of a node.
///
/// §188
///
/// [`name_type`]: crate::memory::Memory::name_type
pub const Y_PART_SECTOR: NameType = NameType(6);

/// Operation code for `yscaled`.
///
/// §189
pub const Y_SCALED: i32 = 90;

/// Operation code for `zscaled`.
///
/// §189
pub const Z_SCALED: i32 = 91;

/// The command codes and the internal quantities.
pub struct Internals {
    /// The values of internal quantities.
    ///
    /// §190
    pub internal: Box<[Scaled]>,
    /// Their names.
    ///
    /// §190
    pub int_name: Box<[u16]>,
    /// The maximum internal quantity defined so far.
    ///
    /// §190
    pub int_ptr: i32,
    /// §196
    pub old_setting: Selector,
    /// Date and time supplied by external system.
    ///
    /// §196
    pub sys_time: i32,
    /// Date and time supplied by external system.
    ///
    /// §196
    pub sys_day: i32,
    /// Date and time supplied by external system.
    ///
    /// §196
    pub sys_month: i32,
    /// Date and time supplied by external system.
    ///
    /// §196
    pub sys_year: i32,
    /// The class numbers.
    ///
    /// §198
    pub char_class: Box<[u8]>,
}

impl Default for Internals {
    fn default() -> Self {
        Internals {
            internal: boxed(100),
            int_name: boxed(100),
            int_ptr: 0,
            old_setting: Selector(0),
            sys_time: 0,
            sys_day: 0,
            sys_month: 0,
            sys_year: 0,
            char_class: boxed(256),
        }
    }
}

impl Internals {
    /// Prepare to do some tracing.
    ///
    /// METAFONT is occasionally supposed to print diagnostic information that
    /// goes only into the transcript file, unless [`tracing_online`] is positive.
    /// Now that we have defined [`tracing_online`] we can define
    /// two routines that adjust the destination of print commands:
    ///
    /// §195
    ///
    /// [`tracing_online`]: crate::symbols::commands::TRACING_ONLINE
    pub fn begin_diagnostic(&mut self, errors: &mut ErrorState, printer: &mut Printer) {
        self.old_setting = printer.selector;
        if self.internal[12] <= 0 && printer.selector == TERM_AND_LOG {
            printer.selector = Selector(printer.selector.0 - 1);
            if errors.history == SPOTLESS {
                errors.history = WARNING_ISSUED;
            }
        }
    }

    /// The following procedure, which is called just before METAFONT initializes its
    /// input and output, establishes the initial values of the date and time.
    /// Since standard Pascal cannot provide such information, something special
    /// is needed. The program here simply assumes that suitable values appear in
    /// the global variables [`sys_time`], [`sys_day`], [`sys_month`], and
    /// [`sys_year`] (which are initialized to noon on 4 July 1776,
    /// in case the implementor is careless).
    ///
    /// Note that the values are [`scaled`] integers. Hence METAFONT can no longer
    /// be used after the year 32767.
    ///
    /// §194
    ///
    /// [`scaled`]: crate::arith::Scaled
    /// [`sys_day`]: field@crate::symbols::commands::Internals::sys_day
    /// [`sys_month`]: field@crate::symbols::commands::Internals::sys_month
    /// [`sys_time`]: field@crate::symbols::commands::Internals::sys_time
    /// [`sys_year`]: field@crate::symbols::commands::Internals::sys_year
    pub fn fix_date_and_time(&mut self) {
        self.sys_time = 720;
        self.sys_day = 4;
        self.sys_month = 7;
        self.sys_year = 1776;
        self.internal[16] = Scaled(self.sys_time * 65536);
        self.internal[15] = Scaled(self.sys_day * 65536);
        self.internal[14] = Scaled(self.sys_month * 65536);
        self.internal[13] = Scaled(self.sys_year * 65536);
    }
}

/// # The command codes and the internal quantities
///
/// See [`symbols::commands`](crate::symbols::commands).
impl Mf {
    /// Variables and capsules in METAFONT have a variety of “types,”
    /// distinguished by the following code numbers:
    ///
    /// §187
    pub fn print_type(&mut self, mut t: Type) {
        match t {
            VACUOUS => {
                self.print(324);
            }
            BOOLEAN_TYPE => {
                self.print(325);
            }
            UNKNOWN_BOOLEAN => {
                self.print(326);
            }
            STRING_TYPE => {
                self.print(327);
            }
            UNKNOWN_STRING => {
                self.print(328);
            }
            PEN_TYPE => {
                self.print(329);
            }
            UNKNOWN_PEN => {
                self.print(330);
            }
            FUTURE_PEN => {
                self.print(331);
            }
            PATH_TYPE => {
                self.print(332);
            }
            UNKNOWN_PATH => {
                self.print(333);
            }
            PICTURE_TYPE => {
                self.print(334);
            }
            UNKNOWN_PICTURE => {
                self.print(335);
            }
            TRANSFORM_TYPE => {
                self.print(336);
            }
            PAIR_TYPE => {
                self.print(337);
            }
            KNOWN => {
                self.print(338);
            }
            Type(DEPENDENT) => {
                self.print(339);
            }
            Type(PROTO_DEPENDENT) => {
                self.print(340);
            }
            NUMERIC_TYPE => {
                self.print(341);
            }
            INDEPENDENT => {
                self.print(342);
            }
            TOKEN_LIST => {
                self.print(343);
            }
            STRUCTURED => {
                self.print(344);
            }
            UNSUFFIXED_MACRO => {
                self.print(345);
            }
            Type(SUFFIXED_MACRO) => {
                self.print(346);
            }
            _ => {
                self.print(347);
            }
        };
    }

    /// Restore proper conditions after tracing.
    ///
    /// §195
    pub fn end_diagnostic(&mut self, mut blank_line: bool) {
        self.print_nl(285);
        if blank_line {
            self.printer.print_ln(&mut self.input);
        }
        self.printer.selector = self.internals.old_setting;
    }

    /// We will occasionally use [`begin_diagnostic`] in connection with line-number
    /// printing, as follows. (The parameter `s` is typically `"Path"` or
    /// `"Cycle spec"`, etc.)
    ///
    /// §197
    ///
    /// [`begin_diagnostic`]: crate::symbols::commands::Internals::begin_diagnostic
    pub fn print_diagnostic(&mut self, mut s: i32, mut t: i32, mut nuline: bool) {
        self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
        if nuline {
            self.print_nl(s);
        } else {
            self.print(s);
        };
        self.print(265);
        self.print_int(self.input.line);
        self.print(t);
        self.print_char(58);
    }

    /// Primitive operations that produce values have a secondary identification
    /// code in addition to their command code; it’s something like genera and species.
    /// For example, ‘`*`’ has the command code [`primary_binary`], and its
    /// secondary identification is [`times`]. The secondary codes start at 30 so that
    /// they don’t overlap with the type codes; some type codes (e.g., [`string_type`])
    /// are used as operators as well as type identifications.
    ///
    /// §189
    ///
    /// [`primary_binary`]: crate::symbols::commands::PRIMARY_BINARY
    /// [`string_type`]: crate::symbols::commands::STRING_TYPE
    /// [`times`]: crate::symbols::commands::TIMES
    pub fn print_op(&mut self, mut c: i32) {
        if c <= NUMERIC_TYPE.0 {
            self.print_type(Type(c));
        } else {
            match c {
                TRUE_CODE => {
                    self.print(348);
                }
                FALSE_CODE => {
                    self.print(349);
                }
                NULL_PICTURE_CODE => {
                    self.print(350);
                }
                NULL_PEN_CODE => {
                    self.print(351);
                }
                JOB_NAME_OP => {
                    self.print(352);
                }
                READ_STRING_OP => {
                    self.print(353);
                }
                PEN_CIRCLE => {
                    self.print(354);
                }
                NORMAL_DEVIATE => {
                    self.print(355);
                }
                ODD_OP => {
                    self.print(356);
                }
                KNOWN_OP => {
                    self.print(357);
                }
                UNKNOWN_OP => {
                    self.print(358);
                }
                NOT_OP => {
                    self.print(359);
                }
                DECIMAL => {
                    self.print(360);
                }
                REVERSE => {
                    self.print(361);
                }
                MAKE_PATH_OP => {
                    self.print(362);
                }
                MAKE_PEN_OP => {
                    self.print(363);
                }
                TOTAL_WEIGHT_OP => {
                    self.print(364);
                }
                OCT_OP => {
                    self.print(365);
                }
                HEX_OP => {
                    self.print(366);
                }
                ASCII_OP => {
                    self.print(367);
                }
                CHAR_OP => {
                    self.print(368);
                }
                LENGTH_OP => {
                    self.print(369);
                }
                TURNING_OP => {
                    self.print(370);
                }
                X_PART => {
                    self.print(371);
                }
                Y_PART => {
                    self.print(372);
                }
                XX_PART => {
                    self.print(373);
                }
                XY_PART => {
                    self.print(374);
                }
                YX_PART => {
                    self.print(375);
                }
                YY_PART => {
                    self.print(376);
                }
                SQRT_OP => {
                    self.print(377);
                }
                M_EXP_OP => {
                    self.print(378);
                }
                M_LOG_OP => {
                    self.print(379);
                }
                SIN_D_OP => {
                    self.print(380);
                }
                COS_D_OP => {
                    self.print(381);
                }
                FLOOR_OP => {
                    self.print(382);
                }
                UNIFORM_DEVIATE => {
                    self.print(383);
                }
                CHAR_EXISTS_OP => {
                    self.print(384);
                }
                ANGLE_OP => {
                    self.print(385);
                }
                CYCLE_OP => {
                    self.print(386);
                }
                PLUS => {
                    self.print_char(43);
                }
                MINUS => {
                    self.print_char(45);
                }
                TIMES => {
                    self.print_char(42);
                }
                OVER => {
                    self.print_char(47);
                }
                PYTHAG_ADD => {
                    self.print(387);
                }
                PYTHAG_SUB => {
                    self.print(311);
                }
                OR_OP => {
                    self.print(388);
                }
                AND_OP => {
                    self.print(389);
                }
                LESS_THAN => {
                    self.print_char(60);
                }
                LESS_OR_EQUAL => {
                    self.print(390);
                }
                GREATER_THAN => {
                    self.print_char(62);
                }
                GREATER_OR_EQUAL => {
                    self.print(391);
                }
                EQUAL_TO => {
                    self.print_char(61);
                }
                UNEQUAL_TO => {
                    self.print(392);
                }
                CONCATENATE => {
                    self.print(38);
                }
                ROTATED_BY => {
                    self.print(393);
                }
                SLANTED_BY => {
                    self.print(394);
                }
                SCALED_BY => {
                    self.print(395);
                }
                SHIFTED_BY => {
                    self.print(396);
                }
                TRANSFORMED_BY => {
                    self.print(397);
                }
                X_SCALED => {
                    self.print(398);
                }
                Y_SCALED => {
                    self.print(399);
                }
                Z_SCALED => {
                    self.print(400);
                }
                INTERSECT => {
                    self.print(401);
                }
                SUBSTRING_OF => {
                    self.print(402);
                }
                SUBPATH_OF => {
                    self.print(403);
                }
                DIRECTION_TIME_OF => {
                    self.print(404);
                }
                POINT_OF => {
                    self.print(405);
                }
                PRECONTROL_OF => {
                    self.print(406);
                }
                POSTCONTROL_OF => {
                    self.print(407);
                }
                PEN_OFFSET_OF => {
                    self.print(408);
                }
                _ => {
                    self.print(409);
                }
            };
        };
    }
}
