//! Getting the next token.
//!
//! Methods of [`Mf`]:
//!
//! - [`print_cmd_mod`](crate::Mf::print_cmd_mod): The `print_cmd_mod` routine prints a symbolic interpretation of a command code and its modifier.
//! - [`show_cmd_mod`](crate::Mf::show_cmd_mod): Here is a procedure that displays a given command in braces, in the user’s transcript file.
//! - [`runaway`](crate::Mf::runaway): The `runaway` procedure displays the first part of the text that occurred when METAFONT began its special `scanner_status`, if that text has been saved.
//! - [`check_outer_validity`](crate::Mf::check_outer_validity): The following subroutine is called when an ‘`outer`’ symbolic token has been scanned or when the end of a file has been reached.
//! - [`get_next`](crate::Mf::get_next): Sets `cur_cmd`, `cur_mod`, `cur_sym` to next token.
//! - [`firm_up_the_line`](crate::Mf::firm_up_the_line): If the user has set the `pausing` parameter to some positive value, and if nonstop mode has not been selected, each line of input is displayed on the terminal and the transcript file, followed by ‘`=>`’.
//!
//! # Introduction to the syntactic routines
//!
//! Part 30 of the book, §624 to §626.
//!
//! ## §624
//!
//! Let’s pause a moment now and try to look at the Big Picture.
//! The METAFONT program consists of three main parts: syntactic routines,
//! semantic routines, and output routines. The chief purpose of the
//! syntactic routines is to deliver the user’s input to the semantic routines,
//! while parsing expressions and locating operators and operands. The
//! semantic routines act as an interpreter responding to these operators,
//! which may be regarded as commands. And the output routines are
//! periodically called on to produce compact font descriptions that can be
//! used for typesetting or for making interim proof drawings. We have
//! discussed the basic data structures and many of the details of semantic
//! operations, so we are good and ready to plunge into the part of METAFONT that
//! actually controls the activities.
//!
//! Our current goal is to come to grips with the [`get_next`] procedure,
//! which is the keystone of METAFONT’s input mechanism. Each call of [`get_next`]
//! sets the value of three variables [`cur_cmd`], [`cur_mod`], and [`cur_sym`],
//! representing the next input token.
//!
//! ~~~text
//! \vbox{\halign{#\hfil\cr
//!   \hbox{|cur_cmd| denotes a command code from the long list of codes
//!    given earlier;}\cr
//!   \hbox{|cur_mod| denotes a modifier of the command code;}\cr
//!   \hbox{|cur_sym| is the hash address of the symbolic token that was
//!    just scanned,}\cr
//!   \hbox{\qquad or zero in the case of a numeric or string
//!    or capsule token.}\cr}}
//! ~~~
//!
//! Underlying this external behavior of [`get_next`] is all the machinery
//! necessary to convert from character files to tokens. At a given time we
//! may be only partially finished with the reading of several files (for
//! which [`input`] was specified), and partially finished with the expansion
//! of some user-defined macros and/or some macro parameters, and partially
//! finished reading some text that the user has inserted online,
//! and so on. When reading a character file, the characters must be
//! converted to tokens; comments and blank spaces must
//! be removed, numeric and string tokens must be evaluated.
//!
//! To handle these situations, which might all be present simultaneously,
//! METAFONT uses various stacks that hold information about the incomplete
//! activities, and there is a finite state control for each level of the
//! input mechanism. These stacks record the current state of an implicitly
//! recursive process, but the [`get_next`] procedure is not recursive.
//!
//! # Getting the next token
//!
//! Part 33 of the book, §658 to §682.
//!
//! ## §658
//!
//! The heart of METAFONT’s input mechanism is the [`get_next`] procedure, which
//! we shall develop in the next few sections of the program. Perhaps we
//! shouldn’t actually call it the “heart,” however; it really acts as METAFONT’s
//! eyes and mouth, reading the source files and gobbling them up. And it also
//! helps METAFONT to regurgitate stored token lists that are to be processed again.
//!
//! The main duty of [`get_next`] is to input one token and to set [`cur_cmd`]
//! and [`cur_mod`] to that token’s command code and modifier. Furthermore, if
//! the input token is a symbolic token, that token’s [`hash`] address
//! is stored in [`cur_sym`]; otherwise [`cur_sym`] is set to zero.
//!
//! Underlying this simple description is a certain amount of complexity
//! because of all the cases that need to be handled.
//! However, the inner loop of [`get_next`] is reasonably short and fast.
//!
//! ## §659
//!
//! Before getting into [`get_next`], we need to consider a mechanism by which
//! METAFONT helps keep errors from propagating too far. Whenever the program goes
//! into a mode where it keeps calling [`get_next`] repeatedly until a certain
//! condition is met, it sets [`scanner_status`] to some value other than [`normal`].
//! Then if an input file ends, or if an ‘`outer`’ symbol appears,
//! an appropriate error recovery will be possible.
//!
//! The global variable [`warning_info`] helps in this error recovery by providing
//! additional information. For example, [`warning_info`] might indicate the
//! name of a macro whose replacement text is being scanned.
//!
//! ## §664
//!
//! As we consider various kinds of errors, it is also appropriate to
//! change the first line of the help message just given; `help_line[3]`
//! points to the string that might be changed.
//!
//! ## §666
//!
//! We need to mention a procedure that may be called by [`get_next`].
//!
//! ## §668
//!
//! When a symbolic token is declared to be ‘`outer`’, its command code
//! is increased by [`outer_tag`].
//!
//! ## §669
//!
//! A percent sign appears in `buffer[limit]`; this makes it unnecessary
//! to have a special test for end-of-line.
//!
//! ## §670
//!
//! We go to `restart` instead of to `switch`, because we might enter
//! [`token_state`] after the error has been dealt with
//! (cf. [`clear_for_error_prompt`]).
//!
//! ## §672
//!
//! We go to `restart` after this error message, not to `switch`,
//! because the [`clear_for_error_prompt`] routine might have reinstated
//! [`token_state`] after [`error`] has finished.
//!
//! ## §676
//!
//! Let’s consider now what happens when [`get_next`] is looking at a token list.
//!
//! ## §679
//!
//! All of the easy branches of [`get_next`] have now been taken care of.
//! There is one more branch.
//!
//! ## §680
//!
//! The global variable [`force_eof`] is normally `false`; it is set `true`
//! by an `endinput` command.
//!
//! [`clear_for_error_prompt`]: crate::input::Input::clear_for_error_prompt
//! [`cur_cmd`]: field@crate::input::lexer::Scanner::cur_cmd
//! [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
//! [`cur_sym`]: field@crate::input::lexer::Scanner::cur_sym
//! [`error`]: crate::Mf::error
//! [`force_eof`]: field@crate::input::lexer::Scanner::force_eof
//! [`get_next`]: crate::Mf::get_next
//! [`hash`]: field@crate::symbols::Symbols::hash
//! [`input`]: crate::input::Input
//! [`normal`]: crate::input::lexer::NORMAL
//! [`outer_tag`]: crate::symbols::commands::OUTER_TAG
//! [`scanner_status`]: field@crate::input::lexer::Scanner::scanner_status
//! [`token_state`]: crate::input::Input::token_state
//! [`warning_info`]: field@crate::input::lexer::Scanner::warning_info

