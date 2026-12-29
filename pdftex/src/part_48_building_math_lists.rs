//! Part 48: Building math lists
//!
//! # §1322
//!
//! We get into math mode from horizontal mode when a ‘`$`’ (i.e., a
//! `math_shift` character) is scanned. We must check to see whether this
//! ‘`$`’ is immediately followed by another, in case display math mode is
//! called for.
//!
//! # §1325
//!
//! We get into ordinary math mode from display math mode when ‘`\eqno`’ or
//! ‘`\leqno`’ appears. In such cases `cur_chr` will be 0 or 1, respectively;
//! the value of `cur_chr` is placed onto `save_stack` for safe keeping.
//!
//! # §1330
//!
//! When we enter display math mode, we need to call `line_break` to
//! process the partial paragraph that has just been interrupted by the
//! display. Then we can set the proper values of `display_width` and
//! `display_indent` and `pre_display_size`.
//!
//! # §1333
//!
//! We need to be careful that `w`, `v`, and `d` do not depend on any `glue_set`
//! values, since such values are subject to system-dependent rounding.
//! System-dependent numbers are not allowed to infiltrate parameters like
//! `pre_display_size`, since TeX82 is supposed to make the same decisions on all
//! machines.
//!
//! # §1334
//!
//! A displayed equation is considered to be three lines long, so we
//! calculate the length and offset of line number `prev_graf+2`.
//!
//! # §1335
//!
//! Subformulas of math formulas cause a new level of math mode to be entered,
//! on the semantic nest as well as the save stack. These subformulas arise in
//! several ways: (1) A left brace by itself indicates the beginning of a
//! subformula that will be put into a box, thereby freezing its glue and
//! preventing line breaks. (2) A subscript or superscript is treated as a
//! subformula if it is not a single character; the same applies to
//! the nucleus of things like `\underline`. (3) The `\left` primitive
//! initiates a subformula that will be terminated by a matching `\right`.
//! The group codes placed on `save_stack` in these three cases are
//! `math_group`, `math_group`, and `math_left_group`, respectively.
//!
//! Here is the code that handles case (1); the other cases are not quite as
//! trivial, so we shall consider them later.
//!
//! # §1337
//!
//! An active character that is an `outer_call` is allowed here.
//!
//! # §1338
//!
//! The pointer `p` is placed on `save_stack` while a complex subformula
//! is being scanned.
//!
//! # §1339
//!
//! The simplest math formula is, of course, ‘`$ $`’, when no noads are
//! generated. The next simplest cases involve a single character, e.g.,
//! ‘`$x$`’. Even though such cases may not seem to be very interesting,
//! the reader can perhaps understand how happy the author was when ‘`$x$`’
//! was first properly typeset by TeX. The code in this section was used.
//!
//! # §1341
//!
//! Primitive math operators like `\mathop` and `\underline` are given
//! the command code `math_comp`, supplemented by the noad type that they
//! generate.
//!
//! # §1354
//!
//! The routine that inserts a `style_node` holds no surprises.
//!
//! # §1360
//!
//! Subscripts and superscripts are attached to the previous nucleus by the
//! action procedure called `sub_sup`. We use the facts that `sub_mark=sup_mark+1`
//! and `subscr(p)=supscr(p)+1`.
//!
//! # §1363
//!
//! An operation like ‘`\over`’ causes the current mlist to go into a
//! state of suspended animation: `incompleat_noad` points to a `fraction_noad`
//! that contains the mlist-so-far as its numerator, while the denominator
//! is yet to come. Finally when the mlist is finished, the denominator will
//! go into the incompleat fraction noad, and that noad will become the
//! whole formula, unless it is surrounded by ‘`\left`’ and ‘`\right`’
//! delimiters.
//!
//! # §1371
//!
//! Now at last we’re ready to see what happens when a right brace occurs
//! in a math formula. Two special cases are simplified here: Braces are effectively
//! removed when they surround a single Ord without sub/superscripts, or when they
//! surround an accent that is the nucleus of an Ord atom.
//!
//! # §1373
//!
//! We have dealt with all constructions of math mode except ‘`\left`’ and
//! ‘`\right`’, so the picture is completed by the following sections of
//! the program.
//!
//! # §1378
//!
//! Here is the only way out of math mode.
//!
//! # §1381
//!
//! The `unsave` is done after everything else here; hence an appearance of
//! ‘`\mathsurround`’ inside of ‘`$...$`’ affects the spacing at these
//! particular `$`’s. This is consistent with the conventions of
//! ‘`$$...$$`’, since ‘`\abovedisplayskip`’ inside a display affects the
//! space above that display.
//!
//! # §1382
//!
//! TeX gets to the following part of the program when the first ‘`$`’ ending
//! a display has been scanned.
//!
//! # §1383
//!
//! We have saved the worst for last: The fussiest part of math mode processing
//! occurs when a displayed formula is being centered and placed with an optional
//! equation number.
//!
//! # §1384
//!
//! At this time `p` points to the mlist for the formula; `a` is either
//! `null` or it points to a box containing the equation number; and we are in
//! vertical mode (or internal vertical mode).
//!
//! # §1386
//!
//! The user can force the equation number to go on a separate line
//! by causing its width to be zero.
//!
//! # §1387
//!
//! We try first to center the display without regard to the existence of
//! the equation number. If that would make it too close (where “too close”
//! means that the space between display and equation number is less than the
//! width of the equation number), we either center it in the remaining space
//! or move it as far from the equation number as possible. The latter alternative
//! is taken only if the display begins with glue, since we assume that the
//! user put glue there to control the spacing precisely.
//!
//! # §1388
//!
//! If the equation number is set on a line by itself, either before or
//! after the formula, we append an infinite penalty so that no page break will
//! separate the display from its number; and we use the same size and
//! displacement for all three potential lines of the display, even though
//! ‘`\parshape`’ may specify them differently.
//!
//! # §1391
//!
//! When `\halign` appears in a display, the alignment routines operate
//! essentially as they do in vertical mode. Then the following program is
//! activated, with `p` and `q` pointing to the beginning and end of the
//! resulting list, and with `aux_save` holding the `prev_depth` value.
use super::*;
/// ‘`\above`’.
///
/// §1363
pub const ABOVE_CODE: i32 = 0;
/// ‘`\atop`’.
///
/// §1363
pub const ATOP_CODE: i32 = 2;
/// ‘`\abovewithdelims`’, etc.
///
/// §1363
pub const DELIMITED_CODE: i32 = 3;
/// ‘`\over`’.
///
/// §1363
pub const OVER_CODE: i32 = 1;
impl Tex {
    /// §1336
    pub fn fam_in_range(&self) -> bool {
        self.cur_fam() >= 0 && self.cur_fam() < 16
    }
    /// The routines that TeX uses to create mlists are similar to those we have
    /// just seen for the generation of hlists and vlists. But it is necessary to
    /// make “noads” as well as nodes, so the reader should review the
    /// discussion of math mode data structures before trying to make sense out of
    /// the following program.
    ///
    /// Here is a little routine that needs to be done whenever a subformula
    /// is about to be processed. The parameter is a code like `math_group`.
    ///
    /// §1321
    pub fn push_math(&mut self, mut c: i32) {
        self.push_nest();
        self.set_mode(-207);
        self.set_incompleat_noad(0);
        self.new_save_level(c);
    }
    /// §1323
    pub fn init_math(&mut self) {
        let mut w: i32 = 0;
        let mut j: i32 = 0;
        let mut x: i32 = 0;
        let mut l: i32 = 0;
        let mut s: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut f: i32 = 0;
        let mut n: i32 = 0;
        let mut v: i32 = 0;
        let mut d: i32 = 0;
        self.get_token();
        if self.cur_cmd == MATH_SHIFT && self.mode() > 0 {
            j = 0;
            w = -1073741823;
            if self.head() == self.tail() {
                self.pop_nest();
                if self.lr_save() == 0 {
                    x = 0;
                } else if self.info(self.lr_save()) >= R_CODE {
                    x = -1;
                } else {
                    x = 1;
                };
            } else {
                self.line_break(true);
                if self.etex_ex() {
                    if self.right_skip() == MEM_BOT {
                        j = self.new_kern(0);
                    } else {
                        j = self.new_param_glue(RIGHT_SKIP_CODE);
                    };
                    if self.left_skip() == MEM_BOT {
                        p = self.new_kern(0);
                    } else {
                        p = self.new_param_glue(LEFT_SKIP_CODE);
                    };
                    self.set_link(p, j);
                    j = self.new_null_box();
                    self.set_width(j, self.width(self.just_box));
                    self.set_shift_amount(j, self.shift_amount(self.just_box));
                    self.set_list_ptr(j, p);
                    self.set_glue_order(j, self.glue_order(self.just_box));
                    self.set_glue_sign(j, self.glue_sign(self.just_box));
                    self.set_glue_set(j, self.glue_set(self.just_box));
                }
                v = self.shift_amount(self.just_box);
                if self.lr_save() == 0 {
                    x = 0;
                } else if self.info(self.lr_save()) >= R_CODE {
                    x = -1;
                } else {
                    x = 1;
                };
                if x >= 0 {
                    p = self.list_ptr(self.just_box);
                    self.set_link(4999996, 0);
                } else {
                    v = -v - self.width(self.just_box);
                    p = self.new_math(0, BEGIN_L_CODE);
                    self.set_link(4999996, p);
                    let t0 = self.list_ptr(self.just_box);
                    let t1 = p;
                    let t2 = self.new_math(0, END_L_CODE);
                    self.just_copy(t0, t1, t2);
                    self.cur_dir = RIGHT_TO_LEFT;
                };
                v
                    += 2
                        * self
                            .font_info[(QUAD_CODE
                                + self.param_base[self.cur_font() as usize]) as usize]
                            .int();
                if self.texxet_en() {
                    self.temp_ptr = self.get_avail();
                    self.set_info(self.temp_ptr, BEFORE);
                    self.set_link(self.temp_ptr, self.lr_ptr);
                    self.lr_ptr = self.temp_ptr;
                }
                'l30: while p != 0 {
                    'l45: {
                        'l40: {
                            'l21_loop: loop {
                                if self.is_char_node(p) {
                                    f = self.type_(p);
                                    d = self
                                        .font_info[(self.width_base[f as usize]
                                            + self
                                                .font_info[(self.char_base[f as usize] + self.subtype(p))
                                                    as usize]
                                                .qqqq_b0()) as usize]
                                        .int();
                                    break 'l40;
                                }
                                match self.type_(p) {
                                    HLIST_NODE | VLIST_NODE | RULE_NODE => {
                                        d = self.width(p);
                                        break 'l40;
                                    }
                                    LIGATURE_NODE => {
                                        self.mem[4999987] = self.mem[(p + 1) as usize];
                                        self.set_link(4999987, self.link(p));
                                        p = 4999987;
                                        continue 'l21_loop;
                                    }
                                    MARGIN_KERN_NODE => {
                                        d = self.width(p);
                                    }
                                    KERN_NODE => {
                                        d = self.width(p);
                                    }
                                    MATH_NODE => {
                                        d = self.width(p);
                                        if self.texxet_en() {
                                            if odd(self.subtype(p)) {
                                                if self.info(self.lr_ptr) == self.end_lr_type(p) {
                                                    self.temp_ptr = self.lr_ptr;
                                                    self.lr_ptr = self.link(self.temp_ptr);
                                                    self.set_link(self.temp_ptr, self.avail);
                                                    self.avail = self.temp_ptr;
                                                    self.dyn_used -= 1;
                                                } else if self.subtype(p) > L_CODE {
                                                    w = 1073741823;
                                                    break 'l30;
                                                }
                                            } else {
                                                self.temp_ptr = self.get_avail();
                                                self.set_info(self.temp_ptr, self.end_lr_type(p));
                                                self.set_link(self.temp_ptr, self.lr_ptr);
                                                self.lr_ptr = self.temp_ptr;
                                                if self.lr_dir(p) != self.cur_dir {
                                                    self.just_reverse(p);
                                                    p = 4999996;
                                                }
                                            };
                                        } else if self.subtype(p) >= L_CODE {
                                            w = 1073741823;
                                            break 'l30;
                                        }
                                    }
                                    EDGE_NODE => {
                                        d = self.width(p);
                                        self.cur_dir = self.subtype(p);
                                    }
                                    GLUE_NODE => {
                                        q = self.llink(p);
                                        d = self.width(q);
                                        if self.glue_sign(self.just_box) == STRETCHING {
                                            if self.glue_order(self.just_box) == self.type_(q)
                                                && self.stretch(q) != 0
                                            {
                                                v = 1073741823;
                                            }
                                        } else if self.glue_sign(self.just_box) == SHRINKING {
                                            if self.glue_order(self.just_box) == self.subtype(q)
                                                && self.shrink(q) != 0
                                            {
                                                v = 1073741823;
                                            }
                                        }
                                        if self.subtype(p) >= A_LEADERS {
                                            break 'l40;
                                        }
                                    }
                                    WHATSIT_NODE => {
                                        if self.subtype(p) == 12 || self.subtype(p) == 14 {
                                            d = self.pdf_width(p);
                                        } else {
                                            d = 0;
                                        };
                                    }
                                    _ => {
                                        d = 0;
                                    }
                                };
                                if v < 1073741823 {
                                    v += d;
                                }
                                break 'l45;
                            };
                        };
                        if v < 1073741823 {
                            v += d;
                            w = v;
                        } else {
                            w = 1073741823;
                            break 'l30;
                        };
                    };
                    p = self.link(p);
                }
                if self.texxet_en() {
                    while self.lr_ptr != 0 {
                        self.temp_ptr = self.lr_ptr;
                        self.lr_ptr = self.link(self.temp_ptr);
                        self.set_link(self.temp_ptr, self.avail);
                        self.avail = self.temp_ptr;
                        self.dyn_used -= 1;
                    }
                    if self.lr_problems != 0 {
                        w = 1073741823;
                        self.lr_problems = 0;
                    }
                }
                self.cur_dir = LEFT_TO_RIGHT;
                self.flush_node_list(self.link(4999996));
            };
            if self.par_shape_ptr() == 0 {
                if self.hang_indent() != 0
                    && (self.hang_after() >= 0
                        && self.prev_graf() + 2 > self.hang_after()
                        || self.prev_graf() + 1 < -self.hang_after())
                {
                    l = self.hsize() - (self.hang_indent()).abs();
                    if self.hang_indent() > 0 {
                        s = self.hang_indent();
                    } else {
                        s = 0;
                    };
                } else {
                    l = self.hsize();
                    s = 0;
                };
            } else {
                n = self.info(self.par_shape_ptr());
                if self.prev_graf() + 2 >= n {
                    p = self.par_shape_ptr() + 2 * n;
                } else {
                    p = self.par_shape_ptr() + 2 * (self.prev_graf() + 2);
                };
                s = self.mem[(p - 1) as usize].int();
                l = self.mem[p as usize].int();
            };
            self.push_math(MATH_SHIFT_GROUP);
            self.set_mode(MMODE);
            self.eq_word_define(629062, -1);
            self.eq_word_define(629646, w);
            self.set_lr_box(j);
            if self.etex_ex() {
                self.eq_word_define(629115, x);
            }
            self.eq_word_define(629647, l);
            self.eq_word_define(629648, s);
            if self.every_display() != 0 {
                self.begin_token_list(self.every_display(), EVERY_DISPLAY_TEXT);
            }
            if self.nest_ptr == 1 {
                self.build_page();
            }
        } else {
            self.back_input();
            self.push_math(MATH_SHIFT_GROUP);
            self.eq_word_define(629062, -1);
            if self.every_math() != 0 {
                self.begin_token_list(self.every_math(), EVERY_MATH_TEXT);
            }
        };
    }
    /// When TeX is in display math mode, `cur_group=math_shift_group`,
    /// so it is not necessary for the `start_eq_no` procedure to test for
    /// this condition.
    ///
    /// §1327
    pub fn start_eq_no(&mut self) {
        self.set_saved(0, self.cur_chr);
        self.save_ptr += 1;
        self.push_math(MATH_SHIFT_GROUP);
        self.eq_word_define(629062, -1);
        if self.every_math() != 0 {
            self.begin_token_list(self.every_math(), EVERY_MATH_TEXT);
        }
    }
    /// Recall that the `nucleus`, `subscr`, and `supscr` fields in a noad are
    /// broken down into subfields called `math_type` and either `info` or
    /// `(fam,character)`. The job of `scan_math` is to figure out what to place
    /// in one of these principal fields; it looks at the subformula that
    /// comes next in the input, and places an encoding of that subformula
    /// into a given word of `mem`.
    ///
    /// §1336
    pub fn scan_math(&mut self, mut p: i32) {
        let mut c: i32 = 0;
        'l20_loop: loop {
            loop {
                self.get_x_token();
                if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                    break;
                }
            };
            'l21_loop: loop {
                match self.cur_cmd {
                    LETTER | OTHER_CHAR | CHAR_GIVEN => {
                        c = self.math_code(self.cur_chr);
                        if c == 32768 {
                            self.cur_cs = self.cur_chr + ACTIVE_BASE;
                            self.cur_cmd = self.eq_type(self.cur_cs);
                            self.cur_chr = self.equiv(self.cur_cs);
                            self.x_token();
                            self.back_input();
                            continue 'l20_loop;
                        }
                    }
                    CHAR_NUM => {
                        self.scan_char_num();
                        self.cur_chr = self.cur_val;
                        self.cur_cmd = CHAR_GIVEN;
                        continue 'l21_loop;
                    }
                    MATH_CHAR_NUM => {
                        self.scan_fifteen_bit_int();
                        c = self.cur_val;
                    }
                    MATH_GIVEN => {
                        c = self.cur_chr;
                    }
                    DELIM_NUM => {
                        self.scan_twenty_seven_bit_int();
                        c = self.cur_val / 4096;
                    }
                    _ => {
                        self.back_input();
                        self.scan_left_brace();
                        self.set_saved(0, p);
                        self.save_ptr += 1;
                        self.push_math(MATH_GROUP);
                        return;
                    }
                };
                self.set_link(p, MATH_CHAR);
                self.set_subtype(p, c % 256);
                if c >= 28672 && self.fam_in_range() {
                    self.set_type(p, self.cur_fam());
                } else {
                    self.set_type(p, c / 256 % 16);
                };
                break 'l21_loop;
            };
            break 'l20_loop;
        };
    }
    /// The `set_math_char` procedure creates a new noad appropriate to a given
    /// math code, and appends it to the current mlist. However, if the math code
    /// is sufficiently large, the `cur_chr` is treated as an active character and
    /// nothing is appended.
    ///
    /// §1340
    pub fn set_math_char(&mut self, mut c: i32) {
        let mut p: i32 = 0;
        if c >= 32768 {
            self.cur_cs = self.cur_chr + ACTIVE_BASE;
            self.cur_cmd = self.eq_type(self.cur_cs);
            self.cur_chr = self.equiv(self.cur_cs);
            self.x_token();
            self.back_input();
        } else {
            p = self.new_noad();
            self.set_link(p + 1, MATH_CHAR);
            self.set_subtype(p + 1, c % 256);
            self.set_type(p + 1, c / 256 % 16);
            if c >= 28672 {
                if self.fam_in_range() {
                    self.set_type(p + 1, self.cur_fam());
                }
                self.set_type(p, ORD_NOAD);
            } else {
                self.set_type(p, ORD_NOAD + c / 4096);
            };
            self.set_link(self.tail(), p);
            self.set_tail(p);
        };
    }
    /// §1344
    pub fn math_limit_switch(&mut self) {
        if self.head() != self.tail() {
            if self.type_(self.tail()) == OP_NOAD {
                self.set_subtype(self.tail(), self.cur_chr);
                return;
            }
        }
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(264);
        self.print(1536);
        self.help_ptr = 1;
        self.help_line[0] = 1537;
        self.error();
    }
    /// Delimiter fields of noads are filled in by the `scan_delimiter` routine.
    /// The first parameter of this procedure is the `mem` address where the
    /// delimiter is to be placed; the second tells if this delimiter follows
    /// `\radical` or not.
    ///
    /// §1345
    pub fn scan_delimiter(&mut self, mut p: i32, mut r: bool) {
        if r {
            self.scan_twenty_seven_bit_int();
        } else {
            loop {
                self.get_x_token();
                if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                    break;
                }
            };
            match self.cur_cmd {
                LETTER | OTHER_CHAR => {
                    self.cur_val = self.del_code(self.cur_chr);
                }
                DELIM_NUM => {
                    self.scan_twenty_seven_bit_int();
                }
                _ => {
                    self.cur_val = -1;
                }
            };
        };
        if self.cur_val < 0 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1538);
            self.help_ptr = 6;
            self.help_line[5] = 1539;
            self.help_line[4] = 1540;
            self.help_line[3] = 1541;
            self.help_line[2] = 1542;
            self.help_line[1] = 1543;
            self.help_line[0] = 1544;
            self.back_error();
            self.cur_val = 0;
        }
        self.set_small_fam(p, self.cur_val / 1048576 % 16);
        self.set_small_char(p, self.cur_val / 4096 % 256);
        self.set_large_fam(p, self.cur_val / 256 % 16);
        self.set_large_char(p, self.cur_val % 256);
    }
    /// §1348
    pub fn math_radical(&mut self) {
        self.prev_tail = self.tail();
        let t0 = self.get_node(RADICAL_NOAD_SIZE);
        self.set_link(self.tail(), t0);
        self.set_tail(self.link(self.tail()));
        self.set_type(self.tail(), RADICAL_NOAD);
        self.set_subtype(self.tail(), NORMAL);
        self.mem[(self.tail() + 1) as usize].set_hh(self.empty_field);
        self.mem[(self.tail() + 3) as usize].set_hh(self.empty_field);
        self.mem[(self.tail() + 2) as usize].set_hh(self.empty_field);
        self.scan_delimiter(self.tail() + 4, true);
        self.scan_math(self.tail() + 1);
    }
    /// §1350
    pub fn math_ac(&mut self) {
        if self.cur_cmd == ACCENT {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1545);
            self.print_esc(593);
            self.print(1546);
            self.help_ptr = 2;
            self.help_line[1] = 1547;
            self.help_line[0] = 1548;
            self.error();
        }
        self.prev_tail = self.tail();
        let t0 = self.get_node(ACCENT_NOAD_SIZE);
        self.set_link(self.tail(), t0);
        self.set_tail(self.link(self.tail()));
        self.set_type(self.tail(), ACCENT_NOAD);
        self.set_subtype(self.tail(), NORMAL);
        self.mem[(self.tail() + 1) as usize].set_hh(self.empty_field);
        self.mem[(self.tail() + 3) as usize].set_hh(self.empty_field);
        self.mem[(self.tail() + 2) as usize].set_hh(self.empty_field);
        self.set_link(self.tail() + 4, MATH_CHAR);
        self.scan_fifteen_bit_int();
        self.set_subtype(self.tail() + 4, self.cur_val % 256);
        if self.cur_val >= 28672 && self.fam_in_range() {
            self.set_type(self.tail() + 4, self.cur_fam());
        } else {
            self.set_type(self.tail() + 4, self.cur_val / 256 % 16);
        };
        self.scan_math(self.tail() + 1);
    }
    /// The routine that scans the four mlists of a `\mathchoice` is very
    /// much like the routine that builds discretionary nodes.
    ///
    /// §1357
    pub fn append_choices(&mut self) {
        self.prev_tail = self.tail();
        let t0 = self.new_choice();
        self.set_link(self.tail(), t0);
        self.set_tail(self.link(self.tail()));
        self.save_ptr += 1;
        self.set_saved(-1, 0);
        self.push_math(MATH_CHOICE_GROUP);
        self.scan_left_brace();
    }
    /// At the end of a math formula or subformula, the `fin_mlist` routine is
    /// called upon to return a pointer to the newly completed mlist, and to
    /// pop the nest back to the enclosing semantic level. The parameter to
    /// `fin_mlist`, if not null, points to a `right_noad` that ends the
    /// current mlist; this `right_noad` has not yet been appended.
    ///
    /// §1369
    pub fn fin_mlist(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        if self.incompleat_noad() != 0 {
            self.set_link(self.incompleat_noad() + 3, SUB_MLIST);
            self.set_info(self.incompleat_noad() + 3, self.link(self.head()));
            if p == 0 {
                q = self.incompleat_noad();
            } else {
                q = self.info(self.incompleat_noad() + 2);
                if self.type_(q) != LEFT_NOAD || self.delim_ptr() == 0 {
                    self.confusion(1275);
                }
                self.set_info(
                    self.incompleat_noad() + 2,
                    self.link(self.delim_ptr()),
                );
                self.set_link(self.delim_ptr(), self.incompleat_noad());
                self.set_link(self.incompleat_noad(), p);
            };
        } else {
            self.set_link(self.tail(), p);
            q = self.link(self.head());
        };
        self.pop_nest();
        ret = q;
        ret
    }
    /// §1359
    pub fn build_choices(&mut self) {
        let mut p: i32 = 0;
        self.unsave();
        p = self.fin_mlist(0);
        match self.saved(-1) {
            0 => {
                self.set_display_mlist(self.tail(), p);
            }
            1 => {
                self.set_text_mlist(self.tail(), p);
            }
            2 => {
                self.set_script_mlist(self.tail(), p);
            }
            3 => {
                self.set_script_script_mlist(self.tail(), p);
                self.save_ptr -= 1;
                return;
            }
            _ => {}
        };
        self.set_saved(-1, self.saved(-1) + 1);
        self.push_math(MATH_CHOICE_GROUP);
        self.scan_left_brace();
    }
    /// §1361
    pub fn sub_sup(&mut self) {
        let mut t: i32 = 0;
        let mut p: i32 = 0;
        t = EMPTY;
        p = 0;
        if self.tail() != self.head() {
            if self.type_(self.tail()) >= ORD_NOAD
                && self.type_(self.tail()) < LEFT_NOAD
            {
                p = self.tail() + 2 + self.cur_cmd - SUP_MARK;
                t = self.link(p);
            }
        }
        if p == 0 || t != EMPTY {
            self.prev_tail = self.tail();
            let t0 = self.new_noad();
            self.set_link(self.tail(), t0);
            self.set_tail(self.link(self.tail()));
            p = self.tail() + 2 + self.cur_cmd - SUP_MARK;
            if t != EMPTY {
                if self.cur_cmd == SUP_MARK {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1549);
                    self.help_ptr = 1;
                    self.help_line[0] = 1550;
                } else {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1551);
                    self.help_ptr = 1;
                    self.help_line[0] = 1552;
                };
                self.error();
            }
        }
        self.scan_math(p);
    }
    /// §1366
    pub fn math_fraction(&mut self) {
        let mut c: i32 = 0;
        c = self.cur_chr;
        if self.incompleat_noad() != 0 {
            if c >= DELIMITED_CODE {
                self.scan_delimiter(4999987, false);
                self.scan_delimiter(4999987, false);
            }
            if c % DELIMITED_CODE == ABOVE_CODE {
                self.scan_dimen(false, false, false);
            }
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1559);
            self.help_ptr = 3;
            self.help_line[2] = 1560;
            self.help_line[1] = 1561;
            self.help_line[0] = 1562;
            self.error();
        } else {
            let t0 = self.get_node(FRACTION_NOAD_SIZE);
            self.set_incompleat_noad(t0);
            self.set_type(self.incompleat_noad(), FRACTION_NOAD);
            self.set_subtype(self.incompleat_noad(), NORMAL);
            self.set_link(self.incompleat_noad() + 2, SUB_MLIST);
            self.set_info(self.incompleat_noad() + 2, self.link(self.head()));
            self.mem[(self.incompleat_noad() + 3) as usize].set_hh(self.empty_field);
            self.mem[(self.incompleat_noad() + 4) as usize]
                .set_qqqq(self.null_delimiter);
            self.mem[(self.incompleat_noad() + 5) as usize]
                .set_qqqq(self.null_delimiter);
            self.set_link(self.head(), 0);
            self.set_tail(self.head());
            if c >= DELIMITED_CODE {
                self.scan_delimiter(self.incompleat_noad() + 4, false);
                self.scan_delimiter(self.incompleat_noad() + 5, false);
            }
            match c % DELIMITED_CODE {
                ABOVE_CODE => {
                    self.scan_dimen(false, false, false);
                    self.set_width(self.incompleat_noad(), self.cur_val);
                }
                OVER_CODE => {
                    self.set_width(self.incompleat_noad(), 1073741824);
                }
                ATOP_CODE => {
                    self.set_width(self.incompleat_noad(), 0);
                }
                _ => {}
            };
        };
    }
    /// §1376
    pub fn math_left_right(&mut self) {
        let mut t: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        t = self.cur_chr;
        if t != LEFT_NOAD && self.cur_group != MATH_LEFT_GROUP {
            if self.cur_group == MATH_SHIFT_GROUP {
                self.scan_delimiter(4999987, false);
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(922);
                if t == 1 {
                    self.print_esc(1276);
                    self.help_ptr = 1;
                    self.help_line[0] = 1563;
                } else {
                    self.print_esc(1275);
                    self.help_ptr = 1;
                    self.help_line[0] = 1564;
                };
                self.error();
            } else {
                self.off_save();
            };
        } else {
            p = self.new_noad();
            self.set_type(p, t);
            self.scan_delimiter(p + 1, false);
            if t == 1 {
                self.set_type(p, RIGHT_NOAD);
                self.set_subtype(p, 1);
            }
            if t == LEFT_NOAD {
                q = p;
            } else {
                q = self.fin_mlist(p);
                self.unsave();
            };
            if t != RIGHT_NOAD {
                self.push_math(MATH_LEFT_GROUP);
                self.set_link(self.head(), q);
                self.set_tail(p);
                self.set_delim_ptr(p);
            } else {
                self.prev_tail = self.tail();
                let t0 = self.new_noad();
                self.set_link(self.tail(), t0);
                self.set_tail(self.link(self.tail()));
                self.set_type(self.tail(), INNER_NOAD);
                self.set_link(self.tail() + 1, SUB_MLIST);
                self.set_info(self.tail() + 1, q);
            };
        };
    }
    /// §1379
    pub fn after_math(&mut self) {
        let mut l: bool = false;
        let mut danger: bool = false;
        let mut m: i32 = 0;
        let mut p: i32 = 0;
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut w: i32 = 0;
        let mut z: i32 = 0;
        let mut e: i32 = 0;
        let mut q: i32 = 0;
        let mut d: i32 = 0;
        let mut s: i32 = 0;
        let mut g1: i32 = 0;
        let mut g2: i32 = 0;
        let mut r: i32 = 0;
        let mut t: i32 = 0;
        let mut pre_t: i32 = 0;
        let mut j: i32 = 0;
        danger = false;
        if self.mode() == MMODE {
            j = self.lr_box();
        }
        if self.font_params[self.fam_fnt(2) as usize] < TOTAL_MATHSY_PARAMS
            || self.font_params[self.fam_fnt(18) as usize] < TOTAL_MATHSY_PARAMS
            || self.font_params[self.fam_fnt(34) as usize] < TOTAL_MATHSY_PARAMS
        {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1565);
            self.help_ptr = 3;
            self.help_line[2] = 1566;
            self.help_line[1] = 1567;
            self.help_line[0] = 1568;
            self.error();
            self.flush_math();
            danger = true;
        } else if self.font_params[self.fam_fnt(3) as usize] < TOTAL_MATHEX_PARAMS
            || self.font_params[self.fam_fnt(19) as usize] < TOTAL_MATHEX_PARAMS
            || self.font_params[self.fam_fnt(35) as usize] < TOTAL_MATHEX_PARAMS
        {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1569);
            self.help_ptr = 3;
            self.help_line[2] = 1570;
            self.help_line[1] = 1571;
            self.help_line[0] = 1572;
            self.error();
            self.flush_math();
            danger = true;
        }
        m = self.mode();
        l = false;
        p = self.fin_mlist(0);
        if self.mode() == -m {
            self.get_x_token();
            if self.cur_cmd != MATH_SHIFT {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1573);
                self.help_ptr = 2;
                self.help_line[1] = 1574;
                self.help_line[0] = 1575;
                self.back_error();
            }
            self.cur_mlist = p;
            self.cur_style = TEXT_STYLE;
            self.mlist_penalties = false;
            self.mlist_to_hlist();
            a = self.hpack(self.link(4999996), 0, ADDITIONAL);
            self.set_subtype(a, 2);
            self.unsave();
            self.save_ptr -= 1;
            if self.saved(0) == 1 {
                l = true;
            }
            danger = false;
            if self.mode() == MMODE {
                j = self.lr_box();
            }
            if self.font_params[self.fam_fnt(2) as usize] < TOTAL_MATHSY_PARAMS
                || self.font_params[self.fam_fnt(18) as usize] < TOTAL_MATHSY_PARAMS
                || self.font_params[self.fam_fnt(34) as usize] < TOTAL_MATHSY_PARAMS
            {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1565);
                self.help_ptr = 3;
                self.help_line[2] = 1566;
                self.help_line[1] = 1567;
                self.help_line[0] = 1568;
                self.error();
                self.flush_math();
                danger = true;
            } else if self.font_params[self.fam_fnt(3) as usize]
                < TOTAL_MATHEX_PARAMS
                || self.font_params[self.fam_fnt(19) as usize] < TOTAL_MATHEX_PARAMS
                || self.font_params[self.fam_fnt(35) as usize] < TOTAL_MATHEX_PARAMS
            {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1569);
                self.help_ptr = 3;
                self.help_line[2] = 1570;
                self.help_line[1] = 1571;
                self.help_line[0] = 1572;
                self.error();
                self.flush_math();
                danger = true;
            }
            m = self.mode();
            p = self.fin_mlist(0);
        } else {
            a = 0;
        };
        if m < 0 {
            self.prev_tail = self.tail();
            let t0 = self.new_math(self.math_surround(), BEFORE);
            self.set_link(self.tail(), t0);
            self.set_tail(self.link(self.tail()));
            self.cur_mlist = p;
            self.cur_style = TEXT_STYLE;
            self.mlist_penalties = self.mode() > 0;
            self.mlist_to_hlist();
            self.set_link(self.tail(), self.link(4999996));
            while self.link(self.tail()) != 0 {
                self.set_tail(self.link(self.tail()));
            }
            self.prev_tail = self.tail();
            let t1 = self.new_math(self.math_surround(), AFTER);
            self.set_link(self.tail(), t1);
            self.set_tail(self.link(self.tail()));
            self.set_space_factor(1000);
            self.unsave();
        } else {
            if a == 0 {
                self.get_x_token();
                if self.cur_cmd != MATH_SHIFT {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1573);
                    self.help_ptr = 2;
                    self.help_line[1] = 1574;
                    self.help_line[0] = 1575;
                    self.back_error();
                }
            }
            self.cur_mlist = p;
            self.cur_style = DISPLAY_STYLE;
            self.mlist_penalties = false;
            self.mlist_to_hlist();
            p = self.link(4999996);
            self.adjust_tail = 4999994;
            self.pre_adjust_tail = 4999985;
            b = self.hpack(p, 0, ADDITIONAL);
            p = self.list_ptr(b);
            t = self.adjust_tail;
            self.adjust_tail = 0;
            pre_t = self.pre_adjust_tail;
            self.pre_adjust_tail = 0;
            w = self.width(b);
            z = self.display_width();
            s = self.display_indent();
            if self.pre_display_direction() < 0 {
                s = -s - z;
            }
            if a == 0 || danger {
                e = 0;
                q = 0;
            } else {
                e = self.width(a);
                q = e
                    + self
                        .font_info[(6 + self.param_base[self.fam_fnt(2) as usize])
                            as usize]
                        .int();
            };
            if w + q > z {
                if e != 0
                    && (w - self.total_shrink[0] + q <= z
                        || self.total_shrink[1] != 0 || self.total_shrink[2] != 0
                        || self.total_shrink[3] != 0)
                {
                    self.free_node(b, BOX_NODE_SIZE);
                    b = self.hpack(p, z - q, EXACTLY);
                } else {
                    e = 0;
                    if w > z {
                        self.free_node(b, BOX_NODE_SIZE);
                        b = self.hpack(p, z, EXACTLY);
                    }
                };
                w = self.width(b);
            }
            self.set_subtype(b, 2);
            d = self.half(z - w);
            if e > 0 && d < 2 * e {
                d = self.half(z - w - e);
                if p != 0 {
                    if !self.is_char_node(p) {
                        if self.type_(p) == GLUE_NODE {
                            d = 0;
                        }
                    }
                }
            }
            self.prev_tail = self.tail();
            let t2 = self.new_penalty(self.pre_display_penalty());
            self.set_link(self.tail(), t2);
            self.set_tail(self.link(self.tail()));
            if d + s <= self.pre_display_size() || l {
                g1 = ABOVE_DISPLAY_SKIP_CODE;
                g2 = BELOW_DISPLAY_SKIP_CODE;
            } else {
                g1 = ABOVE_DISPLAY_SHORT_SKIP_CODE;
                g2 = BELOW_DISPLAY_SHORT_SKIP_CODE;
            };
            if l && e == 0 {
                self.app_display(j, a, 0);
                self.prev_tail = self.tail();
                let t3 = self.new_penalty(INF_PENALTY);
                self.set_link(self.tail(), t3);
                self.set_tail(self.link(self.tail()));
            } else {
                self.prev_tail = self.tail();
                let t4 = self.new_param_glue(g1);
                self.set_link(self.tail(), t4);
                self.set_tail(self.link(self.tail()));
            };
            if e != 0 {
                r = self.new_kern(z - w - e - d);
                if l {
                    self.set_link(a, r);
                    self.set_link(r, b);
                    b = a;
                    d = 0;
                } else {
                    self.set_link(b, r);
                    self.set_link(r, a);
                };
                b = self.hpack(b, 0, ADDITIONAL);
            }
            self.app_display(j, b, d);
            if a != 0 && e == 0 && !l {
                self.prev_tail = self.tail();
                let t5 = self.new_penalty(INF_PENALTY);
                self.set_link(self.tail(), t5);
                self.set_tail(self.link(self.tail()));
                self.app_display(j, a, z - self.width(a));
                g2 = 0;
            }
            if t != 4999994 {
                self.set_link(self.tail(), self.link(4999994));
                self.set_tail(t);
            }
            if pre_t != 4999985 {
                self.set_link(self.tail(), self.link(4999985));
                self.set_tail(pre_t);
            }
            self.prev_tail = self.tail();
            let t6 = self.new_penalty(self.post_display_penalty());
            self.set_link(self.tail(), t6);
            self.set_tail(self.link(self.tail()));
            if g2 > 0 {
                self.prev_tail = self.tail();
                let t7 = self.new_param_glue(g2);
                self.set_link(self.tail(), t7);
                self.set_tail(self.link(self.tail()));
            }
            self.flush_node_list(j);
            self.resume_after_display();
        };
    }
    /// §1385
    pub fn resume_after_display(&mut self) {
        if self.cur_group != MATH_SHIFT_GROUP {
            self.confusion(1576);
        }
        self.unsave();
        self.set_prev_graf(self.prev_graf() + 3);
        self.push_nest();
        self.set_mode(HMODE);
        self.set_space_factor(1000);
        if self.language() <= 0 {
            self.cur_lang = 0;
        } else if self.language() > 255 {
            self.cur_lang = 0;
        } else {
            self.cur_lang = self.language();
        };
        self.set_clang(self.cur_lang);
        let t0 = (self.norm_min(self.left_hyphen_min()) * 64
            + self.norm_min(self.right_hyphen_min())) * 65536 + self.cur_lang;
        self.set_prev_graf(t0);
        self.get_x_token();
        if self.cur_cmd != SPACER {
            self.back_input();
        }
        if self.nest_ptr == 1 {
            self.build_page();
        }
    }
}
