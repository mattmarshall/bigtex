//! Part 26: Basic scanning subroutines
//!
//! # §405
//!
//! Let’s turn now to some procedures that TeX calls upon frequently to digest
//! certain kinds of patterns in the input. Most of these are quite simple;
//! some are quite elaborate. Almost all of the routines call `get_x_token`,
//! which can cause them to be invoked recursively.
//!
//! # §412
//!
//! The next routine ‘`scan_something_internal`’ is used to fetch internal
//! numeric quantities like ‘`\hsize`’, and also to handle the ‘`\the`’
//! when expanding constructions like ‘`\the\toks0`’ and
//! ‘`\the\baselineskip`’. Soon we will be considering the `scan_int`
//! procedure, which calls `scan_something_internal`; on the other hand,
//! `scan_something_internal` also calls `scan_int`, for constructions like
//! ‘`` \catcode`\$ ``’ or ‘`\fontdimen` `3` `\ff`’. So we
//! have to declare `scan_int` as a `forward` procedure. A few other
//! procedures are also declared at this point.
//!
//! # §413
//!
//! TeX doesn’t know exactly what to expect when `scan_something_internal`
//! begins.  For example, an integer or dimension or glue value could occur
//! immediately after ‘`\hskip`’; and one can even say `\the` with
//! respect to token lists in constructions like
//! ‘`\xdef\o{\the\output}`’.  On the other hand, only integers are
//! allowed after a construction like ‘`\count`’. To handle the various
//! possibilities, `scan_something_internal` has a `level` parameter, which
//! tells the “highest” kind of quantity that `scan_something_internal` is
//! allowed to produce. Six levels are distinguished, namely `int_val`,
//! `dimen_val`, `glue_val`, `mu_val`, `ident_val`, and `tok_val`.
//!
//! The output of `scan_something_internal` (and of the other routines
//! `scan_int`, `scan_dimen`, and `scan_glue` below) is put into the global
//! variable `cur_val`, and its level is put into `cur_val_level`. The highest
//! values of `cur_val_level` are special: `mu_val` is used only when
//! `cur_val` points to something in a “muskip” register, or to one of the
//! three parameters `\thinmuskip`, `\medmuskip`, `\thickmuskip`;
//! `ident_val` is used only when `cur_val` points to a font identifier;
//! `tok_val` is used only when `cur_val` points to `null` or to the reference
//! count of a token list. The last two cases are allowed only when
//! `scan_something_internal` is called with `level=tok_val`.
//!
//! If the output is glue, `cur_val` will point to a glue specification, and
//! the reference count of that glue will have been updated to reflect this
//! reference; if the output is a nonempty token list, `cur_val` will point to
//! its reference count, but in this case the count will not have been updated.
//! Otherwise `cur_val` will contain the integer or scaled value in question.
//!
//! # §414
//!
//! The hash table is initialized with ‘`\count`’, ‘`\dimen`’, ‘`\skip`’,
//! and ‘`\muskip`’ all having `register` as their command code; they are
//! distinguished by the `chr_code`, which is either `int_val`, `dimen_val`,
//! `glue_val`, or `mu_val`.
//!
//! # §419
//!
//! Users refer to ‘`\the\spacefactor`’ only in horizontal
//! mode, and to ‘`\the\prevdepth`’ only in vertical mode; so we put the
//! associated mode in the modifier part of the `set_aux` command.
//! The `set_page_int` command has modifier 0 or 1, for ‘`\deadcycles`’ and
//! ‘`\insertpenalties`’, respectively. The `set_box_dimen` command is
//! modified by either `width_offset`, `height_offset`, or `depth_offset`.
//! And the `last_item` command is modified by either `int_val`, `dimen_val`,
//! `glue_val`, `input_line_no_code`, or `badness_code`.
//!
//! # §424
//!
//! Inside an `\output` routine, a user may wish to look at the page totals
//! that were present at the moment when output was triggered.
//!
//! # §427
//!
//! Here is where `\lastpenalty`, `\lastkern`, and `\lastskip` are
//! implemented. The reference count for `\lastskip` will be updated later.
//!
//! We also handle `\inputlineno` and `\badness` here, because they are
//! legal in similar contexts.
//!
//! # §432
//!
//! When a `glue_val` changes to a `dimen_val`, we use the width component
//! of the glue; there is no need to decrease the reference count, since it
//! has not yet been increased.  When a `dimen_val` changes to an `int_val`,
//! we use scaled points so that the value doesn’t actually change. And when a
//! `mu_val` changes to a `glue_val`, the value doesn’t change either.
//!
//! # §433
//!
//! If `cur_val` points to a glue specification at this point, the reference
//! count for the glue does not yet include the reference by `cur_val`.
//! If `negative` is `true`, `cur_val_level` is known to be `<=mu_val`.
//!
//! # §435
//!
//! Our next goal is to write the `scan_int` procedure, which scans anything that
//! TeX treats as an integer. But first we might as well look at some simple
//! applications of `scan_int` that have already been made inside of
//! `scan_something_internal`.
//!
//! # §441
//!
//! An integer number can be preceded by any number of spaces and ‘`+`’ or
//! ‘`-`’ signs. Then comes either a decimal constant (i.e., radix 10), an
//! octal constant (i.e., radix 8, preceded by `'`), a hexadecimal constant
//! (radix 16, preceded by `"`), an alphabetic constant (preceded by `` ` ``), or
//! an internal variable. After scanning is complete,
//! `cur_val` will contain the answer, which must be at most
//! `2^31-1=2147483647` in absolute value. The value of `radix` is set to
//! 10, 8, or 16 in the cases of decimal, octal, or hexadecimal constants,
//! otherwise `radix` is set to zero. An optional space follows a constant.
//!
//! # §442
//!
//! We initialize the following global variables just in case `expand`
//! comes into action before any of the basic scanning routines has assigned
//! them a value.
//!
//! # §445
//!
//! A space is ignored after an alphabetic character constant, so that
//! such constants behave like numeric ones.
//!
//! # §450
//!
//! The `scan_dimen` routine is similar to `scan_int`, but it sets `cur_val` to
//! a `scaled` value, i.e., an integral number of sp. One of its main tasks
//! is therefore to interpret the abbreviations for various kinds of units and
//! to convert measurements to scaled points.
//!
//! There are three parameters: `mu` is `true` if the finite units must be
//! ‘`mu`’, while `mu` is `false` if ‘`mu`’ units are disallowed;
//! `inf` is `true` if the infinite units ‘`fil`’, ‘`fill`’, ‘`filll`’
//! are permitted; and `shortcut` is `true` if `cur_val` already contains
//! an integer and only the units need to be considered.
//!
//! The order of infinity that was found in the case of infinite glue is returned
//! in the global variable `cur_order`.
//!
//! # §454
//!
//! The following code is executed when `scan_something_internal` was
//! called asking for `mu_val`, when we really wanted a “mudimen” instead
//! of “muglue.”
//!
//! # §455
//!
//! When the following code is executed, we have `cur_tok=point_token`, but this
//! token has been backed up using `back_input`; we must first discard it.
//!
//! It turns out that a decimal point all by itself is equivalent to ‘`0.0`’.
//! Let’s hope people don’t use that fact.
//!
//! # §456
//!
//! Now comes the harder part: At this point in the program, `cur_val` is a
//! nonnegative integer and `f/2^16` is a nonnegative fraction less than 1;
//! we want to multiply the sum of these two quantities by the appropriate
//! factor, based on the specified units, in order to produce a `scaled`
//! result, and we want to do the calculation with fixed point arithmetic that
//! does not overflow.
//!
//! # §457
//!
//! A specification like ‘`filllll`’ or ‘`fill L L L`’ will lead to two
//! error messages (one for each additional keyword `"l"`).
//!
//! # §461
//!
//! The necessary conversion factors can all be specified exactly as
//! fractions whose numerator and denominator sum to 32768 or less.
//! According to the definitions here, `2660 dd≈1000.33297 mm`;
//! this agrees well with the value `1000.333 mm` cited by Bosshard
//! in *Technische Grundlagen zur Satzherstellung* (Bern, 1980).
use super::*;
/// Reverse apostrophe, precedes alpha constants.
///
/// §441
pub const ALPHA_TOKEN: i32 = 3168;
/// The smallest special hex digit.
///
/// §448
pub const A_TOKEN: i32 = 2881;
/// Code for `\badness`.
///
/// §419
pub const BADNESS_CODE: i32 = 4;
/// Decimal point, Eurostyle.
///
/// §441
pub const CONTINENTAL_POINT_TOKEN: i32 = 3116;
/// 0.4 pt.
///
/// §466
pub const DEFAULT_RULE: i32 = 26214;
/// Dimension values.
///
/// §413
pub const DIMEN_VAL: i32 = 1;
/// Glue specifications.
///
/// §413
pub const GLUE_VAL: i32 = 2;
/// Double quote, indicates a hex constant.
///
/// §441
pub const HEX_TOKEN: i32 = 3106;
/// Font identifier.
///
/// §413
pub const IDENT_VAL: i32 = 4;
/// Code for `\inputlineno`.
///
/// §419
pub const INPUT_LINE_NO_CODE: i32 = 3;
/// Integer values.
///
/// §413
pub const INT_VAL: i32 = 0;
/// Math glue specifications.
///
/// §413
pub const MU_VAL: i32 = 3;
/// Apostrophe, indicates an octal constant.
///
/// §441
pub const OCTAL_TOKEN: i32 = 3111;
/// Special hex digit of type `other_char`.
///
/// §448
pub const OTHER_A_TOKEN: i32 = 3137;
/// Decimal point.
///
/// §441
pub const POINT_TOKEN: i32 = 3118;
/// Token lists.
///
/// §413
pub const TOK_VAL: i32 = 5;
/// Zero, the smallest digit.
///
/// §448
pub const ZERO_TOKEN: i32 = 3120;
impl Tex {
    /// Reads a mandatory `left_brace`.
    ///
    /// The `scan_left_brace` routine is called when a left brace is supposed to be
    /// the next non-blank token. (The term “left brace” means, more precisely,
    /// a character whose catcode is `left_brace`.) TeX allows `\relax` to
    /// appear before the `left_brace`.
    ///
    /// §406
    pub fn scan_left_brace(&mut self) {
        loop {
            self.get_x_token();
            if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                break;
            }
        };
        if self.cur_cmd != LEFT_BRACE {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(656);
            self.help_ptr = 4;
            self.help_line[3] = 657;
            self.help_line[2] = 658;
            self.help_line[1] = 659;
            self.help_line[0] = 660;
            self.back_error();
            self.cur_tok = 379;
            self.cur_cmd = LEFT_BRACE;
            self.cur_chr = 123;
            self.align_state += 1;
        }
    }
    /// The `scan_optional_equals` routine looks for an optional ‘`=`’ sign preceded
    /// by optional spaces; ‘`\relax`’ is not ignored here.
    ///
    /// §408
    pub fn scan_optional_equals(&mut self) {
        loop {
            self.get_x_token();
            if self.cur_cmd != SPACER {
                break;
            }
        };
        if self.cur_tok != 3133 {
            self.back_input();
        }
    }
    /// Look for a given string.
    ///
    /// In case you are getting bored, here is a slightly less trivial routine:
    /// Given a string of lowercase letters, like ‘`pt`’ or ‘`plus`’ or
    /// ‘`width`’, the `scan_keyword` routine checks to see whether the next
    /// tokens of input match this string. The match must be exact, except that
    /// uppercase letters will match their lowercase counterparts; uppercase
    /// equivalents are determined by subtracting `"a"-"A"`, rather than using the
    /// `uc_code` table, since TeX uses this routine only for its own limited
    /// set of keywords.
    ///
    /// If a match is found, the characters are effectively removed from the input
    /// and `true` is returned. Otherwise `false` is returned, and the input
    /// is left essentially unchanged (except for the fact that some macros
    /// may have been expanded, etc.).
    ///
    /// §410
    pub fn scan_keyword(&mut self, mut s: i32) -> bool {
        let mut ret: bool = false;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut k: i32 = 0;
        p = 4999986;
        self.set_link(p, 0);
        k = self.str_start[s as usize];
        while k < self.str_start[(s + 1) as usize] {
            self.get_x_token();
            if self.cur_cs == 0
                && (self.cur_chr == self.str_pool[k as usize] as i32
                    || self.cur_chr == self.str_pool[k as usize] as i32 - 32)
            {
                q = self.get_avail();
                self.set_link(p, q);
                self.set_info(q, self.cur_tok);
                p = q;
                k += 1;
            } else if self.cur_cmd != SPACER || p != 4999986 {
                self.back_input();
                if p != 4999986 {
                    self.begin_token_list(self.link(4999986), BACKED_UP);
                }
                ret = false;
                return ret;
            }
        }
        self.flush_list(self.link(4999986));
        ret = true;
        ret
    }
    /// Here is a procedure that sounds an alarm when mu and non-mu units
    /// are being switched.
    ///
    /// §411
    pub fn mu_error(&mut self) {
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(262);
        self.print(661);
        self.help_ptr = 1;
        self.help_line[0] = 662;
        self.error();
    }
    /// §436
    pub fn scan_eight_bit_int(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 255 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(686);
            self.help_ptr = 2;
            self.help_line[1] = 687;
            self.help_line[0] = 688;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// §437
    pub fn scan_char_num(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 255 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(689);
            self.help_ptr = 2;
            self.help_line[1] = 690;
            self.help_line[0] = 688;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// While we’re at it, we might as well deal with similar routines that
    /// will be needed later.
    ///
    /// §438
    pub fn scan_four_bit_int(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 15 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(691);
            self.help_ptr = 2;
            self.help_line[1] = 692;
            self.help_line[0] = 688;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// §439
    pub fn scan_fifteen_bit_int(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 32767 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(693);
            self.help_ptr = 2;
            self.help_line[1] = 694;
            self.help_line[0] = 688;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// §440
    pub fn scan_twenty_seven_bit_int(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 134217727 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(695);
            self.help_ptr = 2;
            self.help_line[1] = 696;
            self.help_line[0] = 688;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// Fetch an internal parameter.
    ///
    /// OK, we’re ready for `scan_something_internal` itself. A second parameter,
    /// `negative`, is set `true` if the value that is found should be negated.
    /// It is assumed that `cur_cmd` and `cur_chr` represent the first token of
    /// the internal quantity to be scanned; an error will be signalled if
    /// `cur_cmd<min_internal` or `cur_cmd>max_internal`.
    ///
    /// §416
    pub fn scan_something_internal(&mut self, mut level: i32, mut negative: bool) {
        let mut m: i32 = 0;
        let mut p: i32 = 0;
        m = self.cur_chr;
        match self.cur_cmd {
            DEF_CODE => {
                self.scan_char_num();
                if m == MATH_CODE_BASE {
                    self.cur_val = self.math_code(self.cur_val);
                    self.cur_val_level = INT_VAL;
                } else if m < MATH_CODE_BASE {
                    self.cur_val = self.equiv(m + self.cur_val);
                    self.cur_val_level = INT_VAL;
                } else {
                    self.cur_val = self.eqtb[(m + self.cur_val - 1) as usize].int();
                    self.cur_val_level = INT_VAL;
                };
            }
            TOKS_REGISTER | ASSIGN_TOKS | DEF_FAMILY | SET_FONT | DEF_FONT => {
                if level != TOK_VAL {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(262);
                    self.print(663);
                    self.help_ptr = 3;
                    self.help_line[2] = 664;
                    self.help_line[1] = 665;
                    self.help_line[0] = 666;
                    self.back_error();
                    self.cur_val = 0;
                    self.cur_val_level = DIMEN_VAL;
                } else if self.cur_cmd <= ASSIGN_TOKS {
                    if self.cur_cmd < ASSIGN_TOKS {
                        self.scan_eight_bit_int();
                        m = TOKS_BASE + self.cur_val;
                    }
                    self.cur_val = self.equiv(m);
                    self.cur_val_level = TOK_VAL;
                } else {
                    self.back_input();
                    self.scan_font_ident();
                    self.cur_val = FONT_ID_BASE + self.cur_val;
                    self.cur_val_level = IDENT_VAL;
                };
            }
            ASSIGN_INT => {
                self.cur_val = self.eqtb[(m - 1) as usize].int();
                self.cur_val_level = INT_VAL;
            }
            ASSIGN_DIMEN => {
                self.cur_val = self.eqtb[(m - 1) as usize].int();
                self.cur_val_level = DIMEN_VAL;
            }
            ASSIGN_GLUE => {
                self.cur_val = self.equiv(m);
                self.cur_val_level = GLUE_VAL;
            }
            ASSIGN_MU_GLUE => {
                self.cur_val = self.equiv(m);
                self.cur_val_level = MU_VAL;
            }
            SET_AUX => {
                if (self.mode()).abs() != m {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(262);
                    self.print(679);
                    self.print_cmd_chr(SET_AUX, m);
                    self.help_ptr = 4;
                    self.help_line[3] = 680;
                    self.help_line[2] = 681;
                    self.help_line[1] = 682;
                    self.help_line[0] = 683;
                    self.error();
                    if level != TOK_VAL {
                        self.cur_val = 0;
                        self.cur_val_level = DIMEN_VAL;
                    } else {
                        self.cur_val = 0;
                        self.cur_val_level = INT_VAL;
                    };
                } else if m == VMODE {
                    self.cur_val = self.prev_depth();
                    self.cur_val_level = DIMEN_VAL;
                } else {
                    self.cur_val = self.space_factor();
                    self.cur_val_level = INT_VAL;
                };
            }
            SET_PREV_GRAF => {
                if self.mode() == 0 {
                    self.cur_val = 0;
                    self.cur_val_level = INT_VAL;
                } else {
                    self.nest[self.nest_ptr as usize] = self.cur_list;
                    p = self.nest_ptr;
                    while (self.nest[p as usize].mode_field).abs() != VMODE {
                        p -= 1;
                    }
                    self.cur_val = self.nest[p as usize].pg_field;
                    self.cur_val_level = INT_VAL;
                };
            }
            SET_PAGE_INT => {
                if m == 0 {
                    self.cur_val = self.dead_cycles;
                } else {
                    self.cur_val = self.insert_penalties;
                };
                self.cur_val_level = INT_VAL;
            }
            SET_PAGE_DIMEN => {
                if self.page_contents == EMPTY && !self.output_active {
                    if m == 0 {
                        self.cur_val = 1073741823;
                    } else {
                        self.cur_val = 0;
                    };
                } else {
                    self.cur_val = self.page_so_far[m as usize];
                };
                self.cur_val_level = DIMEN_VAL;
            }
            SET_SHAPE => {
                if self.par_shape_ptr() == 0 {
                    self.cur_val = 0;
                } else {
                    self.cur_val = self.info(self.par_shape_ptr());
                };
                self.cur_val_level = INT_VAL;
            }
            SET_BOX_DIMEN => {
                self.scan_eight_bit_int();
                if self.box_(self.cur_val) == 0 {
                    self.cur_val = 0;
                } else {
                    self.cur_val = self
                        .mem[(self.box_(self.cur_val) + m) as usize]
                        .int();
                };
                self.cur_val_level = DIMEN_VAL;
            }
            CHAR_GIVEN | MATH_GIVEN => {
                self.cur_val = self.cur_chr;
                self.cur_val_level = INT_VAL;
            }
            ASSIGN_FONT_DIMEN => {
                self.find_font_dimen(false);
                self.font_info[self.fmem_ptr as usize].set_int(0);
                self.cur_val = self.font_info[self.cur_val as usize].int();
                self.cur_val_level = DIMEN_VAL;
            }
            ASSIGN_FONT_INT => {
                self.scan_font_ident();
                if m == 0 {
                    self.cur_val = self.hyphen_char[self.cur_val as usize];
                    self.cur_val_level = INT_VAL;
                } else {
                    self.cur_val = self.skew_char[self.cur_val as usize];
                    self.cur_val_level = INT_VAL;
                };
            }
            REGISTER => {
                self.scan_eight_bit_int();
                match m {
                    INT_VAL => {
                        self.cur_val = self.count(self.cur_val);
                    }
                    DIMEN_VAL => {
                        self.cur_val = self.dimen(self.cur_val);
                    }
                    GLUE_VAL => {
                        self.cur_val = self.skip(self.cur_val);
                    }
                    MU_VAL => {
                        self.cur_val = self.mu_skip(self.cur_val);
                    }
                    _ => {}
                };
                self.cur_val_level = m;
            }
            LAST_ITEM => {
                if self.cur_chr > GLUE_VAL {
                    if self.cur_chr == INPUT_LINE_NO_CODE {
                        self.cur_val = self.line;
                    } else {
                        self.cur_val = self.last_badness;
                    };
                    self.cur_val_level = INT_VAL;
                } else {
                    if self.cur_chr == GLUE_VAL {
                        self.cur_val = MEM_BOT;
                    } else {
                        self.cur_val = 0;
                    };
                    self.cur_val_level = self.cur_chr;
                    if !self.is_char_node(self.tail()) && self.mode() != 0 {
                        match self.cur_chr {
                            INT_VAL => {
                                if self.type_(self.tail()) == PENALTY_NODE {
                                    self.cur_val = self.penalty(self.tail());
                                }
                            }
                            DIMEN_VAL => {
                                if self.type_(self.tail()) == KERN_NODE {
                                    self.cur_val = self.width(self.tail());
                                }
                            }
                            GLUE_VAL => {
                                if self.type_(self.tail()) == GLUE_NODE {
                                    self.cur_val = self.llink(self.tail());
                                    if self.subtype(self.tail()) == MU_GLUE {
                                        self.cur_val_level = MU_VAL;
                                    }
                                }
                            }
                            _ => {}
                        };
                    } else if self.mode() == VMODE && self.tail() == self.head() {
                        match self.cur_chr {
                            INT_VAL => {
                                self.cur_val = self.last_penalty;
                            }
                            DIMEN_VAL => {
                                self.cur_val = self.last_kern;
                            }
                            GLUE_VAL => {
                                if self.last_glue != 268435455 {
                                    self.cur_val = self.last_glue;
                                }
                            }
                            _ => {}
                        };
                    }
                };
            }
            _ => {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(262);
                self.print(684);
                self.print_cmd_chr(self.cur_cmd, self.cur_chr);
                self.print(685);
                self.print_esc(536);
                self.help_ptr = 1;
                self.help_line[0] = 683;
                self.error();
                if level != TOK_VAL {
                    self.cur_val = 0;
                    self.cur_val_level = DIMEN_VAL;
                } else {
                    self.cur_val = 0;
                    self.cur_val_level = INT_VAL;
                };
            }
        };
        while self.cur_val_level > level {
            if self.cur_val_level == GLUE_VAL {
                self.cur_val = self.width(self.cur_val);
            } else if self.cur_val_level == MU_VAL {
                self.mu_error();
            }
            self.cur_val_level -= 1;
        }
        if negative {
            if self.cur_val_level >= GLUE_VAL {
                self.cur_val = self.new_spec(self.cur_val);
                self.set_width(self.cur_val, -self.width(self.cur_val));
                self.set_stretch(self.cur_val, -self.stretch(self.cur_val));
                self.set_shrink(self.cur_val, -self.shrink(self.cur_val));
            } else {
                self.cur_val = -self.cur_val;
            };
        } else if self.cur_val_level >= GLUE_VAL && self.cur_val_level <= MU_VAL {
            self.set_glue_ref_count(
                self.cur_val,
                self.glue_ref_count(self.cur_val) + 1,
            );
        }
    }
    /// Sets `cur_val` to an integer.
    ///
    /// The `scan_int` routine is used also to scan the integer part of a
    /// fraction; for example, the ‘`3`’ in ‘`3.14159`’ will be found by
    /// `scan_int`. The `scan_dimen` routine assumes that `cur_tok=point_token`
    /// after the integer part of such a fraction has been scanned by `scan_int`,
    /// and that the decimal point has been backed up to be scanned again.
    ///
    /// §443
    pub fn scan_int(&mut self) {
        let mut negative: bool = false;
        let mut m: i32 = 0;
        let mut d: i32 = 0;
        let mut vacuous: bool = false;
        let mut ok_so_far: bool = false;
        self.radix = 0;
        ok_so_far = true;
        negative = false;
        loop {
            loop {
                self.get_x_token();
                if self.cur_cmd != SPACER {
                    break;
                }
            };
            if self.cur_tok == 3117 {
                negative = !negative;
                self.cur_tok = 3115;
            }
            if self.cur_tok != 3115 {
                break;
            }
        };
        if self.cur_tok == ALPHA_TOKEN {
            self.get_token();
            if self.cur_tok < 4095 {
                self.cur_val = self.cur_chr;
                if self.cur_cmd <= RIGHT_BRACE {
                    if self.cur_cmd == RIGHT_BRACE {
                        self.align_state += 1;
                    } else {
                        self.align_state -= 1;
                    };
                }
            } else if self.cur_tok < 4352 {
                self.cur_val = self.cur_tok - 4096;
            } else {
                self.cur_val = self.cur_tok - 4352;
            };
            if self.cur_val > 255 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(262);
                self.print(697);
                self.help_ptr = 2;
                self.help_line[1] = 698;
                self.help_line[0] = 699;
                self.cur_val = 48;
                self.back_error();
            } else {
                self.get_x_token();
                if self.cur_cmd != SPACER {
                    self.back_input();
                }
            };
        } else if self.cur_cmd >= MIN_INTERNAL && self.cur_cmd <= MAX_INTERNAL {
            self.scan_something_internal(INT_VAL, false);
        } else {
            self.radix = 10;
            m = 214748364;
            if self.cur_tok == OCTAL_TOKEN {
                self.radix = 8;
                m = 268435456;
                self.get_x_token();
            } else if self.cur_tok == HEX_TOKEN {
                self.radix = 16;
                m = 134217728;
                self.get_x_token();
            }
            vacuous = true;
            self.cur_val = 0;
            'l30: loop {
                if self.cur_tok < ZERO_TOKEN + self.radix
                    && self.cur_tok >= ZERO_TOKEN && self.cur_tok <= 3129
                {
                    d = self.cur_tok - ZERO_TOKEN;
                } else if self.radix == 16 {
                    if self.cur_tok <= 2886 && self.cur_tok >= A_TOKEN {
                        d = self.cur_tok - 2871;
                    } else if self.cur_tok <= 3142 && self.cur_tok >= OTHER_A_TOKEN {
                        d = self.cur_tok - 3127;
                    } else {
                        break 'l30;
                    };
                } else {
                    break 'l30;
                };
                vacuous = false;
                if self.cur_val >= m
                    && (self.cur_val > m || d > 7 || self.radix != 10)
                {
                    if ok_so_far {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(262);
                        self.print(700);
                        self.help_ptr = 2;
                        self.help_line[1] = 701;
                        self.help_line[0] = 702;
                        self.error();
                        self.cur_val = 2147483647;
                        ok_so_far = false;
                    }
                } else {
                    self.cur_val = self.cur_val * self.radix + d;
                };
                self.get_x_token();
            };
            if vacuous {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(262);
                self.print(663);
                self.help_ptr = 3;
                self.help_line[2] = 664;
                self.help_line[1] = 665;
                self.help_line[0] = 666;
                self.back_error();
            } else if self.cur_cmd != SPACER {
                self.back_input();
            }
        };
        if negative {
            self.cur_val = -self.cur_val;
        }
    }
    /// Sets `cur_val` to a dimension.
    ///
    /// Constructions like ‘`-'77 pt`’ are legal dimensions, so `scan_dimen`
    /// may begin with `scan_int`. This explains why it is convenient to use
    /// `scan_int` also for the integer part of a decimal fraction.
    ///
    /// Several branches of `scan_dimen` work with `cur_val` as an integer and
    /// with an auxiliary fraction `f`, so that the actual quantity of interest is
    /// `cur_val+f/2^16`. At the end of the routine, this “unpacked”
    /// representation is put into the single word `cur_val`, which suddenly
    /// switches significance from `integer` to `scaled`.
    ///
    /// §451
    pub fn scan_dimen(&mut self, mut mu: bool, mut inf: bool, mut shortcut: bool) {
        let mut negative: bool = false;
        let mut f: i32 = 0;
        let mut num: i32 = 0;
        let mut denom: i32 = 0;
        let mut k: i32 = 0;
        let mut kk: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut v: i32 = 0;
        let mut save_cur_val: i32 = 0;
        'l89: {
            'l30: {
                'l88: {
                    'l32: {
                        'l45: {
                            'l40: {
                                f = 0;
                                self.arith_error = false;
                                self.cur_order = NORMAL;
                                negative = false;
                                if !shortcut {
                                    negative = false;
                                    loop {
                                        loop {
                                            self.get_x_token();
                                            if self.cur_cmd != SPACER {
                                                break;
                                            }
                                        };
                                        if self.cur_tok == 3117 {
                                            negative = !negative;
                                            self.cur_tok = 3115;
                                        }
                                        if self.cur_tok != 3115 {
                                            break;
                                        }
                                    };
                                    if self.cur_cmd >= MIN_INTERNAL
                                        && self.cur_cmd <= MAX_INTERNAL
                                    {
                                        if mu {
                                            self.scan_something_internal(MU_VAL, false);
                                            if self.cur_val_level >= GLUE_VAL {
                                                v = self.width(self.cur_val);
                                                self.delete_glue_ref(self.cur_val);
                                                self.cur_val = v;
                                            }
                                            if self.cur_val_level == MU_VAL {
                                                break 'l89;
                                            }
                                            if self.cur_val_level != INT_VAL {
                                                self.mu_error();
                                            }
                                        } else {
                                            self.scan_something_internal(DIMEN_VAL, false);
                                            if self.cur_val_level == DIMEN_VAL {
                                                break 'l89;
                                            }
                                        };
                                    } else {
                                        self.back_input();
                                        if self.cur_tok == CONTINENTAL_POINT_TOKEN {
                                            self.cur_tok = POINT_TOKEN;
                                        }
                                        if self.cur_tok != POINT_TOKEN {
                                            self.scan_int();
                                        } else {
                                            self.radix = 10;
                                            self.cur_val = 0;
                                        };
                                        if self.cur_tok == CONTINENTAL_POINT_TOKEN {
                                            self.cur_tok = POINT_TOKEN;
                                        }
                                        if self.radix == 10 && self.cur_tok == POINT_TOKEN {
                                            k = 0;
                                            p = 0;
                                            self.get_token();
                                            'l31: loop {
                                                self.get_x_token();
                                                if self.cur_tok > 3129 || self.cur_tok < ZERO_TOKEN {
                                                    break 'l31;
                                                }
                                                if k < 17 {
                                                    q = self.get_avail();
                                                    self.set_link(q, p);
                                                    self.set_info(q, self.cur_tok - ZERO_TOKEN);
                                                    p = q;
                                                    k += 1;
                                                }
                                            };
                                            for i3 in (1..=k).rev() {
                                                kk = i3;
                                                self.dig[(kk - 1) as usize] = self.info(p) as u8;
                                                q = p;
                                                p = self.link(p);
                                                self.set_link(q, self.avail);
                                                self.avail = q;
                                                self.dyn_used -= 1;
                                            }
                                            f = self.round_decimals(k);
                                            if self.cur_cmd != SPACER {
                                                self.back_input();
                                            }
                                        }
                                    };
                                }
                                if self.cur_val < 0 {
                                    negative = !negative;
                                    self.cur_val = -self.cur_val;
                                }
                                if inf {
                                    if self.scan_keyword(311) {
                                        self.cur_order = FIL;
                                        while self.scan_keyword(108) {
                                            if self.cur_order == FILLL {
                                                if self.interaction == ERROR_STOP_MODE {}
                                                self.print_nl(262);
                                                self.print(704);
                                                self.print(705);
                                                self.help_ptr = 1;
                                                self.help_line[0] = 706;
                                                self.error();
                                            } else {
                                                self.cur_order += 1;
                                            };
                                        }
                                        break 'l88;
                                    }
                                }
                                save_cur_val = self.cur_val;
                                loop {
                                    self.get_x_token();
                                    if self.cur_cmd != SPACER {
                                        break;
                                    }
                                };
                                if self.cur_cmd < MIN_INTERNAL
                                    || self.cur_cmd > MAX_INTERNAL
                                {
                                    self.back_input();
                                } else {
                                    if mu {
                                        self.scan_something_internal(MU_VAL, false);
                                        if self.cur_val_level >= GLUE_VAL {
                                            v = self.width(self.cur_val);
                                            self.delete_glue_ref(self.cur_val);
                                            self.cur_val = v;
                                        }
                                        if self.cur_val_level != MU_VAL {
                                            self.mu_error();
                                        }
                                    } else {
                                        self.scan_something_internal(DIMEN_VAL, false);
                                    };
                                    v = self.cur_val;
                                    break 'l40;
                                };
                                if mu {
                                    break 'l45;
                                }
                                if self.scan_keyword(707) {
                                    v = self
                                        .font_info[(QUAD_CODE
                                            + self.param_base[self.cur_font() as usize]) as usize]
                                        .int();
                                } else if self.scan_keyword(708) {
                                    v = self
                                        .font_info[(X_HEIGHT_CODE
                                            + self.param_base[self.cur_font() as usize]) as usize]
                                        .int();
                                } else {
                                    break 'l45;
                                };
                                self.get_x_token();
                                if self.cur_cmd != SPACER {
                                    self.back_input();
                                }
                            };
                            self.cur_val = {
                                let t0 = save_cur_val;
                                let t1 = v;
                                let t2 = self.xn_over_d(v, f, 65536);
                                self.mult_and_add(t0, t1, t2, 1073741823)
                            };
                            break 'l89;
                        };
                        if mu {
                            if self.scan_keyword(336) {
                                break 'l88;
                            } else {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(262);
                                self.print(704);
                                self.print(709);
                                self.help_ptr = 4;
                                self.help_line[3] = 710;
                                self.help_line[2] = 711;
                                self.help_line[1] = 712;
                                self.help_line[0] = 713;
                                self.error();
                                break 'l88;
                            };
                        }
                        if self.scan_keyword(703) {
                            self.prepare_mag();
                            if self.mag() != 1000 {
                                self.cur_val = self
                                    .xn_over_d(self.cur_val, 1000, self.mag());
                                f = (1000 * f + 65536 * self.remainder) / self.mag();
                                self.cur_val += f / 65536;
                                f = f % 65536;
                            }
                        }
                        if self.scan_keyword(396) {
                            break 'l88;
                        }
                        if self.scan_keyword(714) {
                            num = 7227;
                            denom = 100;
                        } else if self.scan_keyword(715) {
                            num = 12;
                            denom = 1;
                        } else if self.scan_keyword(716) {
                            num = 7227;
                            denom = 254;
                        } else if self.scan_keyword(717) {
                            num = 7227;
                            denom = 2540;
                        } else if self.scan_keyword(718) {
                            num = 7227;
                            denom = 7200;
                        } else if self.scan_keyword(719) {
                            num = 1238;
                            denom = 1157;
                        } else if self.scan_keyword(720) {
                            num = 14856;
                            denom = 1157;
                        } else if self.scan_keyword(721) {
                            break 'l30;
                        } else {
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(262);
                            self.print(704);
                            self.print(722);
                            self.help_ptr = 6;
                            self.help_line[5] = 723;
                            self.help_line[4] = 724;
                            self.help_line[3] = 725;
                            self.help_line[2] = 711;
                            self.help_line[1] = 712;
                            self.help_line[0] = 713;
                            self.error();
                            break 'l32;
                        };
                        self.cur_val = self.xn_over_d(self.cur_val, num, denom);
                        f = (num * f + 65536 * self.remainder) / denom;
                        self.cur_val += f / 65536;
                        f = f % 65536;
                    };
                };
                if self.cur_val >= 16384 {
                    self.arith_error = true;
                } else {
                    self.cur_val = self.cur_val * 65536 + f;
                };
            };
            self.get_x_token();
            if self.cur_cmd != SPACER {
                self.back_input();
            }
        };
        if self.arith_error || (self.cur_val).abs() >= 1073741824 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(262);
            self.print(726);
            self.help_ptr = 2;
            self.help_line[1] = 727;
            self.help_line[0] = 728;
            self.error();
            self.cur_val = 1073741823;
            self.arith_error = false;
        }
        if negative {
            self.cur_val = -self.cur_val;
        }
    }
    /// Sets `cur_val` to a glue spec pointer.
    ///
    /// The final member of TeX’s value-scanning trio is `scan_glue`, which
    /// makes `cur_val` point to a glue specification. The reference count of that
    /// glue spec will take account of the fact that `cur_val` is pointing to it.
    ///
    /// The `level` parameter should be either `glue_val` or `mu_val`.
    ///
    /// Since `scan_dimen` was so much more complex than `scan_int`, we might expect
    /// `scan_glue` to be even worse. But fortunately, it is very simple, since
    /// most of the work has already been done.
    ///
    /// §464
    pub fn scan_glue(&mut self, mut level: i32) {
        let mut negative: bool = false;
        let mut q: i32 = 0;
        let mut mu: bool = false;
        mu = level == MU_VAL;
        negative = false;
        loop {
            loop {
                self.get_x_token();
                if self.cur_cmd != SPACER {
                    break;
                }
            };
            if self.cur_tok == 3117 {
                negative = !negative;
                self.cur_tok = 3115;
            }
            if self.cur_tok != 3115 {
                break;
            }
        };
        if self.cur_cmd >= MIN_INTERNAL && self.cur_cmd <= MAX_INTERNAL {
            self.scan_something_internal(level, negative);
            if self.cur_val_level >= GLUE_VAL {
                if self.cur_val_level != level {
                    self.mu_error();
                }
                return;
            }
            if self.cur_val_level == INT_VAL {
                self.scan_dimen(mu, false, true);
            } else if level == MU_VAL {
                self.mu_error();
            }
        } else {
            self.back_input();
            self.scan_dimen(mu, false, false);
            if negative {
                self.cur_val = -self.cur_val;
            }
        };
        q = self.new_spec(MEM_BOT);
        self.set_width(q, self.cur_val);
        if self.scan_keyword(729) {
            self.scan_dimen(mu, true, false);
            self.set_stretch(q, self.cur_val);
            self.set_type(q, self.cur_order);
        }
        if self.scan_keyword(730) {
            self.scan_dimen(mu, true, false);
            self.set_shrink(q, self.cur_val);
            self.set_subtype(q, self.cur_order);
        }
        self.cur_val = q;
    }
    /// Here’s a similar procedure that returns a pointer to a rule node. This
    /// routine is called just after TeX has seen `\hrule` or `\vrule`;
    /// therefore `cur_cmd` will be either `hrule` or `vrule`. The idea is to store
    /// the default rule dimensions in the node, then to override them if
    /// ‘`height`’ or ‘`width`’ or ‘`depth`’ specifications are
    /// found (in any order).
    ///
    /// §466
    pub fn scan_rule_spec(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        q = self.new_rule();
        if self.cur_cmd == VRULE {
            self.set_width(q, DEFAULT_RULE);
        } else {
            self.set_height(q, DEFAULT_RULE);
            self.set_depth(q, 0);
        };
        'l21_loop: loop {
            if self.scan_keyword(731) {
                self.scan_dimen(false, false, false);
                self.set_width(q, self.cur_val);
                continue 'l21_loop;
            }
            if self.scan_keyword(732) {
                self.scan_dimen(false, false, false);
                self.set_height(q, self.cur_val);
                continue 'l21_loop;
            }
            if self.scan_keyword(733) {
                self.scan_dimen(false, false, false);
                self.set_depth(q, self.cur_val);
                continue 'l21_loop;
            }
            ret = q;
            break 'l21_loop;
        };
        ret
    }
}