use crate::Mf;
use crate::config::{ERROR_LINE, MEM_MIN, PARAM_SIZE, POOL_SIZE};
use crate::strings::MAX_STR_REF;
use crate::print::LOG_ONLY;
use crate::errors::{BATCH_MODE, ERROR_STOP_MODE, Exit, Interaction, NONSTOP_MODE, SCROLL_MODE};
use crate::memory::Pointer;
use crate::memory::tokens::{SECONDARY_MACRO, Type};
use crate::symbols::commands::*;
use crate::input::{BACKED_UP, PARAMETER};
use crate::input::macros::{MACRO_AT, MACRO_PREFIX, MACRO_SUFFIX, START_DEF, START_FOREVER, VAR_DEF};
use crate::input::conditionals::{ELSE_CODE, FI_CODE, IF_CODE};
use crate::paths::octants::{CONTOUR_CODE, DOUBLE_PATH_CODE};
use crate::statements::commands::{
    DROP_CODE, ERR_MESSAGE_CODE, SHOW_CODE, SHOW_STATS_CODE, SHOW_TOKEN_CODE, SHOW_VAR_CODE,
};
use crate::output::metrics::{CHAR_LIST_CODE, EXTENSIBLE_CODE, HEADER_BYTE_CODE, LIG_TABLE_CODE};
use pascal_rt::{code, take};

/// [`scanner_status`] when a [`text`] parameter is being scanned.
///
/// §659
///
/// [`scanner_status`]: field@crate::input::lexer::Scanner::scanner_status
/// [`text`]: crate::symbols::Symbols::text
pub const ABSORBING: ScannerStatus = ScannerStatus(3);

/// [`scanner_status`] when junk after a statement is being ignored.
///
/// §659
///
/// [`scanner_status`]: field@crate::input::lexer::Scanner::scanner_status
pub const FLUSHING: ScannerStatus = ScannerStatus(2);

/// [`scanner_status`] when a `for` loop is being scanned.
///
/// §659
///
/// [`scanner_status`]: field@crate::input::lexer::Scanner::scanner_status
pub const LOOP_DEFINING: ScannerStatus = ScannerStatus(6);

/// [`scanner_status`] at “quiet times”.
///
/// §659
///
/// [`scanner_status`]: field@crate::input::lexer::Scanner::scanner_status
pub const NORMAL: ScannerStatus = ScannerStatus(0);

/// [`scanner_status`] when a macro `def` is being scanned.
///
/// §659
///
/// [`scanner_status`]: field@crate::input::lexer::Scanner::scanner_status
pub const OP_DEFINING: ScannerStatus = ScannerStatus(5);

/// [`scanner_status`] when false conditional text is being skipped.
///
/// §659
///
/// [`scanner_status`]: field@crate::input::lexer::Scanner::scanner_status
pub const SKIPPING: ScannerStatus = ScannerStatus(1);

