//! Part 21: Introduction to the syntactic routines
//!
//! # §325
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
    /// §326
    pub fn print_cmd_chr(&mut self, mut cmd: i32, mut chr_code: i32) {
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
            SUB_MARK => {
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
                    self.print_esc(407);
                    self.print_int(chr_code - SKIP_BASE);
                } else {
                    self.print_esc(408);
                    self.print_int(chr_code - MU_SKIP_BASE);
                };
            }
            ASSIGN_TOKS => {
                if chr_code >= TOKS_BASE {
                    self.print_esc(422);
                    self.print_int(chr_code - TOKS_BASE);
                } else {
                    match chr_code {
                        OUTPUT_ROUTINE_LOC => {
                            self.print_esc(409);
                        }
                        EVERY_PAR_LOC => {
                            self.print_esc(410);
                        }
                        EVERY_MATH_LOC => {
                            self.print_esc(411);
                        }
                        EVERY_DISPLAY_LOC => {
                            self.print_esc(412);
                        }
                        EVERY_HBOX_LOC => {
                            self.print_esc(413);
                        }
                        EVERY_VBOX_LOC => {
                            self.print_esc(414);
                        }
                        EVERY_JOB_LOC => {
                            self.print_esc(415);
                        }
                        EVERY_CR_LOC => {
                            self.print_esc(416);
                        }
                        EVERY_EOF_LOC => {
                            self.print_esc(1950);
                        }
                        PDF_PAGES_ATTR_LOC => {
                            self.print_esc(418);
                        }
                        PDF_PAGE_ATTR_LOC => {
                            self.print_esc(419);
                        }
                        PDF_PAGE_RESOURCES_LOC => {
                            self.print_esc(420);
                        }
                        PDF_PK_MODE_LOC => {
                            self.print_esc(421);
                        }
                        _ => {
                            self.print_esc(417);
                        }
                    };
                };
            }
            ASSIGN_INT => {
                if chr_code < COUNT_BASE {
                    self.print_param(chr_code - INT_BASE);
                } else {
                    self.print_esc(529);
                    self.print_int(chr_code - COUNT_BASE);
                };
            }
            ASSIGN_DIMEN => {
                if chr_code < SCALED_BASE {
                    self.print_length_param(chr_code - DIMEN_BASE);
                } else {
                    self.print_esc(566);
                    self.print_int(chr_code - SCALED_BASE);
                };
            }
            ACCENT => {
                self.print_esc(576);
            }
            ADVANCE => {
                self.print_esc(577);
            }
            AFTER_ASSIGNMENT => {
                self.print_esc(578);
            }
            AFTER_GROUP => {
                self.print_esc(579);
            }
            ASSIGN_FONT_DIMEN => {
                self.print_esc(589);
            }
            BEGIN_GROUP => {
                self.print_esc(580);
            }
            BREAK_PENALTY => {
                self.print_esc(602);
            }
            CHAR_NUM => {
                self.print_esc(581);
            }
            CS_NAME => {
                self.print_esc(572);
            }
            DEF_FONT => {
                self.print_esc(586);
            }
            LETTERSPACE_FONT => {
                self.print_esc(587);
            }
            PDF_COPY_FONT => {
                self.print_esc(588);
            }
            DELIM_NUM => {
                self.print_esc(582);
            }
            DIVIDE => {
                self.print_esc(583);
            }
            END_CS_NAME => {
                self.print_esc(573);
            }
            END_GROUP => {
                self.print_esc(584);
            }
            EX_SPACE => {
                self.print_esc(32);
            }
            EXPAND_AFTER => {
                if chr_code == 0 {
                    self.print_esc(585);
                } else {
                    self.print_esc(918);
                };
            }
            HALIGN => {
                self.print_esc(590);
            }
            HRULE => {
                self.print_esc(591);
            }
            IGNORE_SPACES => {
                if chr_code == 0 {
                    self.print_esc(592);
                } else {
                    self.print_esc(569);
                };
            }
            INSERT => {
                self.print_esc(339);
            }
            ITAL_CORR => {
                self.print_esc(47);
            }
            MARK => {
                self.print_esc(362);
                if chr_code > 0 {
                    self.print_char(115);
                }
            }
            MATH_ACCENT => {
                self.print_esc(593);
            }
            MATH_CHAR_NUM => {
                self.print_esc(594);
            }
            MATH_CHOICE => {
                self.print_esc(595);
            }
            MULTIPLY => {
                self.print_esc(596);
            }
            NO_ALIGN => {
                self.print_esc(597);
            }
            NO_BOUNDARY => {
                self.print_esc(598);
            }
            NO_EXPAND => {
                if chr_code == 0 {
                    self.print_esc(599);
                } else {
                    self.print_esc(569);
                };
            }
            NON_SCRIPT => {
                self.print_esc(344);
            }
            OMIT => {
                self.print_esc(600);
            }
            RADICAL => {
                self.print_esc(604);
            }
            READ_TO_CS => {
                if chr_code == 0 {
                    self.print_esc(605);
                } else {
                    self.print_esc(2014);
                };
            }
            RELAX => {
                self.print_esc(606);
            }
            SET_BOX => {
                self.print_esc(607);
            }
            SET_PREV_GRAF => {
                self.print_esc(603);
            }
            SET_SHAPE => {
                match chr_code {
                    PAR_SHAPE_LOC => {
                        self.print_esc(601);
                    }
                    INTER_LINE_PENALTIES_LOC => {
                        self.print_esc(2051);
                    }
                    CLUB_PENALTIES_LOC => {
                        self.print_esc(2052);
                    }
                    WIDOW_PENALTIES_LOC => {
                        self.print_esc(2053);
                    }
                    DISPLAY_WIDOW_PENALTIES_LOC => {
                        self.print_esc(2054);
                    }
                    _ => {}
                };
            }
            THE => {
                if chr_code == 0 {
                    self.print_esc(608);
                } else if chr_code == 1 {
                    self.print_esc(1989);
                } else {
                    self.print_esc(1990);
                };
            }
            TOKS_REGISTER => {
                self.print_esc(422);
                if chr_code != MEM_BOT {
                    self.print_sa_num(chr_code);
                }
            }
            VADJUST => {
                self.print_esc(363);
            }
            VALIGN => {
                if chr_code == 0 {
                    self.print_esc(609);
                } else {
                    match chr_code {
                        BEGIN_L_CODE => {
                            self.print_esc(2000);
                        }
                        END_L_CODE => {
                            self.print_esc(2001);
                        }
                        BEGIN_R_CODE => {
                            self.print_esc(2002);
                        }
                        _ => {
                            self.print_esc(2003);
                        }
                    };
                };
            }
            VCENTER => {
                self.print_esc(610);
            }
            VRULE => {
                self.print_esc(611);
            }
            PAR_END => {
                self.print_esc(673);
            }
            INPUT => {
                if chr_code == 0 {
                    self.print_esc(705);
                } else if chr_code == 2 {
                    self.print_esc(2012);
                } else {
                    self.print_esc(706);
                };
            }
            TOP_BOT_MARK => {
                match chr_code % 5 {
                    FIRST_MARK_CODE => {
                        self.print_esc(708);
                    }
                    BOT_MARK_CODE => {
                        self.print_esc(709);
                    }
                    SPLIT_FIRST_MARK_CODE => {
                        self.print_esc(710);
                    }
                    SPLIT_BOT_MARK_CODE => {
                        self.print_esc(711);
                    }
                    _ => {
                        self.print_esc(707);
                    }
                };
                if chr_code >= 5 {
                    self.print_char(115);
                }
            }
            REGISTER => {
                if chr_code < MEM_BOT || chr_code > 19 {
                    cmd = self.sa_type(chr_code);
                } else {
                    cmd = chr_code;
                    chr_code = 0;
                };
                if cmd == INT_VAL {
                    self.print_esc(529);
                } else if cmd == DIMEN_VAL {
                    self.print_esc(566);
                } else if cmd == GLUE_VAL {
                    self.print_esc(407);
                } else {
                    self.print_esc(408);
                };
                if chr_code != 0 {
                    self.print_sa_num(chr_code);
                }
            }
            SET_AUX => {
                if chr_code == VMODE {
                    self.print_esc(745);
                } else {
                    self.print_esc(744);
                };
            }
            SET_PAGE_INT => {
                if chr_code == 0 {
                    self.print_esc(746);
                } else if chr_code == 2 {
                    self.print_esc(1995);
                } else {
                    self.print_esc(747);
                };
            }
            SET_BOX_DIMEN => {
                if chr_code == WIDTH_OFFSET {
                    self.print_esc(748);
                } else if chr_code == HEIGHT_OFFSET {
                    self.print_esc(749);
                } else {
                    self.print_esc(750);
                };
            }
            LAST_ITEM => {
                match chr_code {
                    INT_VAL => {
                        self.print_esc(751);
                    }
                    DIMEN_VAL => {
                        self.print_esc(752);
                    }
                    GLUE_VAL => {
                        self.print_esc(753);
                    }
                    INPUT_LINE_NO_CODE => {
                        self.print_esc(754);
                    }
                    LAST_NODE_TYPE_CODE => {
                        self.print_esc(1947);
                    }
                    ETEX_VERSION_CODE => {
                        self.print_esc(1948);
                    }
                    CURRENT_GROUP_LEVEL_CODE => {
                        self.print_esc(1974);
                    }
                    CURRENT_GROUP_TYPE_CODE => {
                        self.print_esc(1975);
                    }
                    CURRENT_IF_LEVEL_CODE => {
                        self.print_esc(1976);
                    }
                    CURRENT_IF_TYPE_CODE => {
                        self.print_esc(1977);
                    }
                    CURRENT_IF_BRANCH_CODE => {
                        self.print_esc(1978);
                    }
                    FONT_CHAR_WD_CODE => {
                        self.print_esc(1979);
                    }
                    FONT_CHAR_HT_CODE => {
                        self.print_esc(1980);
                    }
                    FONT_CHAR_DP_CODE => {
                        self.print_esc(1981);
                    }
                    FONT_CHAR_IC_CODE => {
                        self.print_esc(1982);
                    }
                    PAR_SHAPE_LENGTH_CODE => {
                        self.print_esc(1983);
                    }
                    PAR_SHAPE_INDENT_CODE => {
                        self.print_esc(1984);
                    }
                    PAR_SHAPE_DIMEN_CODE => {
                        self.print_esc(1985);
                    }
                    39 => {
                        self.print_esc(2026);
                    }
                    40 => {
                        self.print_esc(2027);
                    }
                    41 => {
                        self.print_esc(2028);
                    }
                    42 => {
                        self.print_esc(2029);
                    }
                    GLUE_STRETCH_ORDER_CODE => {
                        self.print_esc(2034);
                    }
                    GLUE_SHRINK_ORDER_CODE => {
                        self.print_esc(2035);
                    }
                    GLUE_STRETCH_CODE => {
                        self.print_esc(2036);
                    }
                    GLUE_SHRINK_CODE => {
                        self.print_esc(2037);
                    }
                    MU_TO_GLUE_CODE => {
                        self.print_esc(2038);
                    }
                    GLUE_TO_MU_CODE => {
                        self.print_esc(2039);
                    }
                    PDFTEX_VERSION_CODE => {
                        self.print_esc(756);
                    }
                    PDF_LAST_OBJ_CODE => {
                        self.print_esc(757);
                    }
                    PDF_LAST_XFORM_CODE => {
                        self.print_esc(758);
                    }
                    PDF_LAST_XIMAGE_CODE => {
                        self.print_esc(759);
                    }
                    PDF_LAST_XIMAGE_PAGES_CODE => {
                        self.print_esc(760);
                    }
                    PDF_LAST_ANNOT_CODE => {
                        self.print_esc(761);
                    }
                    PDF_LAST_X_POS_CODE => {
                        self.print_esc(762);
                    }
                    PDF_LAST_Y_POS_CODE => {
                        self.print_esc(763);
                    }
                    PDF_RETVAL_CODE => {
                        self.print_esc(764);
                    }
                    PDF_LAST_XIMAGE_COLORDEPTH_CODE => {
                        self.print_esc(765);
                    }
                    ELAPSED_TIME_CODE => {
                        self.print_esc(766);
                    }
                    PDF_SHELL_ESCAPE_CODE => {
                        self.print_esc(767);
                    }
                    RANDOM_SEED_CODE => {
                        self.print_esc(768);
                    }
                    PDF_LAST_LINK_CODE => {
                        self.print_esc(769);
                    }
                    _ => {
                        self.print_esc(755);
                    }
                };
            }
            CONVERT => {
                match chr_code {
                    NUMBER_CODE => {
                        self.print_esc(828);
                    }
                    ROMAN_NUMERAL_CODE => {
                        self.print_esc(829);
                    }
                    STRING_CODE => {
                        self.print_esc(830);
                    }
                    MEANING_CODE => {
                        self.print_esc(831);
                    }
                    FONT_NAME_CODE => {
                        self.print_esc(832);
                    }
                    ETEX_REVISION_CODE => {
                        self.print_esc(861);
                    }
                    EXPANDED_CODE => {
                        self.print_esc(833);
                    }
                    PDFTEX_REVISION_CODE => {
                        self.print_esc(834);
                    }
                    PDFTEX_BANNER_CODE => {
                        self.print_esc(835);
                    }
                    PDF_FONT_NAME_CODE => {
                        self.print_esc(836);
                    }
                    PDF_FONT_OBJNUM_CODE => {
                        self.print_esc(837);
                    }
                    PDF_FONT_SIZE_CODE => {
                        self.print_esc(838);
                    }
                    PDF_PAGE_REF_CODE => {
                        self.print_esc(839);
                    }
                    LEFT_MARGIN_KERN_CODE => {
                        self.print_esc(840);
                    }
                    RIGHT_MARGIN_KERN_CODE => {
                        self.print_esc(841);
                    }
                    PDF_XFORM_NAME_CODE => {
                        self.print_esc(842);
                    }
                    PDF_ESCAPE_STRING_CODE => {
                        self.print_esc(843);
                    }
                    PDF_ESCAPE_NAME_CODE => {
                        self.print_esc(844);
                    }
                    PDF_ESCAPE_HEX_CODE => {
                        self.print_esc(845);
                    }
                    PDF_UNESCAPE_HEX_CODE => {
                        self.print_esc(846);
                    }
                    PDF_CREATION_DATE_CODE => {
                        self.print_esc(847);
                    }
                    PDF_FILE_MOD_DATE_CODE => {
                        self.print_esc(848);
                    }
                    PDF_FILE_SIZE_CODE => {
                        self.print_esc(849);
                    }
                    PDF_MDFIVE_SUM_CODE => {
                        self.print_esc(850);
                    }
                    PDF_FILE_DUMP_CODE => {
                        self.print_esc(851);
                    }
                    PDF_MATCH_CODE => {
                        self.print_esc(852);
                    }
                    PDF_LAST_MATCH_CODE => {
                        self.print_esc(853);
                    }
                    PDF_STRCMP_CODE => {
                        self.print_esc(854);
                    }
                    PDF_COLORSTACK_INIT_CODE => {
                        self.print_esc(855);
                    }
                    UNIFORM_DEVIATE_CODE => {
                        self.print_esc(856);
                    }
                    NORMAL_DEVIATE_CODE => {
                        self.print_esc(857);
                    }
                    PDF_INSERT_HT_CODE => {
                        self.print_esc(859);
                    }
                    PDF_XIMAGE_BBOX_CODE => {
                        self.print_esc(860);
                    }
                    _ => {
                        self.print_esc(858);
                    }
                };
            }
            IF_TEST => {
                if chr_code >= UNLESS_CODE {
                    self.print_esc(918);
                }
                match chr_code % UNLESS_CODE {
                    IF_CAT_CODE => {
                        self.print_esc(901);
                    }
                    IF_INT_CODE => {
                        self.print_esc(902);
                    }
                    IF_DIM_CODE => {
                        self.print_esc(903);
                    }
                    IF_ODD_CODE => {
                        self.print_esc(904);
                    }
                    IF_VMODE_CODE => {
                        self.print_esc(905);
                    }
                    IF_HMODE_CODE => {
                        self.print_esc(906);
                    }
                    IF_MMODE_CODE => {
                        self.print_esc(907);
                    }
                    IF_INNER_CODE => {
                        self.print_esc(908);
                    }
                    IF_VOID_CODE => {
                        self.print_esc(909);
                    }
                    IF_HBOX_CODE => {
                        self.print_esc(910);
                    }
                    IF_VBOX_CODE => {
                        self.print_esc(911);
                    }
                    IFX_CODE => {
                        self.print_esc(912);
                    }
                    IF_EOF_CODE => {
                        self.print_esc(913);
                    }
                    IF_TRUE_CODE => {
                        self.print_esc(914);
                    }
                    IF_FALSE_CODE => {
                        self.print_esc(915);
                    }
                    IF_CASE_CODE => {
                        self.print_esc(916);
                    }
                    IF_PDFPRIMITIVE_CODE => {
                        self.print_esc(917);
                    }
                    IF_DEF_CODE => {
                        self.print_esc(2015);
                    }
                    IF_CS_CODE => {
                        self.print_esc(2016);
                    }
                    IF_FONT_CHAR_CODE => {
                        self.print_esc(2017);
                    }
                    IF_IN_CSNAME_CODE => {
                        self.print_esc(2018);
                    }
                    IF_PDFABS_NUM_CODE => {
                        self.print_esc(2019);
                    }
                    IF_PDFABS_DIM_CODE => {
                        self.print_esc(2020);
                    }
                    _ => {
                        self.print_esc(900);
                    }
                };
            }
            FI_OR_ELSE => {
                if chr_code == FI_CODE {
                    self.print_esc(919);
                } else if chr_code == OR_CODE {
                    self.print_esc(920);
                } else {
                    self.print_esc(921);
                };
            }
            TAB_MARK => {
                if chr_code == SPAN_CODE {
                    self.print_esc(1297);
                } else {
                    self.print(1301);
                    self.print(chr_code);
                };
            }
            CAR_RET => {
                if chr_code == CR_CODE {
                    self.print_esc(1298);
                } else {
                    self.print_esc(1299);
                };
            }
            SET_PAGE_DIMEN => {
                match chr_code {
                    0 => {
                        self.print_esc(1375);
                    }
                    1 => {
                        self.print_esc(1376);
                    }
                    2 => {
                        self.print_esc(1377);
                    }
                    3 => {
                        self.print_esc(1378);
                    }
                    4 => {
                        self.print_esc(1379);
                    }
                    5 => {
                        self.print_esc(1380);
                    }
                    6 => {
                        self.print_esc(1381);
                    }
                    _ => {
                        self.print_esc(1382);
                    }
                };
            }
            STOP => {
                if chr_code == 1 {
                    self.print_esc(1429);
                } else {
                    self.print_esc(352);
                };
            }
            HSKIP => {
                match chr_code {
                    SKIP_CODE => {
                        self.print_esc(1430);
                    }
                    FIL_CODE => {
                        self.print_esc(1431);
                    }
                    FILL_CODE => {
                        self.print_esc(1432);
                    }
                    SS_CODE => {
                        self.print_esc(1433);
                    }
                    _ => {
                        self.print_esc(1434);
                    }
                };
            }
            VSKIP => {
                match chr_code {
                    SKIP_CODE => {
                        self.print_esc(1435);
                    }
                    FIL_CODE => {
                        self.print_esc(1436);
                    }
                    FILL_CODE => {
                        self.print_esc(1437);
                    }
                    SS_CODE => {
                        self.print_esc(1438);
                    }
                    _ => {
                        self.print_esc(1439);
                    }
                };
            }
            MSKIP => {
                self.print_esc(345);
            }
            KERN => {
                self.print_esc(324);
            }
            MKERN => {
                self.print_esc(351);
            }
            HMOVE => {
                if chr_code == 1 {
                    self.print_esc(1457);
                } else {
                    self.print_esc(1458);
                };
            }
            VMOVE => {
                if chr_code == 1 {
                    self.print_esc(1459);
                } else {
                    self.print_esc(1460);
                };
            }
            MAKE_BOX => {
                match chr_code {
                    BOX_CODE => {
                        self.print_esc(424);
                    }
                    COPY_CODE => {
                        self.print_esc(1461);
                    }
                    LAST_BOX_CODE => {
                        self.print_esc(1462);
                    }
                    VSPLIT_CODE => {
                        self.print_esc(1370);
                    }
                    VTOP_CODE => {
                        self.print_esc(1463);
                    }
                    5 => {
                        self.print_esc(1372);
                    }
                    _ => {
                        self.print_esc(1464);
                    }
                };
            }
            LEADER_SHIP => {
                if chr_code == A_LEADERS {
                    self.print_esc(1466);
                } else if chr_code == C_LEADERS {
                    self.print_esc(1467);
                } else if chr_code == X_LEADERS {
                    self.print_esc(1468);
                } else {
                    self.print_esc(1465);
                };
            }
            START_PAR => {
                if chr_code == 0 {
                    self.print_esc(1485);
                } else if chr_code == 1 {
                    self.print_esc(1484);
                } else {
                    self.print_esc(1486);
                };
            }
            REMOVE_ITEM => {
                if chr_code == GLUE_NODE {
                    self.print_esc(1498);
                } else if chr_code == KERN_NODE {
                    self.print_esc(1497);
                } else {
                    self.print_esc(1496);
                };
            }
            UN_HBOX => {
                if chr_code == COPY_CODE {
                    self.print_esc(1500);
                } else {
                    self.print_esc(1499);
                };
            }
            UN_VBOX => {
                if chr_code == COPY_CODE {
                    self.print_esc(1502);
                } else if chr_code == LAST_BOX_CODE {
                    self.print_esc(2049);
                } else if chr_code == VSPLIT_CODE {
                    self.print_esc(2050);
                } else {
                    self.print_esc(1501);
                };
            }
            DISCRETIONARY => {
                if chr_code == 1 {
                    self.print_esc(45);
                } else {
                    self.print_esc(360);
                };
            }
            EQ_NO => {
                if chr_code == 1 {
                    self.print_esc(1534);
                } else {
                    self.print_esc(1533);
                };
            }
            MATH_COMP => {
                match chr_code {
                    ORD_NOAD => {
                        self.print_esc(1264);
                    }
                    OP_NOAD => {
                        self.print_esc(1265);
                    }
                    BIN_NOAD => {
                        self.print_esc(1266);
                    }
                    REL_NOAD => {
                        self.print_esc(1267);
                    }
                    OPEN_NOAD => {
                        self.print_esc(1268);
                    }
                    CLOSE_NOAD => {
                        self.print_esc(1269);
                    }
                    PUNCT_NOAD => {
                        self.print_esc(1270);
                    }
                    INNER_NOAD => {
                        self.print_esc(1271);
                    }
                    UNDER_NOAD => {
                        self.print_esc(1273);
                    }
                    _ => {
                        self.print_esc(1272);
                    }
                };
            }
            LIMIT_SWITCH => {
                if chr_code == LIMITS {
                    self.print_esc(1277);
                } else if chr_code == NO_LIMITS {
                    self.print_esc(1278);
                } else {
                    self.print_esc(1535);
                };
            }
            MATH_STYLE => {
                self.print_style(chr_code);
            }
            ABOVE => {
                match chr_code {
                    OVER_CODE => {
                        self.print_esc(1554);
                    }
                    ATOP_CODE => {
                        self.print_esc(1555);
                    }
                    3 => {
                        self.print_esc(1556);
                    }
                    4 => {
                        self.print_esc(1557);
                    }
                    5 => {
                        self.print_esc(1558);
                    }
                    _ => {
                        self.print_esc(1553);
                    }
                };
            }
            LEFT_RIGHT => {
                if chr_code == LEFT_NOAD {
                    self.print_esc(1274);
                } else if chr_code == 1 {
                    self.print_esc(1276);
                } else {
                    self.print_esc(1275);
                };
            }
            PREFIX => {
                if chr_code == 1 {
                    self.print_esc(1578);
                } else if chr_code == 2 {
                    self.print_esc(1579);
                } else if chr_code == 8 {
                    self.print_esc(1592);
                } else {
                    self.print_esc(1580);
                };
            }
            DEF => {
                if chr_code == 0 {
                    self.print_esc(1581);
                } else if chr_code == 1 {
                    self.print_esc(1582);
                } else if chr_code == 2 {
                    self.print_esc(1583);
                } else {
                    self.print_esc(1584);
                };
            }
            LET => {
                if chr_code != NORMAL {
                    self.print_esc(1602);
                } else {
                    self.print_esc(1601);
                };
            }
            SHORTHAND_DEF => {
                match chr_code {
                    CHAR_DEF_CODE => {
                        self.print_esc(1603);
                    }
                    MATH_CHAR_DEF_CODE => {
                        self.print_esc(1604);
                    }
                    COUNT_DEF_CODE => {
                        self.print_esc(1605);
                    }
                    DIMEN_DEF_CODE => {
                        self.print_esc(1606);
                    }
                    SKIP_DEF_CODE => {
                        self.print_esc(1607);
                    }
                    MU_SKIP_DEF_CODE => {
                        self.print_esc(1608);
                    }
                    _ => {
                        self.print_esc(1609);
                    }
                };
            }
            CHAR_GIVEN => {
                self.print_esc(581);
                self.print_hex(chr_code);
            }
            MATH_GIVEN => {
                self.print_esc(594);
                self.print_hex(chr_code);
            }
            DEF_CODE => {
                if chr_code == CAT_CODE_BASE {
                    self.print_esc(430);
                } else if chr_code == MATH_CODE_BASE {
                    self.print_esc(434);
                } else if chr_code == LC_CODE_BASE {
                    self.print_esc(431);
                } else if chr_code == UC_CODE_BASE {
                    self.print_esc(432);
                } else if chr_code == SF_CODE_BASE {
                    self.print_esc(433);
                } else {
                    self.print_esc(530);
                };
            }
            DEF_FAMILY => {
                self.print_size(chr_code - MATH_FONT_BASE);
            }
            HYPH_DATA => {
                if chr_code == 1 {
                    self.print_esc(1356);
                } else {
                    self.print_esc(1344);
                };
            }
            ASSIGN_FONT_INT => {
                match chr_code {
                    0 => {
                        self.print_esc(1627);
                    }
                    1 => {
                        self.print_esc(1628);
                    }
                    2 => {
                        self.print_esc(1629);
                    }
                    3 => {
                        self.print_esc(1630);
                    }
                    4 => {
                        self.print_esc(1631);
                    }
                    5 => {
                        self.print_esc(1632);
                    }
                    7 => {
                        self.print_esc(1633);
                    }
                    8 => {
                        self.print_esc(1634);
                    }
                    9 => {
                        self.print_esc(1635);
                    }
                    10 => {
                        self.print_esc(1636);
                    }
                    11 => {
                        self.print_esc(1637);
                    }
                    6 => {
                        self.print_esc(1638);
                    }
                    _ => {}
                };
            }
            SET_FONT => {
                self.print(1645);
                self.slow_print(self.font_name[chr_code as usize]);
                if self.font_size[chr_code as usize]
                    != self.font_dsize[chr_code as usize]
                {
                    self.print(884);
                    self.print_scaled(self.font_size[chr_code as usize]);
                    self.print(314);
                }
            }
            SET_INTERACTION => {
                match chr_code {
                    BATCH_MODE => {
                        self.print_esc(276);
                    }
                    NONSTOP_MODE => {
                        self.print_esc(277);
                    }
                    SCROLL_MODE => {
                        self.print_esc(278);
                    }
                    _ => {
                        self.print_esc(1646);
                    }
                };
            }
            IN_STREAM => {
                if chr_code == 0 {
                    self.print_esc(1648);
                } else {
                    self.print_esc(1647);
                };
            }
            MESSAGE => {
                if chr_code == 0 {
                    self.print_esc(1649);
                } else {
                    self.print_esc(1650);
                };
            }
            CASE_SHIFT => {
                if chr_code == LC_CODE_BASE {
                    self.print_esc(1656);
                } else {
                    self.print_esc(1657);
                };
            }
            XRAY => {
                match chr_code {
                    SHOW_BOX_CODE => {
                        self.print_esc(1659);
                    }
                    SHOW_THE_CODE => {
                        self.print_esc(1660);
                    }
                    SHOW_LISTS_CODE => {
                        self.print_esc(1661);
                    }
                    SHOW_GROUPS => {
                        self.print_esc(1986);
                    }
                    SHOW_TOKENS => {
                        self.print_esc(1988);
                    }
                    SHOW_IFS => {
                        self.print_esc(1991);
                    }
                    _ => {
                        self.print_esc(1658);
                    }
                };
            }
            UNDEFINED_CS => {
                self.print(1668);
            }
            CALL | LONG_CALL | OUTER_CALL | LONG_OUTER_CALL => {
                n = cmd - CALL;
                if self.info(self.link(chr_code)) == PROTECTED_TOKEN {
                    n += 4;
                }
                if odd(n / 4) {
                    self.print_esc(1592);
                }
                if odd(n) {
                    self.print_esc(1578);
                }
                if odd(n / 2) {
                    self.print_esc(1579);
                }
                if n > 0 {
                    self.print_char(32);
                }
                self.print(1669);
            }
            END_TEMPLATE => {
                self.print_esc(1670);
            }
            EXTENSION => {
                match chr_code {
                    OPEN_NODE => {
                        self.print_esc(1705);
                    }
                    WRITE_NODE => {
                        self.print_esc(670);
                    }
                    CLOSE_NODE => {
                        self.print_esc(1706);
                    }
                    SPECIAL_NODE => {
                        self.print_esc(1707);
                    }
                    IMMEDIATE_CODE => {
                        self.print_esc(1708);
                    }
                    SET_LANGUAGE_CODE => {
                        self.print_esc(1709);
                    }
                    15 => {
                        self.print_esc(1720);
                    }
                    25 => {
                        self.print_esc(1733);
                    }
                    19 => {
                        self.print_esc(1724);
                    }
                    17 => {
                        self.print_esc(1722);
                    }
                    22 => {
                        self.print_esc(1727);
                    }
                    27 => {
                        self.print_esc(1736);
                    }
                    34 => {
                        self.print_esc(1743);
                    }
                    28 => {
                        self.print_esc(1735);
                    }
                    24 => {
                        self.print_esc(1732);
                    }
                    7 => {
                        self.print_esc(1710);
                    }
                    40 => {
                        self.print_esc(1121);
                    }
                    41 => {
                        self.print_esc(1711);
                    }
                    42 => {
                        self.print_esc(1712);
                    }
                    43 => {
                        self.print_esc(1713);
                    }
                    29 => {
                        self.print_esc(1737);
                    }
                    30 => {
                        self.print_esc(1738);
                    }
                    26 => {
                        self.print_esc(1734);
                    }
                    9 => {
                        self.print_esc(1714);
                    }
                    18 => {
                        self.print_esc(1723);
                    }
                    10 => {
                        self.print_esc(1715);
                    }
                    12 => {
                        self.print_esc(1717);
                    }
                    14 => {
                        self.print_esc(1719);
                    }
                    23 => {
                        self.print_esc(1728);
                    }
                    36 => {
                        self.print_esc(1729);
                    }
                    38 => {
                        self.print_esc(1731);
                    }
                    37 => {
                        self.print_esc(1730);
                    }
                    16 => {
                        self.print_esc(1721);
                    }
                    21 => {
                        self.print_esc(1726);
                    }
                    20 => {
                        self.print_esc(1725);
                    }
                    31 => {
                        self.print_esc(1739);
                    }
                    32 => {
                        self.print_esc(1740);
                    }
                    11 => {
                        self.print_esc(1716);
                    }
                    13 => {
                        self.print_esc(1718);
                    }
                    33 => {
                        self.print_esc(1741);
                    }
                    35 => {
                        self.print_esc(1742);
                    }
                    44 => {
                        self.print_esc(1745);
                    }
                    39 => {
                        self.print_esc(1744);
                    }
                    45 => {
                        self.print_esc(1746);
                    }
                    46 => {
                        self.print_esc(1747);
                    }
                    47 => {
                        self.print_esc(1748);
                    }
                    48 => {
                        self.print_esc(1749);
                    }
                    49 => {
                        self.print_esc(1750);
                    }
                    50 => {
                        self.print_esc(1751);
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
        let mut p: i32 = 0;
        self.begin_diagnostic();
        self.print_nl(123);
        if self.mode() != self.shown_mode {
            self.print_mode(self.mode());
            self.print(642);
            self.shown_mode = self.mode();
        }
        self.print_cmd_chr(self.cur_cmd, self.cur_chr);
        if self.tracing_ifs() > 0 {
            if self.cur_cmd >= IF_TEST {
                if self.cur_cmd <= FI_OR_ELSE {
                    self.print(642);
                    if self.cur_cmd == FI_OR_ELSE {
                        self.print_cmd_chr(IF_TEST, self.cur_if);
                        self.print_char(32);
                        n = 0;
                        l = self.if_line;
                    } else {
                        n = 1;
                        l = self.line;
                    };
                    p = self.cond_ptr;
                    while p != 0 {
                        n += 1;
                        p = self.link(p);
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
