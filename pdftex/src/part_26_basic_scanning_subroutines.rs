//! Part 26: Basic scanning subroutines
//!
//! # §434
//!
//! Let’s turn now to some procedures that TeX calls upon frequently to digest
//! certain kinds of patterns in the input. Most of these are quite simple;
//! some are quite elaborate. Almost all of the routines call `get_x_token`,
//! which can cause them to be invoked recursively.
//!
//! # §441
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
//! # §442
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
//! # §443
//!
//! The hash table is initialized with ‘`\count`’, ‘`\dimen`’, ‘`\skip`’,
//! and ‘`\muskip`’ all having `register` as their command code; they are
//! distinguished by the `chr_code`, which is either `int_val`, `dimen_val`,
//! `glue_val`, or `mu_val` more than `mem_bot` (dynamic variable-size nodes
//! cannot have these values)
//!
//! # §448
//!
//! Users refer to ‘`\the\spacefactor`’ only in horizontal
//! mode, and to ‘`\the\prevdepth`’ only in vertical mode; so we put the
//! associated mode in the modifier part of the `set_aux` command.
//! The `set_page_int` command has modifier 0 or 1, for ‘`\deadcycles`’ and
//! ‘`\insertpenalties`’, respectively. The `set_box_dimen` command is
//! modified by either `width_offset`, `height_offset`, or `depth_offset`.
//! And the `last_item` command is modified by either `int_val`, `dimen_val`,
//! `glue_val`, `input_line_no_code`, or `badness_code`.
//! pdfTeX adds the codes for its extensions: `pdftex_version_code`, ….
//! e-TeX inserts `last_node_type_code` after `glue_val` and adds
//! the codes for its extensions: `eTeX_version_code`, ….
//!
//! # §453
//!
//! Inside an `\output` routine, a user may wish to look at the page totals
//! that were present at the moment when output was triggered.
//!
//! # §456
//!
//! Here is where `\lastpenalty`, `\lastkern`, `\lastskip`, and
//! `\lastnodetype` are
//! implemented. The reference count for `\lastskip` will be updated later.
//!
//! We also handle `\inputlineno` and `\badness` here, because they are
//! legal in similar contexts.
//!
//! The macro `find_effective_tail_eTeX` sets `tx` to the last non-`\endM`
//! node of the current list.
//!
//! # §461
//!
//! When a `glue_val` changes to a `dimen_val`, we use the width component
//! of the glue; there is no need to decrease the reference count, since it
//! has not yet been increased.  When a `dimen_val` changes to an `int_val`,
//! we use scaled points so that the value doesn’t actually change. And when a
//! `mu_val` changes to a `glue_val`, the value doesn’t change either.
//!
//! # §462
//!
//! If `cur_val` points to a glue specification at this point, the reference
//! count for the glue does not yet include the reference by `cur_val`.
//! If `negative` is `true`, `cur_val_level` is known to be `<=mu_val`.
//!
//! # §464
//!
//! Our next goal is to write the `scan_int` procedure, which scans anything that
//! TeX treats as an integer. But first we might as well look at some simple
//! applications of `scan_int` that have already been made inside of
//! `scan_something_internal`.
//!
//! # §470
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
//! # §471
//!
//! We initialize the following global variables just in case `expand`
//! comes into action before any of the basic scanning routines has assigned
//! them a value.
//!
//! # §474
//!
//! A space is ignored after an alphabetic character constant, so that
//! such constants behave like numeric ones.
//!
//! # §479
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
//! # §483
//!
//! The following code is executed when `scan_something_internal` was
//! called asking for `mu_val`, when we really wanted a “mudimen” instead
//! of “muglue.”
//!
//! # §484
//!
//! When the following code is executed, we have `cur_tok=point_token`, but this
//! token has been backed up using `back_input`; we must first discard it.
//!
//! It turns out that a decimal point all by itself is equivalent to ‘`0.0`’.
//! Let’s hope people don’t use that fact.
//!
//! # §485
//!
//! Now comes the harder part: At this point in the program, `cur_val` is a
//! nonnegative integer and `f/2^16` is a nonnegative fraction less than 1;
//! we want to multiply the sum of these two quantities by the appropriate
//! factor, based on the specified units, in order to produce a `scaled`
//! result, and we want to do the calculation with fixed point arithmetic that
//! does not overflow.
//!
//! # §486
//!
//! A specification like ‘`filllll`’ or ‘`fill L L L`’ will lead to two
//! error messages (one for each additional keyword `"l"`).
//!
//! # §490
//!
//! The necessary conversion factors can all be specified exactly as
//! fractions whose numerator and denominator sum to 32768 or less.
//! According to the definitions here, `2660 dd≈1000.33297 mm`;
//! this agrees well with the value `1000.333 mm` cited by Bosshard
//! in *Technische Grundlagen zur Satzherstellung* (Bern, 1980).
//! The Didot point has been newly standardized in 1978;
//! it’s now exactly `1 nd=0.375 mm`.
//! Conversion uses the equation `0.375=21681/20320/72.27·25.4`.
//! The new Cicero follows the new Didot point; `1 nc=12 nd`.
//! These would lead to the ratios `21681/20320` and `65043/5080`,
//! respectively.
//! The closest approximations supported by the algorithm would be
//! `11183/10481` and `1370/107`.  In order to maintain the
//! relation `1 nc=12 nd`, we pick the ratio `685/642` for
//! `nd`, however.
use super::*;
/// Reverse apostrophe, precedes alpha constants.
///
/// §470
pub const ALPHA_TOKEN: i32 = 3168;
/// The smallest special hex digit.
///
/// §477
pub const A_TOKEN: i32 = 2881;
/// Code for `\badness`.
///
/// §448
pub const BADNESS_CODE: i32 = 5;
/// Decimal point, Eurostyle.
///
/// §470
pub const CONTINENTAL_POINT_TOKEN: i32 = 3116;
/// 0.4 pt.
///
/// §495
pub const DEFAULT_RULE: i32 = 26214;
/// Dimension values.
///
/// §442
pub const DIMEN_VAL: i32 = 1;
/// Code for `\pdfelapsedtime`.
///
/// §448
pub const ELAPSED_TIME_CODE: i32 = 16;
/// First of e-TeX codes for dimensions.
///
/// §448
pub const ETEX_DIM: i32 = 28;
/// First of e-TeX codes for expressions.
///
/// §448
pub const ETEX_EXPR: i32 = 39;
/// First of e-TeX codes for glue.
///
/// §448
pub const ETEX_GLUE: i32 = 37;
/// First of e-TeX codes for muglue.
///
/// §448
pub const ETEX_MU: i32 = 38;
/// Glue specifications.
///
/// §442
pub const GLUE_VAL: i32 = 2;
/// Double quote, indicates a hex constant.
///
/// §470
pub const HEX_TOKEN: i32 = 3106;
/// Font identifier.
///
/// §442
pub const IDENT_VAL: i32 = 4;
/// Code for `\inputlineno`.
///
/// §448
pub const INPUT_LINE_NO_CODE: i32 = 4;
/// Integer values.
///
/// §442
pub const INT_VAL: i32 = 0;
/// Code for `\lastnodetype`.
///
/// §448
pub const LAST_NODE_TYPE_CODE: i32 = 3;
/// Math glue specifications.
///
/// §442
pub const MU_VAL: i32 = 3;
/// Apostrophe, indicates an octal constant.
///
/// §470
pub const OCTAL_TOKEN: i32 = 3111;
/// Special hex digit of type `other_char`.
///
/// §477
pub const OTHER_A_TOKEN: i32 = 3137;
/// Code for `\pdftexversion`.
///
/// §448
pub const PDFTEX_VERSION_CODE: i32 = 6;
/// Code for `\pdflastannot`.
///
/// §448
pub const PDF_LAST_ANNOT_CODE: i32 = 11;
/// Code for `\pdflastlink`.
///
/// §448
pub const PDF_LAST_LINK_CODE: i32 = 19;
/// Code for `\pdflastobj`.
///
/// §448
pub const PDF_LAST_OBJ_CODE: i32 = 7;
/// Code for `\pdflastxform`.
///
/// §448
pub const PDF_LAST_XFORM_CODE: i32 = 8;
/// Code for `\pdflastximage`.
///
/// §448
pub const PDF_LAST_XIMAGE_CODE: i32 = 9;
/// Code for `\pdflastximagecolordepth`.
///
/// §448
pub const PDF_LAST_XIMAGE_COLORDEPTH_CODE: i32 = 15;
/// Code for `\pdflastximagepages`.
///
/// §448
pub const PDF_LAST_XIMAGE_PAGES_CODE: i32 = 10;
/// Code for `\pdflastxpos`.
///
/// §448
pub const PDF_LAST_X_POS_CODE: i32 = 12;
/// Code for `\pdflastypos`.
///
/// §448
pub const PDF_LAST_Y_POS_CODE: i32 = 13;
/// Global multi-purpose return value.
///
/// §448
pub const PDF_RETVAL_CODE: i32 = 14;
/// Code for `\pdfshellescape`.
///
/// §448
pub const PDF_SHELL_ESCAPE_CODE: i32 = 17;
/// Decimal point.
///
/// §470
pub const POINT_TOKEN: i32 = 3118;
/// Code for `\pdfrandomseed`.
///
/// §448
pub const RANDOM_SEED_CODE: i32 = 18;
/// Token lists.
///
/// §442
pub const TOK_VAL: i32 = 5;
/// Zero, the smallest digit.
///
/// §477
pub const ZERO_TOKEN: i32 = 3120;
impl Tex {
    /// Reads a mandatory `left_brace`.
    ///
    /// The `scan_left_brace` routine is called when a left brace is supposed to be
    /// the next non-blank token. (The term “left brace” means, more precisely,
    /// a character whose catcode is `left_brace`.) TeX allows `\relax` to
    /// appear before the `left_brace`.
    ///
    /// §435
    pub fn scan_left_brace(&mut self) {
        loop {
            self.get_x_token();
            if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                break;
            }
        };
        if self.cur_cmd != LEFT_BRACE {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(733);
            self.help_ptr = 4;
            self.help_line[3] = 734;
            self.help_line[2] = 735;
            self.help_line[1] = 736;
            self.help_line[0] = 737;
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
    /// §437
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
    /// §439
    pub fn scan_keyword(&mut self, mut s: i32) -> bool {
        let mut ret: bool = false;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut k: i32 = 0;
        let mut save_cur_cs: i32 = 0;
        p = 4999986;
        self.set_link(p, 0);
        k = self.str_start[s as usize];
        save_cur_cs = self.cur_cs;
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
                self.cur_cs = save_cur_cs;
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
    /// §440
    pub fn mu_error(&mut self) {
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(264);
        self.print(738);
        self.help_ptr = 1;
        self.help_line[0] = 739;
        self.error();
    }
    /// §465
    pub fn scan_eight_bit_int(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 255 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(777);
            self.help_ptr = 2;
            self.help_line[1] = 778;
            self.help_line[0] = 779;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// §466
    pub fn scan_char_num(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 255 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(780);
            self.help_ptr = 2;
            self.help_line[1] = 781;
            self.help_line[0] = 779;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// While we’re at it, we might as well deal with similar routines that
    /// will be needed later.
    ///
    /// §467
    pub fn scan_four_bit_int(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 15 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(782);
            self.help_ptr = 2;
            self.help_line[1] = 783;
            self.help_line[0] = 779;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// §468
    pub fn scan_fifteen_bit_int(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 32767 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(784);
            self.help_ptr = 2;
            self.help_line[1] = 785;
            self.help_line[0] = 779;
            self.int_error(self.cur_val);
            self.cur_val = 0;
        }
    }
    /// §469
    pub fn scan_twenty_seven_bit_int(&mut self) {
        self.scan_int();
        if self.cur_val < 0 || self.cur_val > 134217727 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(786);
            self.help_ptr = 2;
            self.help_line[1] = 787;
            self.help_line[0] = 779;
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
    /// §445
    pub fn scan_something_internal(&mut self, mut level: i32, mut negative: bool) {
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut k: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut tx: i32 = 0;
        let mut i: FourQuarters = zero();
        let mut p: i32 = 0;
        'l20_loop: loop {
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
                        self.cur_val = self
                            .eqtb[(m + self.cur_val - 1) as usize]
                            .int();
                        self.cur_val_level = INT_VAL;
                    };
                }
                TOKS_REGISTER
                | ASSIGN_TOKS
                | DEF_FAMILY
                | SET_FONT
                | DEF_FONT
                | LETTERSPACE_FONT
                | PDF_COPY_FONT => {
                    if level != TOK_VAL {
                        if self.interaction == ERROR_STOP_MODE {}
                        self.print_nl(264);
                        self.print(740);
                        self.help_ptr = 3;
                        self.help_line[2] = 741;
                        self.help_line[1] = 742;
                        self.help_line[0] = 743;
                        self.back_error();
                        self.cur_val = 0;
                        self.cur_val_level = DIMEN_VAL;
                    } else if self.cur_cmd <= ASSIGN_TOKS {
                        if self.cur_cmd < ASSIGN_TOKS {
                            if m == MEM_BOT {
                                self.scan_register_num();
                                if self.cur_val < 256 {
                                    self.cur_val = self.equiv(TOKS_BASE + self.cur_val);
                                } else {
                                    self.find_sa_element(TOK_VAL, self.cur_val, false);
                                    if self.cur_ptr == 0 {
                                        self.cur_val = 0;
                                    } else {
                                        self.cur_val = self.sa_ptr(self.cur_ptr);
                                    };
                                };
                            } else {
                                self.cur_val = self.sa_ptr(m);
                            };
                        } else {
                            self.cur_val = self.equiv(m);
                        };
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
                        self.print_nl(264);
                        self.print(770);
                        self.print_cmd_chr(SET_AUX, m);
                        self.help_ptr = 4;
                        self.help_line[3] = 771;
                        self.help_line[2] = 772;
                        self.help_line[1] = 773;
                        self.help_line[0] = 774;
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
                    } else if m == 2 {
                        self.cur_val = self.interaction;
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
                    if m > PAR_SHAPE_LOC {
                        self.scan_int();
                        if self.equiv(m) == 0 || self.cur_val < 0 {
                            self.cur_val = 0;
                        } else {
                            if self.cur_val > self.penalty(self.equiv(m)) {
                                self.cur_val = self.penalty(self.equiv(m));
                            }
                            self.cur_val = self.penalty(self.equiv(m) + self.cur_val);
                        };
                    } else if self.par_shape_ptr() == 0 {
                        self.cur_val = 0;
                    } else {
                        self.cur_val = self.info(self.par_shape_ptr());
                    };
                    self.cur_val_level = INT_VAL;
                }
                SET_BOX_DIMEN => {
                    self.scan_register_num();
                    if self.cur_val < 256 {
                        q = self.box_(self.cur_val);
                    } else {
                        self.find_sa_element(4, self.cur_val, false);
                        if self.cur_ptr == 0 {
                            q = 0;
                        } else {
                            q = self.sa_ptr(self.cur_ptr);
                        };
                    };
                    if q == 0 {
                        self.cur_val = 0;
                    } else {
                        self.cur_val = self.mem[(q + m) as usize].int();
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
                    } else if m == 1 {
                        self.cur_val = self.skew_char[self.cur_val as usize];
                        self.cur_val_level = INT_VAL;
                    } else if m == 6 {
                        self.cur_val = self.test_no_ligatures(self.cur_val);
                        self.cur_val_level = INT_VAL;
                    } else {
                        n = self.cur_val;
                        self.scan_char_num();
                        k = self.cur_val;
                        match m {
                            2 => {
                                self.cur_val = self.get_lp_code(n, k);
                                self.cur_val_level = INT_VAL;
                            }
                            3 => {
                                self.cur_val = self.get_rp_code(n, k);
                                self.cur_val_level = INT_VAL;
                            }
                            4 => {
                                self.cur_val = self.get_ef_code(n, k);
                                self.cur_val_level = INT_VAL;
                            }
                            5 => {
                                self.cur_val = self.get_tag_code(n, k);
                                self.cur_val_level = INT_VAL;
                            }
                            7 => {
                                self.cur_val = self.get_kn_bs_code(n, k);
                                self.cur_val_level = INT_VAL;
                            }
                            8 => {
                                self.cur_val = self.get_st_bs_code(n, k);
                                self.cur_val_level = INT_VAL;
                            }
                            9 => {
                                self.cur_val = self.get_sh_bs_code(n, k);
                                self.cur_val_level = INT_VAL;
                            }
                            10 => {
                                self.cur_val = self.get_kn_bc_code(n, k);
                                self.cur_val_level = INT_VAL;
                            }
                            11 => {
                                self.cur_val = self.get_kn_ac_code(n, k);
                                self.cur_val_level = INT_VAL;
                            }
                            _ => {}
                        };
                    };
                }
                REGISTER => {
                    if m < MEM_BOT || m > 19 {
                        self.cur_val_level = self.sa_type(m);
                        if self.cur_val_level < GLUE_VAL {
                            self.cur_val = self.sa_int(m);
                        } else {
                            self.cur_val = self.sa_ptr(m);
                        };
                    } else {
                        self.scan_register_num();
                        self.cur_val_level = m;
                        if self.cur_val > 255 {
                            self.find_sa_element(
                                self.cur_val_level,
                                self.cur_val,
                                false,
                            );
                            if self.cur_ptr == 0 {
                                if self.cur_val_level < GLUE_VAL {
                                    self.cur_val = 0;
                                } else {
                                    self.cur_val = MEM_BOT;
                                };
                            } else if self.cur_val_level < GLUE_VAL {
                                self.cur_val = self.sa_int(self.cur_ptr);
                            } else {
                                self.cur_val = self.sa_ptr(self.cur_ptr);
                            };
                        } else {
                            match self.cur_val_level {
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
                        };
                    };
                }
                LAST_ITEM => {
                    if m >= INPUT_LINE_NO_CODE {
                        if m >= ETEX_GLUE {
                            if m < ETEX_MU {
                                match m {
                                    MU_TO_GLUE_CODE => {
                                        self.scan_mu_glue();
                                    }
                                    _ => {}
                                };
                                self.cur_val_level = GLUE_VAL;
                            } else if m < ETEX_EXPR {
                                match m {
                                    GLUE_TO_MU_CODE => {
                                        self.scan_normal_glue();
                                    }
                                    _ => {}
                                };
                                self.cur_val_level = MU_VAL;
                            } else {
                                self.cur_val_level = m - 39;
                                self.scan_expr();
                            };
                            while self.cur_val_level > level {
                                if self.cur_val_level == GLUE_VAL {
                                    m = self.cur_val;
                                    self.cur_val = self.width(m);
                                    self.delete_glue_ref(m);
                                } else if self.cur_val_level == MU_VAL {
                                    self.mu_error();
                                }
                                self.cur_val_level -= 1;
                            }
                            if negative {
                                if self.cur_val_level >= GLUE_VAL {
                                    m = self.cur_val;
                                    self.cur_val = self.new_spec(m);
                                    self.delete_glue_ref(m);
                                    self.set_width(self.cur_val, -self.width(self.cur_val));
                                    self.set_stretch(self.cur_val, -self.stretch(self.cur_val));
                                    self.set_shrink(self.cur_val, -self.shrink(self.cur_val));
                                } else {
                                    self.cur_val = -self.cur_val;
                                };
                            }
                            return;
                        } else if m >= ETEX_DIM {
                            match m {
                                FONT_CHAR_WD_CODE
                                | FONT_CHAR_HT_CODE
                                | FONT_CHAR_DP_CODE
                                | FONT_CHAR_IC_CODE => {
                                    self.scan_font_ident();
                                    q = self.cur_val;
                                    self.scan_char_num();
                                    if self.font_bc[q as usize] as i32 <= self.cur_val
                                        && self.font_ec[q as usize] as i32 >= self.cur_val
                                    {
                                        i = self
                                            .font_info[(self.char_base[q as usize] + self.cur_val)
                                                as usize]
                                            .qqqq();
                                        match m {
                                            FONT_CHAR_WD_CODE => {
                                                self.cur_val = self
                                                    .font_info[(self.width_base[q as usize] + i.b0()) as usize]
                                                    .int();
                                            }
                                            FONT_CHAR_HT_CODE => {
                                                self.cur_val = self
                                                    .font_info[(self.height_base[q as usize] + i.b1() / 16)
                                                        as usize]
                                                    .int();
                                            }
                                            FONT_CHAR_DP_CODE => {
                                                self.cur_val = self
                                                    .font_info[(self.depth_base[q as usize] + i.b1() % 16)
                                                        as usize]
                                                    .int();
                                            }
                                            FONT_CHAR_IC_CODE => {
                                                self.cur_val = self
                                                    .font_info[(self.italic_base[q as usize] + i.b2() / 4)
                                                        as usize]
                                                    .int();
                                            }
                                            _ => {}
                                        };
                                    } else {
                                        self.cur_val = 0;
                                    };
                                }
                                PAR_SHAPE_LENGTH_CODE
                                | PAR_SHAPE_INDENT_CODE
                                | PAR_SHAPE_DIMEN_CODE => {
                                    q = self.cur_chr - PAR_SHAPE_LENGTH_CODE;
                                    self.scan_int();
                                    if self.par_shape_ptr() == 0 || self.cur_val <= 0 {
                                        self.cur_val = 0;
                                    } else {
                                        if q == 2 {
                                            q = self.cur_val % 2;
                                            self.cur_val = (self.cur_val + q) / 2;
                                        }
                                        if self.cur_val > self.info(self.par_shape_ptr()) {
                                            self.cur_val = self.info(self.par_shape_ptr());
                                        }
                                        self.cur_val = self
                                            .mem[(self.par_shape_ptr() + 2 * self.cur_val - q) as usize]
                                            .int();
                                    };
                                    self.cur_val_level = DIMEN_VAL;
                                }
                                GLUE_STRETCH_CODE | GLUE_SHRINK_CODE => {
                                    self.scan_normal_glue();
                                    q = self.cur_val;
                                    if m == GLUE_STRETCH_CODE {
                                        self.cur_val = self.stretch(q);
                                    } else {
                                        self.cur_val = self.shrink(q);
                                    };
                                    self.delete_glue_ref(q);
                                }
                                _ => {}
                            };
                            self.cur_val_level = DIMEN_VAL;
                        } else {
                            match m {
                                INPUT_LINE_NO_CODE => {
                                    self.cur_val = self.line;
                                }
                                BADNESS_CODE => {
                                    self.cur_val = self.last_badness;
                                }
                                PDFTEX_VERSION_CODE => {
                                    self.cur_val = 140;
                                }
                                PDF_LAST_OBJ_CODE => {
                                    self.cur_val = self.pdf_last_obj;
                                }
                                PDF_LAST_XFORM_CODE => {
                                    self.cur_val = self.pdf_last_xform;
                                }
                                PDF_LAST_XIMAGE_CODE => {
                                    self.cur_val = self.pdf_last_ximage;
                                }
                                PDF_LAST_XIMAGE_PAGES_CODE => {
                                    self.cur_val = self.pdf_last_ximage_pages;
                                }
                                PDF_LAST_ANNOT_CODE => {
                                    self.cur_val = self.pdf_last_annot;
                                }
                                PDF_LAST_X_POS_CODE => {
                                    self.cur_val = self.pdf_last_x_pos;
                                }
                                PDF_LAST_Y_POS_CODE => {
                                    self.cur_val = self.pdf_last_y_pos;
                                }
                                PDF_RETVAL_CODE => {
                                    self.cur_val = self.pdf_retval;
                                }
                                PDF_LAST_XIMAGE_COLORDEPTH_CODE => {
                                    self.cur_val = self.pdf_last_ximage_colordepth;
                                }
                                ELAPSED_TIME_CODE => {
                                    self.cur_val = self.get_microinterval();
                                }
                                RANDOM_SEED_CODE => {
                                    self.cur_val = self.random_seed;
                                }
                                PDF_SHELL_ESCAPE_CODE => {
                                    self.cur_val = 0;
                                }
                                PDF_LAST_LINK_CODE => {
                                    self.cur_val = self.pdf_last_link;
                                }
                                ETEX_VERSION_CODE => {
                                    self.cur_val = ETEX_VERSION;
                                }
                                CURRENT_GROUP_LEVEL_CODE => {
                                    self.cur_val = self.cur_level - LEVEL_ONE;
                                }
                                CURRENT_GROUP_TYPE_CODE => {
                                    self.cur_val = self.cur_group;
                                }
                                CURRENT_IF_LEVEL_CODE => {
                                    q = self.cond_ptr;
                                    self.cur_val = 0;
                                    while q != 0 {
                                        self.cur_val += 1;
                                        q = self.link(q);
                                    }
                                }
                                CURRENT_IF_TYPE_CODE => {
                                    if self.cond_ptr == 0 {
                                        self.cur_val = 0;
                                    } else if self.cur_if < UNLESS_CODE {
                                        self.cur_val = self.cur_if + 1;
                                    } else {
                                        self.cur_val = -(self.cur_if - 31);
                                    };
                                }
                                CURRENT_IF_BRANCH_CODE => {
                                    if self.if_limit == OR_CODE || self.if_limit == ELSE_CODE {
                                        self.cur_val = 1;
                                    } else if self.if_limit == FI_CODE {
                                        self.cur_val = -1;
                                    } else {
                                        self.cur_val = 0;
                                    };
                                }
                                GLUE_STRETCH_ORDER_CODE | GLUE_SHRINK_ORDER_CODE => {
                                    self.scan_normal_glue();
                                    q = self.cur_val;
                                    if m == GLUE_STRETCH_ORDER_CODE {
                                        self.cur_val = self.type_(q);
                                    } else {
                                        self.cur_val = self.subtype(q);
                                    };
                                    self.delete_glue_ref(q);
                                }
                                _ => {}
                            };
                            self.cur_val_level = INT_VAL;
                        };
                    } else {
                        if self.cur_chr == GLUE_VAL {
                            self.cur_val = MEM_BOT;
                        } else {
                            self.cur_val = 0;
                        };
                        tx = self.tail();
                        if !self.is_char_node(tx) {
                            if self.type_(tx) == MATH_NODE
                                && self.subtype(tx) == END_M_CODE
                            {
                                r = self.head();
                                loop {
                                    q = r;
                                    r = self.link(q);
                                    if r == tx {
                                        break;
                                    }
                                };
                                tx = q;
                            }
                        }
                        if self.cur_chr == LAST_NODE_TYPE_CODE {
                            self.cur_val_level = INT_VAL;
                            if tx == self.head() || self.mode() == 0 {
                                self.cur_val = -1;
                            }
                        } else {
                            self.cur_val_level = self.cur_chr;
                        };
                        if !self.is_char_node(tx) && self.mode() != 0 {
                            match self.cur_chr {
                                INT_VAL => {
                                    if self.type_(tx) == PENALTY_NODE {
                                        self.cur_val = self.penalty(tx);
                                    }
                                }
                                DIMEN_VAL => {
                                    if self.type_(tx) == KERN_NODE {
                                        self.cur_val = self.width(tx);
                                    }
                                }
                                GLUE_VAL => {
                                    if self.type_(tx) == GLUE_NODE {
                                        self.cur_val = self.llink(tx);
                                        if self.subtype(tx) == MU_GLUE {
                                            self.cur_val_level = MU_VAL;
                                        }
                                    }
                                }
                                LAST_NODE_TYPE_CODE => {
                                    if self.type_(tx) <= UNSET_NODE {
                                        self.cur_val = self.type_(tx) + 1;
                                    } else {
                                        self.cur_val = 15;
                                    };
                                }
                                _ => {}
                            };
                        } else if self.mode() == VMODE && tx == self.head() {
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
                                LAST_NODE_TYPE_CODE => {
                                    self.cur_val = self.last_node_type;
                                }
                                _ => {}
                            };
                        }
                    };
                }
                IGNORE_SPACES => {
                    if self.cur_chr == 1 {
                        self.get_token();
                        if self.cur_cs < HASH_BASE {
                            self.cur_cs = self.prim_lookup(self.cur_cs - SINGLE_BASE);
                        } else {
                            self.cur_cs = self.prim_lookup(self.text(self.cur_cs));
                        };
                        if self.cur_cs != UNDEFINED_PRIMITIVE {
                            self.cur_cmd = self.prim_eq_type(self.cur_cs);
                            self.cur_chr = self.prim_equiv(self.cur_cs);
                            self.cur_cs = PRIM_EQTB_BASE + self.cur_cs;
                            self.cur_tok = 4095 + self.cur_cs;
                        } else {
                            self.cur_cmd = RELAX;
                            self.cur_chr = 0;
                            self.cur_tok = 619616;
                            self.cur_cs = FROZEN_RELAX;
                        };
                        continue 'l20_loop;
                    }
                }
                _ => {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(775);
                    self.print_cmd_chr(self.cur_cmd, self.cur_chr);
                    self.print(776);
                    self.print_esc(608);
                    self.help_ptr = 1;
                    self.help_line[0] = 774;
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
            } else if self.cur_val_level >= GLUE_VAL && self.cur_val_level <= MU_VAL
            {
                self.set_glue_ref_count(
                    self.cur_val,
                    self.glue_ref_count(self.cur_val) + 1,
                );
            }
            break 'l20_loop;
        };
    }
    /// Sets `cur_val` to an integer.
    ///
    /// The `scan_int` routine is used also to scan the integer part of a
    /// fraction; for example, the ‘`3`’ in ‘`3.14159`’ will be found by
    /// `scan_int`. The `scan_dimen` routine assumes that `cur_tok=point_token`
    /// after the integer part of such a fraction has been scanned by `scan_int`,
    /// and that the decimal point has been backed up to be scanned again.
    ///
    /// §472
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
        'l20_loop: loop {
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
                    self.print_nl(264);
                    self.print(788);
                    self.help_ptr = 2;
                    self.help_line[1] = 789;
                    self.help_line[0] = 790;
                    self.cur_val = 48;
                    self.back_error();
                } else {
                    self.get_x_token();
                    if self.cur_cmd != SPACER {
                        self.back_input();
                    }
                };
            } else if self.cur_tok == 619619 {
                self.get_token();
                if self.cur_cs < HASH_BASE {
                    self.cur_cs = self.prim_lookup(self.cur_cs - SINGLE_BASE);
                } else {
                    self.cur_cs = self.prim_lookup(self.text(self.cur_cs));
                };
                if self.cur_cs != UNDEFINED_PRIMITIVE {
                    self.cur_cmd = self.prim_eq_type(self.cur_cs);
                    self.cur_chr = self.prim_equiv(self.cur_cs);
                    self.cur_cs = PRIM_EQTB_BASE + self.cur_cs;
                    self.cur_tok = 4095 + self.cur_cs;
                } else {
                    self.cur_cmd = RELAX;
                    self.cur_chr = 0;
                    self.cur_tok = 619616;
                    self.cur_cs = FROZEN_RELAX;
                };
                continue 'l20_loop;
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
                        } else if self.cur_tok <= 3142
                            && self.cur_tok >= OTHER_A_TOKEN
                        {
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
                            self.print_nl(264);
                            self.print(791);
                            self.help_ptr = 2;
                            self.help_line[1] = 792;
                            self.help_line[0] = 793;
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
                    self.print_nl(264);
                    self.print(740);
                    self.help_ptr = 3;
                    self.help_line[2] = 741;
                    self.help_line[1] = 742;
                    self.help_line[0] = 743;
                    self.back_error();
                } else if self.cur_cmd != SPACER {
                    self.back_input();
                }
            };
            if negative {
                self.cur_val = -self.cur_val;
            }
            break 'l20_loop;
        };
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
    /// §480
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
                                    if self.scan_keyword(318) {
                                        self.cur_order = FIL;
                                        while self.scan_keyword(108) {
                                            if self.cur_order == FILLL {
                                                if self.interaction == ERROR_STOP_MODE {}
                                                self.print_nl(264);
                                                self.print(795);
                                                self.print(796);
                                                self.help_ptr = 1;
                                                self.help_line[0] = 797;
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
                                if self.scan_keyword(798) {
                                    v = self
                                        .font_info[(QUAD_CODE
                                            + self.param_base[self.cur_font() as usize]) as usize]
                                        .int();
                                } else if self.scan_keyword(799) {
                                    v = self
                                        .font_info[(X_HEIGHT_CODE
                                            + self.param_base[self.cur_font() as usize]) as usize]
                                        .int();
                                } else if self.scan_keyword(800) {
                                    v = self.pdf_px_dimen();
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
                            if self.scan_keyword(346) {
                                break 'l88;
                            } else {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(264);
                                self.print(795);
                                self.print(801);
                                self.help_ptr = 4;
                                self.help_line[3] = 802;
                                self.help_line[2] = 803;
                                self.help_line[1] = 804;
                                self.help_line[0] = 805;
                                self.error();
                                break 'l88;
                            };
                        }
                        if self.scan_keyword(794) {
                            self.prepare_mag();
                            if self.mag() != 1000 {
                                self.cur_val = self
                                    .xn_over_d(self.cur_val, 1000, self.mag());
                                f = (1000 * f + 65536 * self.remainder) / self.mag();
                                self.cur_val += f / 65536;
                                f = f % 65536;
                            }
                        }
                        if self.scan_keyword(314) {
                            break 'l88;
                        }
                        if self.scan_keyword(806) {
                            num = 7227;
                            denom = 100;
                        } else if self.scan_keyword(807) {
                            num = 12;
                            denom = 1;
                        } else if self.scan_keyword(808) {
                            num = 7227;
                            denom = 254;
                        } else if self.scan_keyword(809) {
                            num = 7227;
                            denom = 2540;
                        } else if self.scan_keyword(810) {
                            num = 7227;
                            denom = 7200;
                        } else if self.scan_keyword(811) {
                            num = 1238;
                            denom = 1157;
                        } else if self.scan_keyword(812) {
                            num = 14856;
                            denom = 1157;
                        } else if self.scan_keyword(813) {
                            num = 685;
                            denom = 642;
                        } else if self.scan_keyword(814) {
                            num = 1370;
                            denom = 107;
                        } else if self.scan_keyword(815) {
                            break 'l30;
                        } else {
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(264);
                            self.print(795);
                            self.print(816);
                            self.help_ptr = 6;
                            self.help_line[5] = 817;
                            self.help_line[4] = 818;
                            self.help_line[3] = 819;
                            self.help_line[2] = 803;
                            self.help_line[1] = 804;
                            self.help_line[0] = 805;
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
            self.print_nl(264);
            self.print(820);
            self.help_ptr = 2;
            self.help_line[1] = 821;
            self.help_line[0] = 822;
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
    /// §493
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
        if self.scan_keyword(823) {
            self.scan_dimen(mu, true, false);
            self.set_stretch(q, self.cur_val);
            self.set_type(q, self.cur_order);
        }
        if self.scan_keyword(824) {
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
    /// §495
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
            if self.scan_keyword(825) {
                self.scan_dimen(false, false, false);
                self.set_width(q, self.cur_val);
                continue 'l21_loop;
            }
            if self.scan_keyword(826) {
                self.scan_dimen(false, false, false);
                self.set_height(q, self.cur_val);
                continue 'l21_loop;
            }
            if self.scan_keyword(827) {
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
