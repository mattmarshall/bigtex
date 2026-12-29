//! Part 21: Introduction to the syntactic routines
//!
//! # §300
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
//! Our current goal is to come to grips with the `get_next` procedure,
//! which is the keystone of TeX’s input mechanism. Each call of `get_next`
//! sets the value of three variables `cur_cmd`, `cur_chr`, and `cur_cs`,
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
//! Underlying this external behavior of `get_next` is all the machinery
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
//! recursive process, but the `get_next` procedure is not recursive.
//! Therefore it will not be difficult to translate these algorithms into
//! low-level languages that do not support recursion.
use super::*;
impl Tex {
    /// The `print_cmd_chr` routine prints a symbolic interpretation of a
    /// command code and its modifier. This is used in certain ‘`You can't`’
    /// error messages, and in the implementation of diagnostic routines like
    /// `\show`.
    ///
    /// The body of `print_cmd_chr` is a rather tedious listing of print
    /// commands, and most of it is essentially an inverse to the `primitive`
    /// routine that enters a TeX primitive into `eqtb`. Therefore much of
    /// this procedure appears elsewhere in the program,
    /// together with the corresponding `primitive` calls.
    ///
    /// §301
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
                self.slow_print(self.font_name[chr_code as usize]);
                if self.font_size[chr_code as usize]
                    != self.font_dsize[chr_code as usize]
                {
                    self.print(740);
                    self.print_scaled(self.font_size[chr_code as usize]);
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
        if self.mode() != self.shown_mode {
            self.print_mode(self.mode());
            self.print(567);
            self.shown_mode = self.mode();
        }
        self.print_cmd_chr(self.cur_cmd, self.cur_chr);
        self.print_char(125);
        self.end_diagnostic(false);
    }
}
