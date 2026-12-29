//! Part 30: Introduction to the syntactic routines
//!
//! # §624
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
//! Our current goal is to come to grips with the `get_next` procedure,
//! which is the keystone of METAFONT’s input mechanism. Each call of `get_next`
//! sets the value of three variables `cur_cmd`, `cur_mod`, and `cur_sym`,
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
//! Underlying this external behavior of `get_next` is all the machinery
//! necessary to convert from character files to tokens. At a given time we
//! may be only partially finished with the reading of several files (for
//! which `input` was specified), and partially finished with the expansion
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
//! recursive process, but the `get_next` procedure is not recursive.
use super::*;
impl Mf {
    /// The `print_cmd_mod` routine prints a symbolic interpretation of a
    /// command code and its modifier.
    /// It consists of a rather tedious sequence of print
    /// commands, and most of it is essentially an inverse to the `primitive`
    /// routine that enters a METAFONT primitive into `hash` and `eqtb`. Therefore almost
    /// all of this procedure appears elsewhere in the program, together with the
    /// corresponding `primitive` calls.
    ///
    /// §625
    pub fn print_cmd_mod(&mut self, mut c: i32, mut m: i32) {
        match c {
            ADD_TO_COMMAND => {
                self.print(462);
            }
            ASSIGNMENT => {
                self.print(461);
            }
            AT_LEAST => {
                self.print(464);
            }
            AT_TOKEN => {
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
            FROM_TOKEN => {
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
            TO_TOKEN => {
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
                self.print_type(m);
            }
            STOP => {
                if m == 0 {
                    self.print(912);
                } else {
                    self.print(913);
                };
            }
            MODE_COMMAND => {
                match m {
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
                if c == LEFT_DELIMITER {
                    self.print(942);
                } else {
                    self.print(943);
                };
                self.print(944);
                self.slow_print(self.text(m));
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
            SECONDARY_PRIMARY_MACRO
            | TERTIARY_SECONDARY_MACRO
            | EXPRESSION_TERTIARY_MACRO => {
                self.print_cmd_mod(MACRO_DEF, c);
                self.print(948);
                self.print_ln();
                self.show_token_list(self.link(self.link(m)), MEM_MIN, 1000, 0);
            }
            REPEAT_LOOP => {
                self.print(949);
            }
            INTERNAL_QUANTITY => {
                self.slow_print(self.int_name[(m - 1) as usize] as i32);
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
                if m == PEN_TYPE {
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
                if m == KNOWN {
                    self.print(1059);
                } else {
                    self.print(1058);
                };
            }
            _ => {
                self.print(602);
            }
        };
    }
    /// Here is a procedure that displays a given command in braces, in the
    /// user’s transcript file.
    ///
    /// §626
    pub fn show_cmd_mod(&mut self, mut c: i32, mut m: i32) {
        self.begin_diagnostic();
        self.print_nl(123);
        self.print_cmd_mod(c, m);
        self.print_char(125);
        self.end_diagnostic(false);
    }
}