/// [`scanner_status`] when a `vardef` is being scanned.
///
/// §659
///
/// [`scanner_status`]: field@crate::input::lexer::Scanner::scanner_status
pub const VAR_DEFINING: ScannerStatus = ScannerStatus(4);

/// Current command set by `get_next`.
///
/// §624
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurCmd(pub i32);

code!(CurCmd);

/// Are we scanning at high speed?
///
/// §659
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScannerStatus(pub i32);

code!(ScannerStatus);

/// Getting the next token.
pub struct Scanner {
    /// Current command set by [`get_next`].
    ///
    /// §624
    ///
    /// [`get_next`]: crate::Mf::get_next
    pub cur_cmd: CurCmd,
    /// Operand of current command.
    ///
    /// §624
    pub cur_mod: i32,
    /// Hash address of current symbol.
    ///
    /// §624
    pub cur_sym: Pointer,
    /// Are we scanning at high speed?
    ///
    /// §659
    pub scanner_status: ScannerStatus,
    /// If so, what else do we need to know, in case an error occurs?
    ///
    /// §659
    pub warning_info: i32,
    /// Should the next [`input`] be aborted early?
    ///
    /// §680
    ///
    /// [`input`]: crate::input::Input
    pub force_eof: bool,
}

impl Default for Scanner {
    fn default() -> Self {
        Scanner {
            cur_cmd: CurCmd(0),
            cur_mod: 0,
            cur_sym: Pointer(0),
            scanner_status: ScannerStatus(0),
            warning_info: 0,
            force_eof: false,
        }
    }
}

