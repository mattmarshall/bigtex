//! Part 15: The command codes
//!
//! # §231
//!
//! Before we can go any further, we need to define symbolic names for the internal
//! code numbers that represent the various commands obeyed by TeX. These codes
//! are somewhat arbitrary, but not completely so. For example, the command
//! codes for character types are fixed by the language, since a user says,
//! e.g., ‘`` \catcode `\$ = 3 ``’ to make `$` a math delimiter,
//! and the command code `math_shift` is equal to 3. Some other codes have
//! been made adjacent so that `case` statements in the program need not consider
//! cases that are widely spaced, or so that `case` statements can be replaced
//! by `if` statements.
//!
//! At any rate, here is the list, for future reference. First come the
//! “catcode” commands, several of which share their numeric codes with
//! ordinary commands when the catcode cannot emerge from TeX’s scanning routine.
//!
//! # §232
//!
//! Next are the ordinary run-of-the-mill command codes.  Codes that are
//! `min_internal` or more represent internal quantities that might be
//! expanded by ‘`\the`’.
//!
//! # §233
//!
//! The next codes are special; they all relate to mode-independent
//! assignment of values to TeX’s internal registers or tables.
//! Codes that are `max_internal` or less represent internal quantities
//! that might be expanded by ‘`\the`’.
//!
//! # §234
//!
//! The remaining command codes are extra special, since they cannot get through
//! TeX’s scanner to the main control routine. They have been given values higher
//! than `max_command` so that their special nature is easily discernible.
//! The “expandable” commands come first.
/// Generalized fraction ( `\above`, `\atop`, etc. ).
///
/// §232
pub const ABOVE: i32 = 52;
/// Attach accent in text ( `\accent` ).
///
/// §232
pub const ACCENT: i32 = 45;
/// Characters that invoke macros ( `~` ).
///
/// §231
pub const ACTIVE_CHAR: i32 = 13;
/// Advance a register or parameter ( `\advance` ).
///
/// §233
pub const ADVANCE: i32 = 90;
/// Save till assignment is done ( `\afterassignment` ).
///
/// §232
pub const AFTER_ASSIGNMENT: i32 = 40;
/// Save till group is done ( `\aftergroup` ).
///
/// §232
pub const AFTER_GROUP: i32 = 41;
/// User-defined length ( `\hsize`, etc. ).
///
/// §233
pub const ASSIGN_DIMEN: i32 = 74;
/// User-defined font dimension ( `\fontdimen` ).
///
/// §233
pub const ASSIGN_FONT_DIMEN: i32 = 77;
/// User-defined font integer ( `\hyphenchar`, `\skewchar` ).
///
/// §233
pub const ASSIGN_FONT_INT: i32 = 78;
/// User-defined glue ( `\baselineskip`, etc. ).
///
/// §233
pub const ASSIGN_GLUE: i32 = 75;
/// User-defined integer ( `\tolerance`, `\day`, etc. ).
///
/// §233
pub const ASSIGN_INT: i32 = 73;
/// User-defined muglue ( `\thinmuskip`, etc. ).
///
/// §233
pub const ASSIGN_MU_GLUE: i32 = 76;
/// Special token list ( `\output`, `\everypar`, etc. ).
///
/// §233
pub const ASSIGN_TOKS: i32 = 72;
/// Begin local grouping ( `\begingroup` ).
///
/// §232
pub const BEGIN_GROUP: i32 = 61;
/// The equivalent points to a box node, or is `null`.
///
/// §234
pub const BOX_REF: i32 = 121;
/// Additional badness ( `\penalty` ).
///
/// §232
pub const BREAK_PENALTY: i32 = 42;
/// Non-long, non-outer control sequence.
///
/// §234
pub const CALL: i32 = 113;
/// End of line ( `carriage_return`, `\cr`, `\crcr` ).
///
/// §231
pub const CAR_RET: i32 = 5;
/// Force specific case ( `\lowercase`, `\uppercase` ).
///
/// §232
pub const CASE_SHIFT: i32 = 57;
/// Character code defined by `\chardef`.
///
/// §232
pub const CHAR_GIVEN: i32 = 68;
/// Character specified numerically ( `\char` ).
///
/// §232
pub const CHAR_NUM: i32 = 16;
/// Characters that introduce comments ( `%` ).
///
/// §231
pub const COMMENT: i32 = 14;
/// Convert to text ( `\number`, `\string`, etc. ).
///
/// §234
pub const CONVERT: i32 = 110;
/// Make a control sequence from tokens ( `\csname` ).
///
/// §234
pub const CS_NAME: i32 = 109;
/// The equivalent is simply a halfword number.
///
/// §234
pub const DATA: i32 = 122;
/// Macro definition ( `\def`, `\gdef`, `\xdef`, `\edef` ).
///
/// §233
pub const DEF: i32 = 97;
/// Define a character code ( `\catcode`, etc. ).
///
/// §233
pub const DEF_CODE: i32 = 85;
/// Declare math fonts ( `\textfont`, etc. ).
///
/// §233
pub const DEF_FAMILY: i32 = 86;
/// Define a font file ( `\font` ).
///
/// §233
pub const DEF_FONT: i32 = 88;
/// Specify delimiter numerically ( `\delimiter` ).
///
/// §231
pub const DELIM_NUM: i32 = 15;
/// Discretionary texts ( `\-`, `\discretionary` ).
///
/// §232
pub const DISCRETIONARY: i32 = 47;
/// Divide a register or parameter ( `\divide` ).
///
/// §233
pub const DIVIDE: i32 = 92;
/// The following token was marked by `\noexpand`.
///
/// §234
pub const DONT_EXPAND: i32 = 118;
/// End of `⟨v_j⟩` list in alignment template.
///
/// §231
pub const ENDV: i32 = 9;
/// End control sequence ( `\endcsname` ).
///
/// §232
pub const END_CS_NAME: i32 = 67;
/// End local grouping ( `\endgroup` ).
///
/// §232
pub const END_GROUP: i32 = 62;
/// End of parameters to macro.
///
/// §231
pub const END_MATCH: i32 = 14;
/// End of an alignment template.
///
/// §234
pub const END_TEMPLATE: i32 = 117;
/// Equation number ( `\eqno`, `\leqno` ).
///
/// §232
pub const EQ_NO: i32 = 48;
/// Escape delimiter (called `\` in *The TeXbook*).
///
/// §231
pub const ESCAPE: i32 = 0;
/// Special expansion ( `\expandafter` ).
///
/// §234
pub const EXPAND_AFTER: i32 = 104;
/// Extensions to TeX ( `\write`, `\special`, etc. ).
///
/// §232
pub const EXTENSION: i32 = 59;
/// Explicit space ( `\` ).
///
/// §232
pub const EX_SPACE: i32 = 64;
/// Delimiters for conditionals ( `\else`, etc. ).
///
/// §234
pub const FI_OR_ELSE: i32 = 108;
/// The equivalent points to a glue specification.
///
/// §234
pub const GLUE_REF: i32 = 119;
/// Horizontal table alignment ( `\halign` ).
///
/// §232
pub const HALIGN: i32 = 32;
/// Horizontal motion ( `\moveleft`, `\moveright` ).
///
/// §232
pub const HMOVE: i32 = 21;
/// Horizontal rule ( `\hrule` ).
///
/// §232
pub const HRULE: i32 = 36;
/// Horizontal glue ( `\hskip`, `\hfil`, etc. ).
///
/// §232
pub const HSKIP: i32 = 26;
/// Hyphenation data ( `\hyphenation`, `\patterns` ).
///
/// §233
pub const HYPH_DATA: i32 = 99;
/// Conditional text ( `\if`, `\ifcase`, etc. ).
///
/// §234
pub const IF_TEST: i32 = 107;
/// Characters to ignore ( `^^@` ).
///
/// §231
pub const IGNORE: i32 = 9;
/// Gobble `spacer` tokens ( `\ignorespaces` ).
///
/// §232
pub const IGNORE_SPACES: i32 = 39;
/// Input a source file ( `\input`, `\endinput` ).
///
/// §234
pub const INPUT: i32 = 106;
/// Vlist inserted in box ( `\insert` ).
///
/// §232
pub const INSERT: i32 = 37;
/// Characters that shouldn’t appear ( `^^?` ).
///
/// §231
pub const INVALID_CHAR: i32 = 15;
/// Files for reading ( `\openin`, `\closein` ).
///
/// §232
pub const IN_STREAM: i32 = 60;
/// Italic correction ( `\/` ).
///
/// §232
pub const ITAL_CORR: i32 = 44;
/// Fixed space ( `\kern` ).
///
/// §232
pub const KERN: i32 = 29;
/// Most recent item ( `\lastpenalty`, `\lastkern`, `\lastskip` ).
///
/// §232
pub const LAST_ITEM: i32 = 70;
/// Use a box ( `\shipout`, `\leaders`, etc. ).
///
/// §232
pub const LEADER_SHIP: i32 = 31;
/// Beginning of a group ( `{` ).
///
/// §231
pub const LEFT_BRACE: i32 = 1;
/// Variable delimiter ( `\left`, `\right` ).
///
/// §232
pub const LEFT_RIGHT: i32 = 49;
/// Assign a command code ( `\let`, `\futurelet` ).
///
/// §233
pub const LET: i32 = 94;
/// Characters regarded as letters ( `A..Z`, `a..z` ).
///
/// §231
pub const LETTER: i32 = 11;
/// Letterspace a font ( `\letterspacefont` ).
///
/// §233
pub const LETTERSPACE_FONT: i32 = 101;
/// Diddle limit conventions ( `\displaylimits`, etc. ).
///
/// §232
pub const LIMIT_SWITCH: i32 = 51;
/// Long, non-outer control sequence.
///
/// §234
pub const LONG_CALL: i32 = 114;
/// Long, outer control sequence.
///
/// §234
pub const LONG_OUTER_CALL: i32 = 116;
/// Macro parameter symbol ( `#` ).
///
/// §231
pub const MAC_PARAM: i32 = 6;
/// Make a box ( `\box`, `\copy`, `\hbox`, etc. ).
///
/// §232
pub const MAKE_BOX: i32 = 20;
/// Mark definition ( `\mark` ).
///
/// §232
pub const MARK: i32 = 18;
/// Match a macro parameter.
///
/// §231
pub const MATCH: i32 = 13;
/// Attach accent in math ( `\mathaccent` ).
///
/// §232
pub const MATH_ACCENT: i32 = 46;
/// Explicit math code ( `\mathchar` ).
///
/// §232
pub const MATH_CHAR_NUM: i32 = 17;
/// Choice specification ( `\mathchoice` ).
///
/// §232
pub const MATH_CHOICE: i32 = 54;
/// Component of formula ( `\mathbin`, etc. ).
///
/// §232
pub const MATH_COMP: i32 = 50;
/// Math code defined by `\mathchardef`.
///
/// §232
pub const MATH_GIVEN: i32 = 69;
/// Mathematics shift character ( `$` ).
///
/// §231
pub const MATH_SHIFT: i32 = 3;
/// Style specification ( `\displaystyle`, etc. ).
///
/// §232
pub const MATH_STYLE: i32 = 53;
/// Largest catcode for individual characters.
///
/// §231
pub const MAX_CHAR_CODE: i32 = 15;
/// The largest command code seen at `big_switch`.
///
/// §233
pub const MAX_COMMAND: i32 = 102;
/// The largest code that can follow `\the`.
///
/// §233
pub const MAX_INTERNAL: i32 = 89;
/// Largest command code that can’t be `\global`.
///
/// §232
pub const MAX_NON_PREFIXED_COMMAND: i32 = 70;
/// Send to user ( `\message`, `\errmessage` ).
///
/// §232
pub const MESSAGE: i32 = 58;
/// The smallest code that can follow `\the`.
///
/// §232
pub const MIN_INTERNAL: i32 = 68;
/// Math kern ( `\mkern` ).
///
/// §232
pub const MKERN: i32 = 30;
/// Math glue ( `\mskip` ).
///
/// §232
pub const MSKIP: i32 = 28;
/// Multiply a register or parameter ( `\multiply` ).
///
/// §233
pub const MULTIPLY: i32 = 91;
/// Conditional math glue ( `\nonscript` ).
///
/// §232
pub const NON_SCRIPT: i32 = 55;
/// Temporary escape from alignment ( `\noalign` ).
///
/// §232
pub const NO_ALIGN: i32 = 34;
/// Suppress boundary ligatures ( `\noboundary` ).
///
/// §232
pub const NO_BOUNDARY: i32 = 65;
/// Special nonexpansion ( `\noexpand` ).
///
/// §234
pub const NO_EXPAND: i32 = 105;
/// Omit alignment template ( `\omit` ).
///
/// §232
pub const OMIT: i32 = 63;
/// None of the special character types.
///
/// §231
pub const OTHER_CHAR: i32 = 12;
/// Non-long, outer control sequence.
///
/// §234
pub const OUTER_CALL: i32 = 115;
/// Output a macro parameter.
///
/// §231
pub const OUT_PARAM: i32 = 5;
/// End of paragraph ( `\par` ).
///
/// §231
pub const PAR_END: i32 = 13;
/// Create a new font instance ( `\pdfcopyfont` ).
///
/// §233
pub const PDF_COPY_FONT: i32 = 102;
/// Qualify a definition ( `\global`, `\long`, `\outer` ).
///
/// §233
pub const PREFIX: i32 = 93;
/// Square root and similar signs ( `\radical` ).
///
/// §232
pub const RADICAL: i32 = 66;
/// Read into a control sequence ( `\read` ).
///
/// §233
pub const READ_TO_CS: i32 = 96;
/// Internal register ( `\count`, `\dimen`, etc. ).
///
/// §233
pub const REGISTER: i32 = 89;
/// Do nothing ( `\relax` ).
///
/// §231
pub const RELAX: i32 = 0;
/// Nullify last item ( `\unpenalty`, `\unkern`, `\unskip` ).
///
/// §232
pub const REMOVE_ITEM: i32 = 25;
/// Ending of a group ( `}` ).
///
/// §231
pub const RIGHT_BRACE: i32 = 2;
/// Specify state info ( `\spacefactor`, `\prevdepth` ).
///
/// §233
pub const SET_AUX: i32 = 79;
/// Set a box ( `\setbox` ).
///
/// §233
pub const SET_BOX: i32 = 98;
/// Change dimension of box ( `\wd`, `\ht`, `\dp` ).
///
/// §233
pub const SET_BOX_DIMEN: i32 = 83;
/// Set current font ( font identifiers ).
///
/// §233
pub const SET_FONT: i32 = 87;
/// Define level of interaction ( `\batchmode`, etc. ).
///
/// §233
pub const SET_INTERACTION: i32 = 100;
/// Specify state info ( `\pagegoal`, etc. ).
///
/// §233
pub const SET_PAGE_DIMEN: i32 = 81;
/// Specify state info ( `\deadcycles`, `\insertpenalties` ).
///
/// §233
pub const SET_PAGE_INT: i32 = 82;
/// Specify state info ( `\prevgraf` ).
///
/// §233
pub const SET_PREV_GRAF: i32 = 80;
/// Specify fancy paragraph shape ( `\parshape` ).
///
/// §233
pub const SET_SHAPE: i32 = 84;
/// The equivalent points to a parshape specification.
///
/// §234
pub const SHAPE_REF: i32 = 120;
/// Code definition ( `\chardef`, `\countdef`, etc. ).
///
/// §233
pub const SHORTHAND_DEF: i32 = 95;
/// Characters equivalent to blank space ( ).
///
/// §231
pub const SPACER: i32 = 10;
/// Begin paragraph ( `\indent`, `\noindent` ).
///
/// §232
pub const START_PAR: i32 = 43;
/// End of job ( `\end`, `\dump` ).
///
/// §231
pub const STOP: i32 = 14;
/// Subscript ( `_` ).
///
/// §231
pub const SUB_MARK: i32 = 8;
/// Superscript ( `^` ).
///
/// §231
pub const SUP_MARK: i32 = 7;
/// Alignment delimiter ( `&`, `\span` ).
///
/// §231
pub const TAB_MARK: i32 = 4;
/// Expand an internal quantity ( `\the` ).
///
/// §234
pub const THE: i32 = 111;
/// Token list register ( `\toks` ).
///
/// §233
pub const TOKS_REGISTER: i32 = 71;
/// Inserted mark ( `\topmark`, etc. ).
///
/// §234
pub const TOP_BOT_MARK: i32 = 112;
/// Initial state of most `eq_type` fields.
///
/// §234
pub const UNDEFINED_CS: i32 = 103;
/// Unglue a box ( `\unhbox`, `\unhcopy` ).
///
/// §232
pub const UN_HBOX: i32 = 23;
/// Unglue a box ( `\unvbox`, `\unvcopy` ).
///
/// §232
pub const UN_VBOX: i32 = 24;
/// Vlist inserted in enclosing paragraph ( `\vadjust` ).
///
/// §232
pub const VADJUST: i32 = 38;
/// Vertical table alignment ( `\valign` ).
///
/// §232
pub const VALIGN: i32 = 33;
/// Vertically center a vbox ( `\vcenter` ).
///
/// §232
pub const VCENTER: i32 = 56;
/// Vertical motion ( `\raise`, `\lower` ).
///
/// §232
pub const VMOVE: i32 = 22;
/// Vertical rule ( `\vrule` ).
///
/// §232
pub const VRULE: i32 = 35;
/// Vertical glue ( `\vskip`, `\vfil`, etc. ).
///
/// §232
pub const VSKIP: i32 = 27;
/// Peek inside of TeX ( `\show`, `\showbox`, etc. ).
///
/// §232
pub const XRAY: i32 = 19;