/// # Getting the next token
///
/// See [`input::lexer`](crate::input::lexer).
impl Mf {
    /// The `print_cmd_mod` routine prints a symbolic interpretation of a
    /// command code and its modifier.
    /// It consists of a rather tedious sequence of print
    /// commands, and most of it is essentially an inverse to the [`primitive`]
    /// routine that enters a METAFONT primitive into [`hash`] and [`eqtb`]. Therefore almost
    /// all of this procedure appears elsewhere in the program, together with the
    /// corresponding [`primitive`] calls.
    ///
    /// §625
    ///
    /// [`eqtb`]: field@crate::symbols::Symbols::eqtb
    /// [`hash`]: field@crate::symbols::Symbols::hash
    /// [`primitive`]: crate::Mf::primitive
    pub fn print_cmd_mod(&mut self, mut c: i32, mut m: i32) -> Result<(), Exit> {
        match CurCmd(c) {
            ADD_TO_COMMAND => {
                self.print(462);
            }
            ASSIGNMENT => {
                self.print(461);
            }
            CurCmd(AT_LEAST) => {
                self.print(464);
            }
            CurCmd(AT_TOKEN) => {
                self.print(463);
            }
            BCHAR_LABEL => {
                self.print(460);
            }
            BEGIN_GROUP => {
                self.print(465);
            }
            COLON => {
                self.print(58);
            }
            COMMA => {
                self.print(44);
            }
            CONTROLS => {
                self.print(466);
            }
            CULL_COMMAND => {
                self.print(467);
            }
            CURL_COMMAND => {
                self.print(468);
            }
            DELIMITERS => {
                self.print(469);
            }
            DISPLAY_COMMAND => {
                self.print(470);
            }
            DOUBLE_COLON => {
                self.print(459);
            }
            END_GROUP => {
                self.print(453);
            }
            EVERY_JOB_COMMAND => {
                self.print(471);
            }
            EXIT_TEST => {
                self.print(472);
            }
            EXPAND_AFTER => {
                self.print(473);
            }
            CurCmd(FROM_TOKEN) => {
                self.print(474);
            }
            IN_WINDOW => {
                self.print(475);
            }
            INTERIM_COMMAND => {
                self.print(476);
            }
            LEFT_BRACE => {
                self.print(123);
            }
            LEFT_BRACKET => {
                self.print(91);
            }
            LET_COMMAND => {
                self.print(477);
            }
            NEW_INTERNAL => {
                self.print(478);
            }
            OF_TOKEN => {
                self.print(479);
            }
            OPEN_WINDOW => {
                self.print(480);
            }
            PATH_JOIN => {
                self.print(409);
            }
            RANDOM_SEED => {
                self.print(481);
            }
            RELAX => {
                self.print_char(92);
            }
            RIGHT_BRACE => {
                self.print(125);
            }
            RIGHT_BRACKET => {
                self.print(93);
            }
            SAVE_COMMAND => {
                self.print(482);
            }
            SCAN_TOKENS => {
                self.print(483);
            }
            SEMICOLON => {
                self.print(59);
            }
            SHIP_OUT_COMMAND => {
                self.print(484);
            }
            SKIP_TO => {
                self.print(485);
            }
            STEP_TOKEN => {
                self.print(486);
            }
            STR_OP => {
                self.print(487);
            }
            TENSION => {
                self.print(488);
            }
            CurCmd(TO_TOKEN) => {
                self.print(489);
            }
            UNTIL_TOKEN => {
                self.print(490);
            }
            MACRO_DEF => {
                if m <= VAR_DEF {
                    if m == START_DEF {
                        self.print(654);
                    } else if m < START_DEF {
                        self.print(454);
                    } else {
                        self.print(655);
                    };
                } else if m == SECONDARY_PRIMARY_MACRO {
                    self.print(656);
                } else if m == TERTIARY_SECONDARY_MACRO {
                    self.print(657);
                } else {
                    self.print(658);
                };
            }
            ITERATION => {
                if m <= START_FOREVER {
                    if m == START_FOREVER {
                        self.print(661);
                    } else {
                        self.print(455);
                    };
                } else if m == 2370 {
                    self.print(659);
                } else {
                    self.print(660);
                };
            }
            MACRO_SPECIAL => {
                match m {
                    MACRO_PREFIX => {
                        self.print(663);
                    }
                    MACRO_AT => {
                        self.print_char(64);
                    }
                    MACRO_SUFFIX => {
                        self.print(664);
                    }
                    _ => {
                        self.print(662);
                    }
                };
            }
            PARAM_TYPE => {
                if m >= 2370 {
                    if m == 2370 {
                        self.print(675);
                    } else if m == 2520 {
                        self.print(676);
                    } else {
                        self.print(677);
                    };
                } else if m < SECONDARY_MACRO {
                    self.print(678);
                } else if m == SECONDARY_MACRO {
                    self.print(679);
                } else {
                    self.print(680);
                };
            }
            INPUT => {
                if m == 0 {
                    self.print(690);
                } else {
                    self.print(616);
                };
            }
            IF_TEST | FI_OR_ELSE => {
                match m {
                    IF_CODE => {
                        self.print(717);
                    }
                    FI_CODE => {
                        self.print(452);
                    }
                    ELSE_CODE => {
                        self.print(718);
                    }
                    _ => {
                        self.print(719);
                    }
                };
            }
            NULLARY
            | UNARY
            | PRIMARY_BINARY
            | SECONDARY_BINARY
            | TERTIARY_BINARY
            | EXPRESSION_BINARY
            | CYCLE
            | PLUS_OR_MINUS
            | SLASH
            | AMPERSAND
            | EQUALS
            | AND_COMMAND => {
                self.print_op(m);
            }
            TYPE_NAME => {
                self.print_type(Type(m));
            }
            STOP => {
                if m == 0 {
                    self.print(912);
                } else {
                    self.print(913);
                };
            }
            MODE_COMMAND => {
                match Interaction(m) {
                    BATCH_MODE => {
                        self.print(273);
                    }
                    NONSTOP_MODE => {
                        self.print(274);
                    }
                    SCROLL_MODE => {
                        self.print(275);
                    }
                    _ => {
                        self.print(919);
                    }
                };
            }
            PROTECTION_COMMAND => {
                if m == 0 {
                    self.print(920);
                } else {
                    self.print(921);
                };
            }
            SHOW_COMMAND => {
                match m {
                    SHOW_TOKEN_CODE => {
                        self.print(935);
                    }
                    SHOW_STATS_CODE => {
                        self.print(936);
                    }
                    SHOW_CODE => {
                        self.print(937);
                    }
                    SHOW_VAR_CODE => {
                        self.print(938);
                    }
                    _ => {
                        self.print(939);
                    }
                };
            }
            LEFT_DELIMITER | RIGHT_DELIMITER => {
                if c == LEFT_DELIMITER.0 {
                    self.print(942);
                } else {
                    self.print(943);
                };
                self.print(944);
                self.slow_print(self.symbols.text(Pointer(m)));
            }
            TAG_TOKEN => {
                if m == MEM_MIN {
                    self.print(945);
                } else {
                    self.print(946);
                };
            }
            DEFINED_MACRO => {
                self.print(947);
            }
            CurCmd(SECONDARY_PRIMARY_MACRO)
            | CurCmd(TERTIARY_SECONDARY_MACRO)
            | CurCmd(EXPRESSION_TERTIARY_MACRO) => {
                self.print_cmd_mod(MACRO_DEF.0, c)?;
                self.print(948);
                self.printer.print_ln(&mut self.input);
                self.show_token_list(
                    self.memory.link(self.memory.link(Pointer(m))).0,
                    MEM_MIN,
                    1000,
                    0,
                )?;
            }
            CurCmd(REPEAT_LOOP) => {
                self.print(949);
            }
            INTERNAL_QUANTITY => {
                self.slow_print(self.internals.int_name[(m - 1) as usize] as i32);
            }
            THING_TO_ADD => {
                if m == CONTOUR_CODE {
                    self.print(956);
                } else if m == DOUBLE_PATH_CODE {
                    self.print(957);
                } else {
                    self.print(958);
                };
            }
            WITH_OPTION => {
                if m == PEN_TYPE.0 {
                    self.print(959);
                } else {
                    self.print(960);
                };
            }
            CULL_OP => {
                if m == DROP_CODE {
                    self.print(961);
                } else {
                    self.print(962);
                };
            }
            MESSAGE_COMMAND => {
                if m < ERR_MESSAGE_CODE {
                    self.print(992);
                } else if m == ERR_MESSAGE_CODE {
                    self.print(993);
                } else {
                    self.print(994);
                };
            }
            TFM_COMMAND => {
                match m {
                    CHAR_LIST_CODE => {
                        self.print(1004);
                    }
                    LIG_TABLE_CODE => {
                        self.print(1005);
                    }
                    EXTENSIBLE_CODE => {
                        self.print(1006);
                    }
                    HEADER_BYTE_CODE => {
                        self.print(1007);
                    }
                    _ => {
                        self.print(1008);
                    }
                };
            }
            LIG_KERN_TOKEN => {
                match m {
                    0 => {
                        self.print(1026);
                    }
                    1 => {
                        self.print(1027);
                    }
                    2 => {
                        self.print(1029);
                    }
                    3 => {
                        self.print(1031);
                    }
                    5 => {
                        self.print(1028);
                    }
                    6 => {
                        self.print(1030);
                    }
                    7 => {
                        self.print(1032);
                    }
                    11 => {
                        self.print(1033);
                    }
                    _ => {
                        self.print(1034);
                    }
                };
            }
            SPECIAL_COMMAND => {
                if m == KNOWN.0 {
                    self.print(1059);
                } else {
                    self.print(1058);
                };
            }
            _ => {
                self.print(602);
            }
        };
        Ok(())
    }

    /// Here is a procedure that displays a given command in braces, in the
    /// user’s transcript file.
    ///
    /// §626
    pub fn show_cmd_mod(&mut self, mut c: i32, mut m: i32) -> Result<(), Exit> {
        self.internals.begin_diagnostic(&mut self.errors, &mut self.printer);
        self.print_nl(123);
        self.print_cmd_mod(c, m)?;
        self.print_char(125);
        self.end_diagnostic(false);
        Ok(())
    }

    /// The `runaway` procedure displays the first part of the text that occurred
    /// when METAFONT began its special [`scanner_status`], if that text has been saved.
    ///
    /// §665
    ///
    /// [`scanner_status`]: field@crate::input::lexer::Scanner::scanner_status
    pub fn runaway(&mut self) -> Result<(), Exit> {
        if self.scanner.scanner_status > FLUSHING {
            self.print_nl(637);
            match self.scanner.scanner_status {
                ABSORBING => {
                    self.print(638);
                }
                VAR_DEFINING | OP_DEFINING => {
                    self.print(639);
                }
                LOOP_DEFINING => {
                    self.print(640);
                }
                _ => {}
            };
            self.printer.print_ln(&mut self.input);
            self.show_token_list(
                self.memory.link(Pointer(29998)).0,
                MEM_MIN,
                ERROR_LINE - 10,
                0,
            )?;
        }
        Ok(())
    }

    /// The following subroutine
    /// is called when an ‘`outer`’ symbolic token has been scanned or
    /// when the end of a file has been reached. These two cases are distinguished
    /// by [`cur_sym`], which is zero at the end of a file.
    ///
    /// §661
    ///
    /// [`cur_sym`]: field@crate::input::lexer::Scanner::cur_sym
    pub fn check_outer_validity(&mut self) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut p: Pointer = Pointer(0);
        if self.scanner.scanner_status == NORMAL {
            ret = true;
        } else {
            self.errors.deletions_allowed = false;
            if self.scanner.cur_sym != 0 {
                p = self.get_avail()?;
                self.memory.set_info(p, self.scanner.cur_sym);
                self.input.begin_token_list(p, BACKED_UP)?;
            }
            if self.scanner.scanner_status > SKIPPING {
                self.runaway()?;
                if self.scanner.cur_sym == 0 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(622);
                } else {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.print_nl(261);
                    self.print(623);
                };
                self.print(624);
                self.errors.help_ptr = 4;
                self.errors.help_line[3] = 625;
                self.errors.help_line[2] = 626;
                self.errors.help_line[1] = 627;
                self.errors.help_line[0] = 628;
                match self.scanner.scanner_status {
                    FLUSHING => {
                        self.print(629);
                        self.errors.help_line[3] = 630;
                        self.scanner.cur_sym = Pointer(2363);
                    }
                    ABSORBING => {
                        self.print(631);
                        self.errors.help_line[3] = 632;
                        if self.scanner.warning_info == 0 {
                            self.scanner.cur_sym = Pointer(2367);
                        } else {
                            self.scanner.cur_sym = Pointer(2359);
                            self.symbols
                                .set_equiv(
                                    Pointer(2359),
                                    Pointer(self.scanner.warning_info),
                                );
                        };
                    }
                    VAR_DEFINING | OP_DEFINING => {
                        self.print(633);
                        if self.scanner.scanner_status == OP_DEFINING {
                            self.slow_print(
                                self.symbols.text(Pointer(self.scanner.warning_info)),
                            );
                        } else {
                            self.print_variable_name(
                                Pointer(self.scanner.warning_info),
                            )?;
                        };
                        self.scanner.cur_sym = Pointer(2365);
                    }
                    LOOP_DEFINING => {
                        self.print(634);
                        self.slow_print(
                            self.symbols.text(Pointer(self.scanner.warning_info)),
                        );
                        self.print(635);
                        self.errors.help_line[3] = 636;
                        self.scanner.cur_sym = Pointer(2364);
                    }
                    _ => {}
                };
                self.ins_error()?;
            } else {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.print_nl(261);
                self.print(617);
                self.print_int(self.scanner.warning_info);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = 618;
                self.errors.help_line[1] = 619;
                self.errors.help_line[0] = 620;
                if self.scanner.cur_sym == 0 {
                    self.errors.help_line[2] = 621;
                }
                self.scanner.cur_sym = Pointer(2366);
                self.ins_error()?;
            };
            self.errors.deletions_allowed = true;
            ret = false;
        };
        Ok(ret)
    }

    /// Sets [`cur_cmd`], [`cur_mod`], [`cur_sym`] to next token.
    ///
    /// And now we’re ready to take the plunge into `get_next` itself.
    ///
    /// §667
    ///
    /// [`cur_cmd`]: field@crate::input::lexer::Scanner::cur_cmd
    /// [`cur_mod`]: field@crate::input::lexer::Scanner::cur_mod
    /// [`cur_sym`]: field@crate::input::lexer::Scanner::cur_sym
    pub fn get_next(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        let mut c: i32 = 0;
        let mut class: i32 = 0;
        let mut n: i32 = 0;
        let mut f: i32 = 0;
        'l20_loop: loop {
            self.scanner.cur_sym = Pointer(0);
            if self.input.file_state() {
                'l40: {
                    'l87: {
                        'l86: {
                            'l30: {
                                'l85: {
                                    'l25_loop: loop {
                                        c = self.input.buffer[self.input.loc() as usize] as i32;
                                        self.input.set_loc(self.input.loc() + 1);
                                        class = self.internals.char_class[c as usize] as i32;
                                        match class {
                                            DIGIT_CLASS => {
                                                break 'l85;
                                            }
                                            PERIOD_CLASS => {
                                                class = self
                                                    .internals
                                                    .char_class[self.input.buffer[self.input.loc() as usize]
                                                    as i32 as usize] as i32;
                                                if class > PERIOD_CLASS {
                                                    continue 'l25_loop;
                                                } else if class < PERIOD_CLASS {
                                                    n = 0;
                                                    break 'l86;
                                                }
                                            }
                                            SPACE_CLASS => {
                                                continue 'l25_loop;
                                            }
                                            PERCENT_CLASS => {
                                                if self.input.name() > 2 {
                                                    self.input.line += 1;
                                                    self.input.first = self.input.start();
                                                    if !self.scanner.force_eof {
                                                        if {
                                                            let mut t0 = take(
                                                                &mut self
                                                                    .input
                                                                    .input_file[(self.input.index() - 1) as usize],
                                                            );
                                                            let r1 = self
                                                                .input
                                                                .input_ln(&mut t0, true, &mut self.base, &mut self.chars);
                                                            self.input.input_file[(self.input.index() - 1) as usize] = t0;
                                                            r1?
                                                        } {
                                                            self.firm_up_the_line()?;
                                                        } else {
                                                            self.scanner.force_eof = true;
                                                        };
                                                    }
                                                    if self.scanner.force_eof {
                                                        self.print_char(41);
                                                        self.input.open_parens -= 1;
                                                        self.input.term_out.flush();
                                                        self.scanner.force_eof = false;
                                                        self.input.end_file_reading()?;
                                                        if self.check_outer_validity()? {
                                                            continue 'l20_loop;
                                                        } else {
                                                            continue 'l20_loop;
                                                        };
                                                    }
                                                    self.input.buffer[self.input.limit() as usize] = 37;
                                                    self.input.first = self.input.limit() + 1;
                                                    self.input.set_loc(self.input.start());
                                                } else {
                                                    if self.input.input_ptr > 0 {
                                                        self.input.end_file_reading()?;
                                                        continue 'l20_loop;
                                                    }
                                                    if self.printer.selector < LOG_ONLY {
                                                        self.open_log_file()?;
                                                    }
                                                    if self.errors.interaction > NONSTOP_MODE {
                                                        if self.input.limit() == self.input.start() {
                                                            self.print_nl(651);
                                                        }
                                                        self.printer.print_ln(&mut self.input);
                                                        self.input.first = self.input.start();
                                                        self.print(42);
                                                        self.term_input()?;
                                                        self.input.set_limit(self.input.last);
                                                        self.input.buffer[self.input.limit() as usize] = 37;
                                                        self.input.first = self.input.limit() + 1;
                                                        self.input.set_loc(self.input.start());
                                                    } else {
                                                        return Err(Exit::FatalError(652));
                                                    };
                                                };
                                                if self.errors.interrupt != 0 {
                                                    self.pause_for_instructions()?;
                                                }
                                                continue 'l25_loop;
                                            }
                                            STRING_CLASS => {
                                                if self.input.buffer[self.input.loc() as usize] as i32 == 34
                                                {
                                                    self.scanner.cur_mod = 285;
                                                } else {
                                                    k = self.input.loc();
                                                    self.input.buffer[(self.input.limit() + 1) as usize] = 34;
                                                    loop {
                                                        self.input.set_loc(self.input.loc() + 1);
                                                        if self.input.buffer[self.input.loc() as usize] as i32 == 34
                                                        {
                                                            break;
                                                        }
                                                    };
                                                    if self.input.loc() > self.input.limit() {
                                                        self.input.set_loc(self.input.limit());
                                                        if self.errors.interaction == ERROR_STOP_MODE {}
                                                        self.print_nl(261);
                                                        self.print(644);
                                                        self.errors.help_ptr = 3;
                                                        self.errors.help_line[2] = 645;
                                                        self.errors.help_line[1] = 646;
                                                        self.errors.help_line[0] = 647;
                                                        self.errors.deletions_allowed = false;
                                                        self.error()?;
                                                        self.errors.deletions_allowed = true;
                                                        continue 'l20_loop;
                                                    }
                                                    if self.input.loc() == k + 1
                                                        && self.strings.length(self.input.buffer[k as usize] as i32)
                                                            == 1
                                                    {
                                                        self.scanner.cur_mod = self.input.buffer[k as usize] as i32;
                                                    } else {
                                                        if self.strings.pool_ptr + self.input.loc() - k
                                                            > self.strings.max_pool_ptr
                                                        {
                                                            if self.strings.pool_ptr + self.input.loc() - k > POOL_SIZE
                                                            {
                                                                return Err(
                                                                    Exit::Overflow(
                                                                        257,
                                                                        POOL_SIZE - self.strings.init_pool_ptr.0,
                                                                    ),
                                                                );
                                                            }
                                                            self.strings.max_pool_ptr = self.strings.pool_ptr
                                                                + self.input.loc() - k;
                                                        }
                                                        loop {
                                                            self.strings.str_pool[self.strings.pool_ptr.index()] = self
                                                                .input
                                                                .buffer[k as usize] as i32 as u8;
                                                            self.strings.pool_ptr += 1;
                                                            k += 1;
                                                            if k == self.input.loc() {
                                                                break;
                                                            }
                                                        };
                                                        self.scanner.cur_mod = self.strings.make_string()?;
                                                    };
                                                };
                                                self.input.set_loc(self.input.loc() + 1);
                                                self.scanner.cur_cmd = STRING_TOKEN;
                                                return Ok(());
                                            }
                                            5 | 6 | 7 | 8 => {
                                                k = self.input.loc() - 1;
                                                break 'l40;
                                            }
                                            INVALID_CLASS => {
                                                if self.errors.interaction == ERROR_STOP_MODE {}
                                                self.print_nl(261);
                                                self.print(641);
                                                self.errors.help_ptr = 2;
                                                self.errors.help_line[1] = 642;
                                                self.errors.help_line[0] = 643;
                                                self.errors.deletions_allowed = false;
                                                self.error()?;
                                                self.errors.deletions_allowed = true;
                                                continue 'l20_loop;
                                            }
                                            _ => {}
                                        };
                                        k = self.input.loc() - 1;
                                        while self
                                            .internals
                                            .char_class[self.input.buffer[self.input.loc() as usize]
                                            as i32 as usize] as i32 == class
                                        {
                                            self.input.set_loc(self.input.loc() + 1);
                                        }
                                        break 'l40;
                                    };
                                };
                                n = c - 48;
                                while self
                                    .internals
                                    .char_class[self.input.buffer[self.input.loc() as usize]
                                    as i32 as usize] as i32 == DIGIT_CLASS
                                {
                                    if n < 4096 {
                                        n = 10 * n
                                            + self.input.buffer[self.input.loc() as usize] as i32 - 48;
                                    }
                                    self.input.set_loc(self.input.loc() + 1);
                                }
                                if self.input.buffer[self.input.loc() as usize] as i32 == 46
                                {
                                    if self
                                        .internals
                                        .char_class[self
                                        .input
                                        .buffer[(self.input.loc() + 1) as usize] as i32 as usize]
                                        as i32 == DIGIT_CLASS
                                    {
                                        break 'l30;
                                    }
                                }
                                f = 0;
                                break 'l87;
                            };
                            self.input.set_loc(self.input.loc() + 1);
                        };
                        k = 0;
                        loop {
                            if k < 17 {
                                self.printer.dig[k as usize] = (self
                                    .input
                                    .buffer[self.input.loc() as usize] as i32 - 48) as u8;
                                k += 1;
                            }
                            self.input.set_loc(self.input.loc() + 1);
                            if self
                                .internals
                                .char_class[self.input.buffer[self.input.loc() as usize]
                                as i32 as usize] as i32 != DIGIT_CLASS
                            {
                                break;
                            }
                        };
                        f = self.printer.round_decimals(k).0;
                        if f == 65536 {
                            n += 1;
                            f = 0;
                        }
                    };
                    if n < 4096 {
                        self.scanner.cur_mod = n * 65536 + f;
                    } else {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.print_nl(261);
                        self.print(648);
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = 649;
                        self.errors.help_line[0] = 650;
                        self.errors.deletions_allowed = false;
                        self.error()?;
                        self.errors.deletions_allowed = true;
                        self.scanner.cur_mod = 268435455;
                    };
                    self.scanner.cur_cmd = NUMERIC_TOKEN;
                    return Ok(());
                };
                self.scanner.cur_sym = self
                    .symbols
                    .id_lookup(
                        k,
                        self.input.loc() - k,
                        &mut self.input,
                        &mut self.strings,
                    )?;
            } else if self.input.loc() >= self.memory.hi_mem_min.0 {
                self.scanner.cur_sym = self.memory.info(Pointer(self.input.loc()));
                self.input.set_loc(self.memory.link(Pointer(self.input.loc())).0);
                if self.scanner.cur_sym >= 2370 {
                    if self.scanner.cur_sym >= 2520 {
                        if self.scanner.cur_sym >= 2670 {
                            self.scanner.cur_sym -= PARAM_SIZE;
                        }
                        self.input
                            .begin_token_list(
                                Pointer(
                                    self
                                        .input
                                        .param_stack[(self.input.param_start()
                                        + self.scanner.cur_sym - 2520)
                                        .index()] as i32,
                                ),
                                PARAMETER,
                            )?;
                        continue 'l20_loop;
                    } else {
                        self.scanner.cur_cmd = CAPSULE_TOKEN;
                        self.scanner.cur_mod = Pointer(
                                self
                                    .input
                                    .param_stack[(self.input.param_start()
                                    + self.scanner.cur_sym - 2370)
                                    .index()] as i32,
                            )
                            .0;
                        self.scanner.cur_sym = Pointer(0);
                        return Ok(());
                    };
                }
            } else if self.input.loc() > MEM_MIN {
                if self.memory.name_type(Pointer(self.input.loc())) == TOKEN {
                    self.scanner.cur_mod = self.memory.value(Pointer(self.input.loc()));
                    if self.memory.type_(Pointer(self.input.loc())) == KNOWN {
                        self.scanner.cur_cmd = NUMERIC_TOKEN;
                    } else {
                        self.scanner.cur_cmd = STRING_TOKEN;
                        if (self.strings.str_ref[self.scanner.cur_mod as usize] as i32)
                            < MAX_STR_REF
                        {
                            self.strings.str_ref[self.scanner.cur_mod as usize] = (self
                                .strings
                                .str_ref[self.scanner.cur_mod as usize] as i32 + 1) as u8;
                        }
                    };
                } else {
                    self.scanner.cur_mod = self.input.loc();
                    self.scanner.cur_cmd = CAPSULE_TOKEN;
                };
                self.input.set_loc(self.memory.link(Pointer(self.input.loc())).0);
                return Ok(());
            } else {
                self.end_token_list()?;
                continue 'l20_loop;
            };
            self.scanner.cur_cmd = self.symbols.eq_type(self.scanner.cur_sym);
            self.scanner.cur_mod = self.symbols.equiv(self.scanner.cur_sym).0;
            if self.scanner.cur_cmd >= OUTER_TAG {
                if self.check_outer_validity()? {
                    self.scanner.cur_cmd = CurCmd(self.scanner.cur_cmd.0 - OUTER_TAG);
                } else {
                    continue 'l20_loop;
                };
            }
            break 'l20_loop;
        };
        Ok(())
    }

    /// If the user has set the [`pausing`] parameter to some positive value,
    /// and if nonstop mode has not been selected, each line of input is displayed
    /// on the terminal and the transcript file, followed by ‘`=>`’.
    /// METAFONT waits for a response. If the response is null (i.e., if nothing is
    /// typed except perhaps a few blank spaces), the original
    /// line is accepted as it stands; otherwise the line typed is
    /// used instead of the line in the file.
    ///
    /// §682
    ///
    /// [`pausing`]: crate::symbols::commands::PAUSING
    pub fn firm_up_the_line(&mut self) -> Result<(), Exit> {
        let mut k: i32 = 0;
        self.input.set_limit(self.input.last);
        if self.internals.internal[30] > 0 {
            if self.errors.interaction > NONSTOP_MODE {
                self.printer.print_ln(&mut self.input);
                if self.input.start() < self.input.limit() {
                    for i0 in self.input.start()..=self.input.limit() - 1 {
                        k = i0;
                        self.print(self.input.buffer[k as usize] as i32);
                    }
                }
                self.input.first = self.input.limit();
                self.print(653);
                self.term_input()?;
                if self.input.last > self.input.first {
                    for i1 in self.input.first..=self.input.last - 1 {
                        k = i1;
                        self
                            .input
                            .buffer[(k + self.input.start() - self.input.first)
                            as usize] = self.input.buffer[k as usize] as i32 as u8;
                    }
                    self.input
                        .set_limit(
                            self.input.start() + self.input.last - self.input.first,
                        );
                }
            }
        }
        Ok(())
    }
}
