//! Building formulas.
//!
//! Methods of [`Tex`]:
//!
//! - [`push_math`](crate::Tex::push_math): The routines that TeX uses to create mlists are similar to those we have just seen for the generation of hlists and vlists.
//! - [`init_math`](crate::Tex::init_math)
//! - [`start_eq_no`](crate::Tex::start_eq_no): When TeX is in display math mode, `cur_group=math_shift_group`, so it is not necessary for the `start_eq_no` procedure to test for this condition.
//! - [`scan_math`](crate::Tex::scan_math): Recall that the `nucleus`, `subscr`, and `supscr` fields in a noad are broken down into subfields called `math_type` and either `info` or `(fam,character)`.
//! - [`set_math_char`](crate::Tex::set_math_char): The `set_math_char` procedure creates a new noad appropriate to a given math code, and appends it to the current mlist.
//! - [`math_limit_switch`](crate::Tex::math_limit_switch)
//! - [`scan_delimiter`](crate::Tex::scan_delimiter): Delimiter fields of noads are filled in by the `scan_delimiter` routine.
//! - [`math_radical`](crate::Tex::math_radical)
//! - [`math_ac`](crate::Tex::math_ac)
//! - [`append_choices`](crate::Tex::append_choices): The routine that scans the four mlists of a `\mathchoice` is very much like the routine that builds discretionary nodes.
//! - [`build_choices`](crate::Tex::build_choices)
//! - [`sub_sup`](crate::Tex::sub_sup)
//! - [`math_fraction`](crate::Tex::math_fraction)
//! - [`math_left_right`](crate::Tex::math_left_right)
//! - [`after_math`](crate::Tex::after_math)
//! - [`resume_after_display`](crate::Tex::resume_after_display)
//!
//! # Building math lists
//!
//! Part 48 of the book, §1321 to §1392.
//!
//! ## §1322
//!
//! We get into math mode from horizontal mode when a ‘`$`’ (i.e., a
//! [`math_shift`] character) is scanned. We must check to see whether this
//! ‘`$`’ is immediately followed by another, in case display math mode is
//! called for.
//!
//! ## §1325
//!
//! We get into ordinary math mode from display math mode when ‘`\eqno`’ or
//! ‘`\leqno`’ appears. In such cases [`cur_chr`] will be 0 or 1, respectively;
//! the value of [`cur_chr`] is placed onto [`save_stack`] for safe keeping.
//!
//! ## §1330
//!
//! When we enter display math mode, we need to call [`line_break`] to
//! process the partial paragraph that has just been interrupted by the
//! display. Then we can set the proper values of [`display_width`] and
//! [`display_indent`] and [`pre_display_size`].
//!
//! ## §1333
//!
//! We need to be careful that `w`, `v`, and `d` do not depend on any [`glue_set`]
//! values, since such values are subject to system-dependent rounding.
//! System-dependent numbers are not allowed to infiltrate parameters like
//! [`pre_display_size`], since TeX82 is supposed to make the same decisions on all
//! machines.
//!
//! ## §1334
//!
//! A displayed equation is considered to be three lines long, so we
//! calculate the length and offset of line number `prev_graf+2`.
//!
//! ## §1335
//!
//! Subformulas of math formulas cause a new level of math mode to be entered,
//! on the semantic nest as well as the save stack. These subformulas arise in
//! several ways: (1) A left brace by itself indicates the beginning of a
//! subformula that will be put into a box, thereby freezing its glue and
//! preventing line breaks. (2) A subscript or superscript is treated as a
//! subformula if it is not a single character; the same applies to
//! the nucleus of things like `\underline`. (3) The `\left` primitive
//! initiates a subformula that will be terminated by a matching `\right`.
//! The group codes placed on [`save_stack`] in these three cases are
//! [`math_group`], [`math_group`], and [`math_left_group`], respectively.
//!
//! Here is the code that handles case (1); the other cases are not quite as
//! trivial, so we shall consider them later.
//!
//! ## §1337
//!
//! An active character that is an [`outer_call`] is allowed here.
//!
//! ## §1338
//!
//! The pointer `p` is placed on [`save_stack`] while a complex subformula
//! is being scanned.
//!
//! ## §1339
//!
//! The simplest math formula is, of course, ‘`$ $`’, when no noads are
//! generated. The next simplest cases involve a single character, e.g.,
//! ‘`$x$`’. Even though such cases may not seem to be very interesting,
//! the reader can perhaps understand how happy the author was when ‘`$x$`’
//! was first properly typeset by TeX. The code in this section was used.
//!
//! ## §1341
//!
//! Primitive math operators like `\mathop` and `\underline` are given
//! the command code [`math_comp`], supplemented by the noad type that they
//! generate.
//!
//! ## §1354
//!
//! The routine that inserts a [`style_node`] holds no surprises.
//!
//! ## §1360
//!
//! Subscripts and superscripts are attached to the previous nucleus by the
//! action procedure called [`sub_sup`]. We use the facts that `sub_mark=sup_mark+1`
//! and `subscr(p)=supscr(p)+1`.
//!
//! ## §1363
//!
//! An operation like ‘`\over`’ causes the current mlist to go into a
//! state of suspended animation: [`incompleat_noad`] points to a [`fraction_noad`]
//! that contains the mlist-so-far as its numerator, while the denominator
//! is yet to come. Finally when the mlist is finished, the denominator will
//! go into the incompleat fraction noad, and that noad will become the
//! whole formula, unless it is surrounded by ‘`\left`’ and ‘`\right`’
//! delimiters.
//!
//! ## §1371
//!
//! Now at last we’re ready to see what happens when a right brace occurs
//! in a math formula. Two special cases are simplified here: Braces are effectively
//! removed when they surround a single Ord without sub/superscripts, or when they
//! surround an accent that is the nucleus of an Ord atom.
//!
//! ## §1373
//!
//! We have dealt with all constructions of math mode except ‘`\left`’ and
//! ‘`\right`’, so the picture is completed by the following sections of
//! the program.
//!
//! ## §1378
//!
//! Here is the only way out of math mode.
//!
//! ## §1381
//!
//! The [`unsave`] is done after everything else here; hence an appearance of
//! ‘`\mathsurround`’ inside of ‘`$...$`’ affects the spacing at these
//! particular `$`’s. This is consistent with the conventions of
//! ‘`$$...$$`’, since ‘`\abovedisplayskip`’ inside a display affects the
//! space above that display.
//!
//! ## §1382
//!
//! TeX gets to the following part of the program when the first ‘`$`’ ending
//! a display has been scanned.
//!
//! ## §1383
//!
//! We have saved the worst for last: The fussiest part of math mode processing
//! occurs when a displayed formula is being centered and placed with an optional
//! equation number.
//!
//! ## §1384
//!
//! At this time `p` points to the mlist for the formula; `a` is either
//! `null` or it points to a box containing the equation number; and we are in
//! vertical mode (or internal vertical mode).
//!
//! ## §1386
//!
//! The user can force the equation number to go on a separate line
//! by causing its width to be zero.
//!
//! ## §1387
//!
//! We try first to center the display without regard to the existence of
//! the equation number. If that would make it too close (where “too close”
//! means that the space between display and equation number is less than the
//! width of the equation number), we either center it in the remaining space
//! or move it as far from the equation number as possible. The latter alternative
//! is taken only if the display begins with glue, since we assume that the
//! user put glue there to control the spacing precisely.
//!
//! ## §1388
//!
//! If the equation number is set on a line by itself, either before or
//! after the formula, we append an infinite penalty so that no page break will
//! separate the display from its number; and we use the same size and
//! displacement for all three potential lines of the display, even though
//! ‘`\parshape`’ may specify them differently.
//!
//! ## §1391
//!
//! When `\halign` appears in a display, the alignment routines operate
//! essentially as they do in vertical mode. Then the following program is
//! activated, with `p` and `q` pointing to the beginning and end of the
//! resulting list, and with `aux_save` holding the [`prev_depth`] value.
//!
//! [`cur_chr`]: field@crate::input::Input::cur_chr
//! [`display_indent`]: crate::equivalents::Equivalents::display_indent
//! [`display_width`]: crate::equivalents::Equivalents::display_width
//! [`fraction_noad`]: crate::math::FRACTION_NOAD
//! [`glue_set`]: crate::memory::Memory::glue_set
//! [`incompleat_noad`]: crate::modes::SemanticNest::incompleat_noad
//! [`line_break`]: crate::Tex::line_break
//! [`math_comp`]: crate::commands::MATH_COMP
//! [`math_group`]: crate::equivalents::groups::MATH_GROUP
//! [`math_left_group`]: crate::equivalents::groups::MATH_LEFT_GROUP
//! [`math_shift`]: crate::commands::MATH_SHIFT
//! [`outer_call`]: crate::commands::OUTER_CALL
//! [`pre_display_size`]: crate::equivalents::Equivalents::pre_display_size
//! [`prev_depth`]: crate::modes::SemanticNest::prev_depth
//! [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
//! [`style_node`]: crate::math::STYLE_NODE
//! [`sub_sup`]: crate::Tex::sub_sup
//! [`unsave`]: crate::Tex::unsave

use crate::Tex;
use crate::config::{EMPTY, MEM_BOT};
use crate::strings::StrNumber;
use crate::arith::{Scaled, half};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::*;
use crate::commands::{
    ACCENT, CHAR_GIVEN, CHAR_NUM, DELIM_NUM, LETTER, MATH_CHAR_NUM, MATH_GIVEN, MATH_SHIFT,
    OTHER_CHAR, RELAX, SPACER, SUP_MARK,
};
use crate::modes::{HMODE, MMODE, SemanticNest};
use crate::equivalents::{
    ABOVE_DISPLAY_SHORT_SKIP_CODE, ABOVE_DISPLAY_SKIP_CODE, ACTIVE_BASE,
    BELOW_DISPLAY_SHORT_SKIP_CODE, BELOW_DISPLAY_SKIP_CODE, Equivalents, LEFT_SKIP_CODE,
    RIGHT_SKIP_CODE,
};
use crate::equivalents::groups::{
    GroupCode, MATH_CHOICE_GROUP, MATH_GROUP, MATH_LEFT_GROUP, MATH_SHIFT_GROUP,
};
use crate::input::{EVERY_DISPLAY_TEXT, EVERY_MATH_TEXT};
use crate::fonts::{InternalFontNumber, QUAD_CODE};
use crate::dvi::ship::{LEFT_TO_RIGHT, RIGHT_TO_LEFT};
use crate::build::norm_min;
use crate::build::pack::{ADDITIONAL, EXACTLY};
use crate::math::*;
use crate::math::params::{TOTAL_MATHEX_PARAMS, TOTAL_MATHSY_PARAMS};
use crate::math::typeset::CurStyle;
use crate::etex::EDGE_NODE;
use pascal_rt::odd;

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

impl Equivalents {
    /// §1336
    pub fn fam_in_range(&self) -> bool {
        self.cur_fam() >= 0 && self.cur_fam() < 16
    }
}

impl Memory {
    /// At the end of a math formula or subformula, the `fin_mlist` routine is
    /// called upon to return a pointer to the newly completed mlist, and to
    /// pop the nest back to the enclosing semantic level. The parameter to
    /// `fin_mlist`, if not null, points to a [`right_noad`] that ends the
    /// current mlist; this [`right_noad`] has not yet been appended.
    ///
    /// §1369
    ///
    /// [`right_noad`]: crate::math::RIGHT_NOAD
    pub fn fin_mlist(
        &mut self,
        mut p: Pointer,
        modes: &mut SemanticNest,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        if modes.incompleat_noad() != 0 {
            self.set_link(modes.incompleat_noad() + 3, Pointer(SUB_MLIST));
            self.set_info(modes.incompleat_noad() + 3, self.link(modes.head()).0);
            if p == 0 {
                q = modes.incompleat_noad();
            } else {
                q = Pointer(self.info(modes.incompleat_noad() + 2));
                if self.type_(q) != LEFT_NOAD || modes.delim_ptr() == 0 {
                    return Err(Exit::Confusion(StrNumber(1275)));
                }
                self.set_info(
                    modes.incompleat_noad() + 2,
                    self.link(modes.delim_ptr()).0,
                );
                self.set_link(modes.delim_ptr(), modes.incompleat_noad());
                self.set_link(modes.incompleat_noad(), p);
            };
        } else {
            self.set_link(modes.tail(), p);
            q = self.link(modes.head());
        };
        modes.pop_nest(self);
        ret = q;
        Ok(ret)
    }
}

/// # Building formulas
///
/// See [`math::build`](crate::math::build).
impl Tex {
    /// The routines that TeX uses to create mlists are similar to those we have
    /// just seen for the generation of hlists and vlists. But it is necessary to
    /// make “noads” as well as nodes, so the reader should review the
    /// discussion of math mode data structures before trying to make sense out of
    /// the following program.
    ///
    /// Here is a little routine that needs to be done whenever a subformula
    /// is about to be processed. The parameter is a code like [`math_group`].
    ///
    /// §1321
    ///
    /// [`math_group`]: crate::equivalents::groups::MATH_GROUP
    pub fn push_math(&mut self, mut c: GroupCode) -> Result<(), Exit> {
        self.push_nest()?;
        self.modes.set_mode(-207);
        self.modes.set_incompleat_noad(Pointer(0));
        self.new_save_level(c)?;
        Ok(())
    }

    /// §1323
    pub fn init_math(&mut self) -> Result<(), Exit> {
        let mut w: Scaled = Scaled(0);
        let mut j: Pointer = Pointer(0);
        let mut x: i32 = 0;
        let mut l: Scaled = Scaled(0);
        let mut s: Scaled = Scaled(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut n: i32 = 0;
        let mut v: Scaled = Scaled(0);
        let mut d: Scaled = Scaled(0);
        self.get_token()?;
        if self.input.cur_cmd == MATH_SHIFT && self.modes.mode() > 0 {
            j = Pointer(0);
            w = Scaled(-1073741823);
            if self.modes.head() == self.modes.tail() {
                self.modes.pop_nest(&mut self.memory);
                if self.modes.lr_save() == 0 {
                    x = 0;
                } else if self.memory.info(self.modes.lr_save()) >= R_CODE {
                    x = -1;
                } else {
                    x = 1;
                };
            } else {
                self.line_break(true)?;
                if self.etex.etex_ex() {
                    if self.equivalents.right_skip() == MEM_BOT {
                        j = self.new_kern(Scaled(0))?;
                    } else {
                        j = self.new_param_glue(RIGHT_SKIP_CODE)?;
                    };
                    if self.equivalents.left_skip() == MEM_BOT {
                        p = self.new_kern(Scaled(0))?;
                    } else {
                        p = self.new_param_glue(LEFT_SKIP_CODE)?;
                    };
                    self.memory.set_link(p, j);
                    j = self.new_null_box()?;
                    self.memory
                        .set_width(j, self.memory.width(self.line_breaker.just_box));
                    self.memory
                        .set_shift_amount(
                            j,
                            self.memory.shift_amount(self.line_breaker.just_box),
                        );
                    self.memory.set_list_ptr(j, p);
                    self.memory
                        .set_glue_order(
                            j,
                            self.memory.glue_order(self.line_breaker.just_box),
                        );
                    self.memory
                        .set_glue_sign(
                            j,
                            self.memory.glue_sign(self.line_breaker.just_box),
                        );
                    self.memory
                        .set_glue_set(
                            j,
                            self.memory.glue_set(self.line_breaker.just_box),
                        );
                }
                v = self.memory.shift_amount(self.line_breaker.just_box);
                if self.modes.lr_save() == 0 {
                    x = 0;
                } else if self.memory.info(self.modes.lr_save()) >= R_CODE {
                    x = -1;
                } else {
                    x = 1;
                };
                if x >= 0 {
                    p = self.memory.list_ptr(self.line_breaker.just_box);
                    self.memory.set_link(Pointer(4999996), Pointer(0));
                } else {
                    v = -v - self.memory.width(self.line_breaker.just_box);
                    p = self.new_math(Scaled(0), BEGIN_L_CODE)?;
                    self.memory.set_link(Pointer(4999996), p);
                    let t0 = self.memory.list_ptr(self.line_breaker.just_box);
                    let t1 = p;
                    let t2 = self.new_math(Scaled(0), END_L_CODE)?;
                    self.just_copy(t0, t1, t2)?;
                    self.etex.cur_dir = RIGHT_TO_LEFT;
                };
                v
                    += Scaled(
                        2
                            * self
                                .fonts
                                .font_info[(QUAD_CODE
                                    + self
                                        .fonts
                                        .param_base[self.equivalents.cur_font().index()]) as usize]
                                .int(),
                    );
                if self.equivalents.texxet_en() {
                    self.memory.temp_ptr = self.get_avail()?;
                    self.memory.set_info(self.memory.temp_ptr, BEFORE);
                    self.memory.set_link(self.memory.temp_ptr, self.etex.lr_ptr);
                    self.etex.lr_ptr = self.memory.temp_ptr;
                }
                'l30: while p != 0 {
                    'l45: {
                        'l40: {
                            'l21_loop: loop {
                                if self.memory.is_char_node(p) {
                                    f = InternalFontNumber(self.memory.type_(p).0);
                                    d = Scaled(
                                        self
                                            .fonts
                                            .font_info[(self.fonts.width_base[f.index()]
                                                + self
                                                    .fonts
                                                    .font_info[(self.fonts.char_base[f.index()]
                                                        + self.memory.subtype(p)) as usize]
                                                    .qqqq_b0()) as usize]
                                            .int(),
                                    );
                                    break 'l40;
                                }
                                match self.memory.type_(p) {
                                    HLIST_NODE | VLIST_NODE | RULE_NODE => {
                                        d = self.memory.width(p);
                                        break 'l40;
                                    }
                                    LIGATURE_NODE => {
                                        self.memory.mem[4999987] = self.memory.mem[(p + 1).index()];
                                        self.memory.set_link(Pointer(4999987), self.memory.link(p));
                                        p = Pointer(4999987);
                                        continue 'l21_loop;
                                    }
                                    MARGIN_KERN_NODE => {
                                        d = self.memory.width(p);
                                    }
                                    KERN_NODE => {
                                        d = self.memory.width(p);
                                    }
                                    MATH_NODE => {
                                        d = self.memory.width(p);
                                        if self.equivalents.texxet_en() {
                                            if odd(self.memory.subtype(p)) {
                                                if self.memory.info(self.etex.lr_ptr)
                                                    == self.memory.end_lr_type(p)
                                                {
                                                    self.memory.temp_ptr = self.etex.lr_ptr;
                                                    self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                                                    self.memory
                                                        .set_link(self.memory.temp_ptr, self.memory.avail);
                                                    self.memory.avail = self.memory.temp_ptr;
                                                    self.memory.dyn_used -= 1;
                                                } else if self.memory.subtype(p) > L_CODE {
                                                    w = Scaled(1073741823);
                                                    break 'l30;
                                                }
                                            } else {
                                                self.memory.temp_ptr = self.get_avail()?;
                                                self.memory
                                                    .set_info(self.memory.temp_ptr, self.memory.end_lr_type(p));
                                                self.memory
                                                    .set_link(self.memory.temp_ptr, self.etex.lr_ptr);
                                                self.etex.lr_ptr = self.memory.temp_ptr;
                                                if self.memory.lr_dir(p) != self.etex.cur_dir {
                                                    self.just_reverse(p)?;
                                                    p = Pointer(4999996);
                                                }
                                            };
                                        } else if self.memory.subtype(p) >= L_CODE {
                                            w = Scaled(1073741823);
                                            break 'l30;
                                        }
                                    }
                                    EDGE_NODE => {
                                        d = self.memory.width(p);
                                        self.etex.cur_dir = self.memory.subtype(p);
                                    }
                                    GLUE_NODE => {
                                        q = self.memory.llink(p);
                                        d = self.memory.width(q);
                                        if self.memory.glue_sign(self.line_breaker.just_box)
                                            == STRETCHING
                                        {
                                            if self.memory.glue_order(self.line_breaker.just_box)
                                                == self.memory.type_(q).0 && self.memory.stretch(q) != 0
                                            {
                                                v = Scaled(1073741823);
                                            }
                                        } else if self.memory.glue_sign(self.line_breaker.just_box)
                                            == SHRINKING
                                        {
                                            if self.memory.glue_order(self.line_breaker.just_box)
                                                == self.memory.subtype(q) && self.memory.shrink(q) != 0
                                            {
                                                v = Scaled(1073741823);
                                            }
                                        }
                                        if self.memory.subtype(p) >= A_LEADERS {
                                            break 'l40;
                                        }
                                    }
                                    WHATSIT_NODE => {
                                        if self.memory.subtype(p) == 12
                                            || self.memory.subtype(p) == 14
                                        {
                                            d = self.memory.pdf_width(p);
                                        } else {
                                            d = Scaled(0);
                                        };
                                    }
                                    _ => {
                                        d = Scaled(0);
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
                            w = Scaled(1073741823);
                            break 'l30;
                        };
                    };
                    p = self.memory.link(p);
                }
                if self.equivalents.texxet_en() {
                    while self.etex.lr_ptr != 0 {
                        self.memory.temp_ptr = self.etex.lr_ptr;
                        self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                        self.memory.set_link(self.memory.temp_ptr, self.memory.avail);
                        self.memory.avail = self.memory.temp_ptr;
                        self.memory.dyn_used -= 1;
                    }
                    if self.etex.lr_problems != 0 {
                        w = Scaled(1073741823);
                        self.etex.lr_problems = 0;
                    }
                }
                self.etex.cur_dir = LEFT_TO_RIGHT;
                self.memory.flush_node_list(self.memory.link(Pointer(4999996)))?;
            };
            if self.equivalents.par_shape_ptr() == 0 {
                if self.equivalents.hang_indent() != 0
                    && (self.equivalents.hang_after() >= 0
                        && self.modes.prev_graf() + 2 > self.equivalents.hang_after()
                        || self.modes.prev_graf() + 1 < -self.equivalents.hang_after())
                {
                    l = self.equivalents.hsize()
                        - (self.equivalents.hang_indent()).abs();
                    if self.equivalents.hang_indent() > 0 {
                        s = self.equivalents.hang_indent();
                    } else {
                        s = Scaled(0);
                    };
                } else {
                    l = self.equivalents.hsize();
                    s = Scaled(0);
                };
            } else {
                n = self.memory.info(self.equivalents.par_shape_ptr());
                if self.modes.prev_graf() + 2 >= n {
                    p = self.equivalents.par_shape_ptr() + 2 * n;
                } else {
                    p = self.equivalents.par_shape_ptr()
                        + 2 * (self.modes.prev_graf() + 2);
                };
                s = Scaled(self.memory.mem[(p - 1).index()].int());
                l = Scaled(self.memory.mem[p.index()].int());
            };
            self.push_math(MATH_SHIFT_GROUP)?;
            self.modes.set_mode(MMODE);
            self.eq_word_define(Pointer(629062), -1)?;
            self.eq_word_define(Pointer(629646), w.0)?;
            self.modes.set_lr_box(j);
            if self.etex.etex_ex() {
                self.eq_word_define(Pointer(629115), x)?;
            }
            self.eq_word_define(Pointer(629647), l.0)?;
            self.eq_word_define(Pointer(629648), s.0)?;
            if self.equivalents.every_display() != 0 {
                self.begin_token_list(
                    Pointer(self.equivalents.every_display()),
                    EVERY_DISPLAY_TEXT,
                )?;
            }
            if self.modes.nest_ptr == 1 {
                self.build_page()?;
            }
        } else {
            self.back_input()?;
            self.push_math(MATH_SHIFT_GROUP)?;
            self.eq_word_define(Pointer(629062), -1)?;
            if self.equivalents.every_math() != 0 {
                self.begin_token_list(self.equivalents.every_math(), EVERY_MATH_TEXT)?;
            }
        };
        Ok(())
    }

    /// When TeX is in display math mode, `cur_group=math_shift_group`,
    /// so it is not necessary for the `start_eq_no` procedure to test for
    /// this condition.
    ///
    /// §1327
    pub fn start_eq_no(&mut self) -> Result<(), Exit> {
        self.groups.set_saved(0, self.input.cur_chr);
        self.groups.save_ptr += 1;
        self.push_math(MATH_SHIFT_GROUP)?;
        self.eq_word_define(Pointer(629062), -1)?;
        if self.equivalents.every_math() != 0 {
            self.begin_token_list(self.equivalents.every_math(), EVERY_MATH_TEXT)?;
        }
        Ok(())
    }

    /// Recall that the `nucleus`, `subscr`, and `supscr` fields in a noad are
    /// broken down into subfields called `math_type` and either [`info`] or
    /// `(fam,character)`. The job of `scan_math` is to figure out what to place
    /// in one of these principal fields; it looks at the subformula that
    /// comes next in the input, and places an encoding of that subformula
    /// into a given word of [`mem`].
    ///
    /// §1336
    ///
    /// [`info`]: crate::memory::Memory::info
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn scan_math(&mut self, mut p: Pointer) -> Result<(), Exit> {
        let mut c: i32 = 0;
        'l20_loop: loop {
            loop {
                self.get_x_token()?;
                if self.input.cur_cmd != SPACER && self.input.cur_cmd != RELAX {
                    break;
                }
            };
            'l21_loop: loop {
                match self.input.cur_cmd {
                    LETTER | OTHER_CHAR | CHAR_GIVEN => {
                        c = self.equivalents.math_code(self.input.cur_chr);
                        if c == 32768 {
                            self.input.cur_cs = Pointer(
                                self.input.cur_chr + ACTIVE_BASE,
                            );
                            self.input.cur_cmd = self
                                .equivalents
                                .eq_type(self.input.cur_cs.0);
                            self.input.cur_chr = self
                                .equivalents
                                .equiv(self.input.cur_cs.0);
                            self.x_token()?;
                            self.back_input()?;
                            continue 'l20_loop;
                        }
                    }
                    CHAR_NUM => {
                        self.scan_char_num()?;
                        self.input.cur_chr = self.scanner.cur_val;
                        self.input.cur_cmd = CHAR_GIVEN;
                        continue 'l21_loop;
                    }
                    MATH_CHAR_NUM => {
                        self.scan_fifteen_bit_int()?;
                        c = self.scanner.cur_val;
                    }
                    MATH_GIVEN => {
                        c = self.input.cur_chr;
                    }
                    DELIM_NUM => {
                        self.scan_twenty_seven_bit_int()?;
                        c = self.scanner.cur_val / 4096;
                    }
                    _ => {
                        self.back_input()?;
                        self.scan_left_brace()?;
                        self.groups.set_saved(0, p.0);
                        self.groups.save_ptr += 1;
                        self.push_math(MATH_GROUP)?;
                        return Ok(());
                    }
                };
                self.memory.set_link(p, Pointer(MATH_CHAR));
                self.memory.set_subtype(p, c % 256);
                if c >= 28672 && self.equivalents.fam_in_range() {
                    self.memory.set_type(p, self.equivalents.cur_fam());
                } else {
                    self.memory.set_type(p, Type(c / 256 % 16));
                };
                break 'l21_loop;
            };
            break 'l20_loop;
        };
        Ok(())
    }

    /// The `set_math_char` procedure creates a new noad appropriate to a given
    /// math code, and appends it to the current mlist. However, if the math code
    /// is sufficiently large, the [`cur_chr`] is treated as an active character and
    /// nothing is appended.
    ///
    /// §1340
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    pub fn set_math_char(&mut self, mut c: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        if c >= 32768 {
            self.input.cur_cs = Pointer(self.input.cur_chr + ACTIVE_BASE);
            self.input.cur_cmd = self.equivalents.eq_type(self.input.cur_cs.0);
            self.input.cur_chr = self.equivalents.equiv(self.input.cur_cs.0);
            self.x_token()?;
            self.back_input()?;
        } else {
            p = self.new_noad()?;
            self.memory.set_link(p + 1, Pointer(MATH_CHAR));
            self.memory.set_subtype(p + 1, c % 256);
            self.memory.set_type(p + 1, Type(c / 256 % 16));
            if c >= 28672 {
                if self.equivalents.fam_in_range() {
                    self.memory.set_type(p + 1, self.equivalents.cur_fam());
                }
                self.memory.set_type(p, ORD_NOAD);
            } else {
                self.memory.set_type(p, Type(ORD_NOAD.0 + c / 4096));
            };
            self.memory.set_link(self.modes.tail(), p);
            self.modes.set_tail(p);
        };
        Ok(())
    }

    /// §1344
    pub fn math_limit_switch(&mut self) -> Result<(), Exit> {
        if self.modes.head() != self.modes.tail() {
            if self.memory.type_(self.modes.tail()) == OP_NOAD {
                self.memory.set_subtype(self.modes.tail(), self.input.cur_chr);
                return Ok(());
            }
        }
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
        self.printer.print(1536, &mut self.equivalents, &mut self.strings);
        self.errors.help_ptr = 1;
        self.errors.help_line[0] = StrNumber(1537);
        self.error()?;
        Ok(())
    }

    /// Delimiter fields of noads are filled in by the `scan_delimiter` routine.
    /// The first parameter of this procedure is the [`mem`] address where the
    /// delimiter is to be placed; the second tells if this delimiter follows
    /// `\radical` or not.
    ///
    /// §1345
    ///
    /// [`mem`]: field@crate::memory::Memory::mem
    pub fn scan_delimiter(&mut self, mut p: Pointer, mut r: bool) -> Result<(), Exit> {
        if r {
            self.scan_twenty_seven_bit_int()?;
        } else {
            loop {
                self.get_x_token()?;
                if self.input.cur_cmd != SPACER && self.input.cur_cmd != RELAX {
                    break;
                }
            };
            match self.input.cur_cmd {
                LETTER | OTHER_CHAR => {
                    self.scanner.cur_val = self.equivalents.del_code(self.input.cur_chr);
                }
                DELIM_NUM => {
                    self.scan_twenty_seven_bit_int()?;
                }
                _ => {
                    self.scanner.cur_val = -1;
                }
            };
        };
        if self.scanner.cur_val < 0 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1538, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 6;
            self.errors.help_line[5] = StrNumber(1539);
            self.errors.help_line[4] = StrNumber(1540);
            self.errors.help_line[3] = StrNumber(1541);
            self.errors.help_line[2] = StrNumber(1542);
            self.errors.help_line[1] = StrNumber(1543);
            self.errors.help_line[0] = StrNumber(1544);
            self.back_error()?;
            self.scanner.cur_val = 0;
        }
        self.memory.set_small_fam(p, self.scanner.cur_val / 1048576 % 16);
        self.memory.set_small_char(p, self.scanner.cur_val / 4096 % 256);
        self.memory.set_large_fam(p, self.scanner.cur_val / 256 % 16);
        self.memory.set_large_char(p, self.scanner.cur_val % 256);
        Ok(())
    }

    /// §1348
    pub fn math_radical(&mut self) -> Result<(), Exit> {
        self.modes.prev_tail = self.modes.tail();
        let t0 = self.get_node(RADICAL_NOAD_SIZE)?;
        self.memory.set_link(self.modes.tail(), t0);
        self.modes.set_tail(self.memory.link(self.modes.tail()));
        self.memory.set_type(self.modes.tail(), RADICAL_NOAD);
        self.memory.set_subtype(self.modes.tail(), NORMAL);
        self.memory.mem[(self.modes.tail() + 1).index()].set_hh(self.math.empty_field);
        self.memory.mem[(self.modes.tail() + 3).index()].set_hh(self.math.empty_field);
        self.memory.mem[(self.modes.tail() + 2).index()].set_hh(self.math.empty_field);
        self.scan_delimiter(self.modes.tail() + 4, true)?;
        self.scan_math(self.modes.tail() + 1)?;
        Ok(())
    }

    /// §1350
    pub fn math_ac(&mut self) -> Result<(), Exit> {
        if self.input.cur_cmd == ACCENT {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1545, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_esc(StrNumber(593), &mut self.equivalents, &mut self.strings);
            self.printer.print(1546, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(1547);
            self.errors.help_line[0] = StrNumber(1548);
            self.error()?;
        }
        self.modes.prev_tail = self.modes.tail();
        let t0 = self.get_node(ACCENT_NOAD_SIZE)?;
        self.memory.set_link(self.modes.tail(), t0);
        self.modes.set_tail(self.memory.link(self.modes.tail()));
        self.memory.set_type(self.modes.tail(), ACCENT_NOAD);
        self.memory.set_subtype(self.modes.tail(), NORMAL);
        self.memory.mem[(self.modes.tail() + 1).index()].set_hh(self.math.empty_field);
        self.memory.mem[(self.modes.tail() + 3).index()].set_hh(self.math.empty_field);
        self.memory.mem[(self.modes.tail() + 2).index()].set_hh(self.math.empty_field);
        self.memory.set_link(self.modes.tail() + 4, Pointer(MATH_CHAR));
        self.scan_fifteen_bit_int()?;
        self.memory.set_subtype(self.modes.tail() + 4, self.scanner.cur_val % 256);
        if self.scanner.cur_val >= 28672 && self.equivalents.fam_in_range() {
            self.memory.set_type(self.modes.tail() + 4, self.equivalents.cur_fam());
        } else {
            self.memory
                .set_type(self.modes.tail() + 4, Type(self.scanner.cur_val / 256 % 16));
        };
        self.scan_math(self.modes.tail() + 1)?;
        Ok(())
    }

    /// The routine that scans the four mlists of a `\mathchoice` is very
    /// much like the routine that builds discretionary nodes.
    ///
    /// §1357
    pub fn append_choices(&mut self) -> Result<(), Exit> {
        self.modes.prev_tail = self.modes.tail();
        let t0 = self.new_choice()?;
        self.memory.set_link(self.modes.tail(), t0);
        self.modes.set_tail(self.memory.link(self.modes.tail()));
        self.groups.save_ptr += 1;
        self.groups.set_saved(-1, 0);
        self.push_math(MATH_CHOICE_GROUP)?;
        self.scan_left_brace()?;
        Ok(())
    }

    /// §1359
    pub fn build_choices(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        self.unsave()?;
        p = self.memory.fin_mlist(Pointer(0), &mut self.modes)?;
        match self.groups.saved(-1) {
            0 => {
                self.memory.set_display_mlist(self.modes.tail(), p);
            }
            1 => {
                self.memory.set_text_mlist(self.modes.tail(), p);
            }
            2 => {
                self.memory.set_script_mlist(self.modes.tail(), p);
            }
            3 => {
                self.memory.set_script_script_mlist(self.modes.tail(), p);
                self.groups.save_ptr -= 1;
                return Ok(());
            }
            _ => {}
        };
        self.groups.set_saved(-1, self.groups.saved(-1) + 1);
        self.push_math(MATH_CHOICE_GROUP)?;
        self.scan_left_brace()?;
        Ok(())
    }

    /// §1361
    pub fn sub_sup(&mut self) -> Result<(), Exit> {
        let mut t: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        t = Pointer(EMPTY);
        p = Pointer(0);
        if self.modes.tail() != self.modes.head() {
            if self.memory.type_(self.modes.tail()) >= ORD_NOAD
                && self.memory.type_(self.modes.tail()) < LEFT_NOAD
            {
                p = self.modes.tail() + 2 + self.input.cur_cmd.0 - SUP_MARK.0;
                t = self.memory.link(p);
            }
        }
        if p == 0 || t != EMPTY {
            self.modes.prev_tail = self.modes.tail();
            let t0 = self.new_noad()?;
            self.memory.set_link(self.modes.tail(), t0);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            p = self.modes.tail() + 2 + self.input.cur_cmd.0 - SUP_MARK.0;
            if t != EMPTY {
                if self.input.cur_cmd == SUP_MARK {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1549, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1550);
                } else {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1551, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1552);
                };
                self.error()?;
            }
        }
        self.scan_math(p)?;
        Ok(())
    }

    /// §1366
    pub fn math_fraction(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        c = self.input.cur_chr;
        if self.modes.incompleat_noad() != 0 {
            if c >= DELIMITED_CODE {
                self.scan_delimiter(Pointer(4999987), false)?;
                self.scan_delimiter(Pointer(4999987), false)?;
            }
            if c % DELIMITED_CODE == ABOVE_CODE {
                self.scan_dimen(false, false, false)?;
            }
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1559, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = StrNumber(1560);
            self.errors.help_line[1] = StrNumber(1561);
            self.errors.help_line[0] = StrNumber(1562);
            self.error()?;
        } else {
            let t0 = self.get_node(FRACTION_NOAD_SIZE)?;
            self.modes.set_incompleat_noad(t0);
            self.memory.set_type(self.modes.incompleat_noad(), FRACTION_NOAD);
            self.memory.set_subtype(self.modes.incompleat_noad(), NORMAL);
            self.memory.set_link(self.modes.incompleat_noad() + 2, Pointer(SUB_MLIST));
            self.memory
                .set_info(
                    self.modes.incompleat_noad() + 2,
                    self.memory.link(self.modes.head()).0,
                );
            self.memory
                .mem[(self.modes.incompleat_noad() + 3).index()]
                .set_hh(self.math.empty_field);
            self.memory
                .mem[(self.modes.incompleat_noad() + 4).index()]
                .set_qqqq(self.math.null_delimiter);
            self.memory
                .mem[(self.modes.incompleat_noad() + 5).index()]
                .set_qqqq(self.math.null_delimiter);
            self.memory.set_link(self.modes.head(), Pointer(0));
            self.modes.set_tail(self.modes.head());
            if c >= DELIMITED_CODE {
                self.scan_delimiter(self.modes.incompleat_noad() + 4, false)?;
                self.scan_delimiter(self.modes.incompleat_noad() + 5, false)?;
            }
            match c % DELIMITED_CODE {
                ABOVE_CODE => {
                    self.scan_dimen(false, false, false)?;
                    self.memory
                        .set_width(
                            self.modes.incompleat_noad(),
                            Scaled(self.scanner.cur_val),
                        );
                }
                OVER_CODE => {
                    self.memory
                        .set_width(self.modes.incompleat_noad(), Scaled(1073741824));
                }
                ATOP_CODE => {
                    self.memory.set_width(self.modes.incompleat_noad(), Scaled(0));
                }
                _ => {}
            };
        };
        Ok(())
    }

    /// §1376
    pub fn math_left_right(&mut self) -> Result<(), Exit> {
        let mut t: Type = Type(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        t = Type(self.input.cur_chr);
        if t != LEFT_NOAD && self.groups.cur_group != MATH_LEFT_GROUP {
            if self.groups.cur_group == MATH_SHIFT_GROUP {
                self.scan_delimiter(Pointer(4999987), false)?;
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(922, &mut self.equivalents, &mut self.strings);
                if t == 1 {
                    self.printer
                        .print_esc(
                            StrNumber(1276),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1563);
                } else {
                    self.printer
                        .print_esc(
                            StrNumber(1275),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1564);
                };
                self.error()?;
            } else {
                self.off_save()?;
            };
        } else {
            p = self.new_noad()?;
            self.memory.set_type(p, t);
            self.scan_delimiter(p + 1, false)?;
            if t == 1 {
                self.memory.set_type(p, RIGHT_NOAD);
                self.memory.set_subtype(p, 1);
            }
            if t == LEFT_NOAD {
                q = p;
            } else {
                q = self.memory.fin_mlist(p, &mut self.modes)?;
                self.unsave()?;
            };
            if t != RIGHT_NOAD {
                self.push_math(MATH_LEFT_GROUP)?;
                self.memory.set_link(self.modes.head(), q);
                self.modes.set_tail(p);
                self.modes.set_delim_ptr(p);
            } else {
                self.modes.prev_tail = self.modes.tail();
                let t0 = self.new_noad()?;
                self.memory.set_link(self.modes.tail(), t0);
                self.modes.set_tail(self.memory.link(self.modes.tail()));
                self.memory.set_type(self.modes.tail(), INNER_NOAD);
                self.memory.set_link(self.modes.tail() + 1, Pointer(SUB_MLIST));
                self.memory.set_info(self.modes.tail() + 1, q.0);
            };
        };
        Ok(())
    }

    /// §1379
    pub fn after_math(&mut self) -> Result<(), Exit> {
        let mut l: bool = false;
        let mut danger: bool = false;
        let mut m: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut a: Pointer = Pointer(0);
        let mut b: Pointer = Pointer(0);
        let mut w: Scaled = Scaled(0);
        let mut z: Scaled = Scaled(0);
        let mut e: Scaled = Scaled(0);
        let mut q: Scaled = Scaled(0);
        let mut d: Scaled = Scaled(0);
        let mut s: Scaled = Scaled(0);
        let mut g1: i32 = 0;
        let mut g2: i32 = 0;
        let mut r: Pointer = Pointer(0);
        let mut t: Pointer = Pointer(0);
        let mut pre_t: Pointer = Pointer(0);
        let mut j: Pointer = Pointer(0);
        danger = false;
        if self.modes.mode() == MMODE {
            j = self.modes.lr_box();
        }
        if self.fonts.font_params[self.equivalents.fam_fnt(2).index()]
            < TOTAL_MATHSY_PARAMS
            || self.fonts.font_params[self.equivalents.fam_fnt(18).index()]
                < TOTAL_MATHSY_PARAMS
            || self.fonts.font_params[self.equivalents.fam_fnt(34).index()]
                < TOTAL_MATHSY_PARAMS
        {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1565, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = StrNumber(1566);
            self.errors.help_line[1] = StrNumber(1567);
            self.errors.help_line[0] = StrNumber(1568);
            self.error()?;
            self.memory.flush_math(&mut self.modes)?;
            danger = true;
        } else if self.fonts.font_params[self.equivalents.fam_fnt(3).index()]
            < TOTAL_MATHEX_PARAMS
            || self.fonts.font_params[self.equivalents.fam_fnt(19).index()]
                < TOTAL_MATHEX_PARAMS
            || self.fonts.font_params[self.equivalents.fam_fnt(35).index()]
                < TOTAL_MATHEX_PARAMS
        {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1569, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = StrNumber(1570);
            self.errors.help_line[1] = StrNumber(1571);
            self.errors.help_line[0] = StrNumber(1572);
            self.error()?;
            self.memory.flush_math(&mut self.modes)?;
            danger = true;
        }
        m = self.modes.mode();
        l = false;
        p = self.memory.fin_mlist(Pointer(0), &mut self.modes)?;
        if self.modes.mode() == -m {
            self.get_x_token()?;
            if self.input.cur_cmd != MATH_SHIFT {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1573, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1574);
                self.errors.help_line[0] = StrNumber(1575);
                self.back_error()?;
            }
            self.math.cur_mlist = p;
            self.math.cur_style = TEXT_STYLE;
            self.math.mlist_penalties = false;
            self.mlist_to_hlist()?;
            a = self.hpack(self.memory.link(Pointer(4999996)), Scaled(0), ADDITIONAL)?;
            self.memory.set_subtype(a, 2);
            self.unsave()?;
            self.groups.save_ptr -= 1;
            if self.groups.saved(0) == 1 {
                l = true;
            }
            danger = false;
            if self.modes.mode() == MMODE {
                j = self.modes.lr_box();
            }
            if self.fonts.font_params[self.equivalents.fam_fnt(2).index()]
                < TOTAL_MATHSY_PARAMS
                || self.fonts.font_params[self.equivalents.fam_fnt(18).index()]
                    < TOTAL_MATHSY_PARAMS
                || self.fonts.font_params[self.equivalents.fam_fnt(34).index()]
                    < TOTAL_MATHSY_PARAMS
            {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1565, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = StrNumber(1566);
                self.errors.help_line[1] = StrNumber(1567);
                self.errors.help_line[0] = StrNumber(1568);
                self.error()?;
                self.memory.flush_math(&mut self.modes)?;
                danger = true;
            } else if self.fonts.font_params[self.equivalents.fam_fnt(3).index()]
                < TOTAL_MATHEX_PARAMS
                || self.fonts.font_params[self.equivalents.fam_fnt(19).index()]
                    < TOTAL_MATHEX_PARAMS
                || self.fonts.font_params[self.equivalents.fam_fnt(35).index()]
                    < TOTAL_MATHEX_PARAMS
            {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1569, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = StrNumber(1570);
                self.errors.help_line[1] = StrNumber(1571);
                self.errors.help_line[0] = StrNumber(1572);
                self.error()?;
                self.memory.flush_math(&mut self.modes)?;
                danger = true;
            }
            m = self.modes.mode();
            p = self.memory.fin_mlist(Pointer(0), &mut self.modes)?;
        } else {
            a = Pointer(0);
        };
        if m < 0 {
            self.modes.prev_tail = self.modes.tail();
            let t0 = self.new_math(self.equivalents.math_surround(), BEFORE)?;
            self.memory.set_link(self.modes.tail(), t0);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.math.cur_mlist = p;
            self.math.cur_style = TEXT_STYLE;
            self.math.mlist_penalties = self.modes.mode() > 0;
            self.mlist_to_hlist()?;
            self.memory.set_link(self.modes.tail(), self.memory.link(Pointer(4999996)));
            while self.memory.link(self.modes.tail()) != 0 {
                self.modes.set_tail(self.memory.link(self.modes.tail()));
            }
            self.modes.prev_tail = self.modes.tail();
            let t1 = self.new_math(self.equivalents.math_surround(), AFTER)?;
            self.memory.set_link(self.modes.tail(), t1);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.modes.set_space_factor(1000);
            self.unsave()?;
        } else {
            if a == 0 {
                self.get_x_token()?;
                if self.input.cur_cmd != MATH_SHIFT {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1573, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1574);
                    self.errors.help_line[0] = StrNumber(1575);
                    self.back_error()?;
                }
            }
            self.math.cur_mlist = p;
            self.math.cur_style = CurStyle(DISPLAY_STYLE);
            self.math.mlist_penalties = false;
            self.mlist_to_hlist()?;
            p = self.memory.link(Pointer(4999996));
            self.packing.adjust_tail = Pointer(4999994);
            self.packing.pre_adjust_tail = Pointer(4999985);
            b = self.hpack(p, Scaled(0), ADDITIONAL)?;
            p = self.memory.list_ptr(b);
            t = self.packing.adjust_tail;
            self.packing.adjust_tail = Pointer(0);
            pre_t = self.packing.pre_adjust_tail;
            self.packing.pre_adjust_tail = Pointer(0);
            w = self.memory.width(b);
            z = self.equivalents.display_width();
            s = self.equivalents.display_indent();
            if self.equivalents.pre_display_direction() < 0 {
                s = -s - z;
            }
            if a == 0 || danger {
                e = Scaled(0);
                q = Scaled(0);
            } else {
                e = self.memory.width(a);
                q = e
                    + Scaled(
                        self
                            .fonts
                            .font_info[(6
                                + self
                                    .fonts
                                    .param_base[self.equivalents.fam_fnt(2).index()]) as usize]
                            .int(),
                    );
            };
            if w + q > z {
                if e != 0
                    && (w - self.packing.total_shrink[0] + q <= z
                        || self.packing.total_shrink[1] != 0
                        || self.packing.total_shrink[2] != 0
                        || self.packing.total_shrink[3] != 0)
                {
                    self.memory.free_node(b, BOX_NODE_SIZE);
                    b = self.hpack(p, z - q, EXACTLY)?;
                } else {
                    e = Scaled(0);
                    if w > z {
                        self.memory.free_node(b, BOX_NODE_SIZE);
                        b = self.hpack(p, z, EXACTLY)?;
                    }
                };
                w = self.memory.width(b);
            }
            self.memory.set_subtype(b, 2);
            d = Scaled(half((z - w).0));
            if e > 0 && d < 2 * e {
                d = Scaled(half((z - w - e).0));
                if p != 0 {
                    if !self.memory.is_char_node(p) {
                        if self.memory.type_(p) == GLUE_NODE {
                            d = Scaled(0);
                        }
                    }
                }
            }
            self.modes.prev_tail = self.modes.tail();
            let t2 = self.new_penalty(self.equivalents.pre_display_penalty())?;
            self.memory.set_link(self.modes.tail(), t2);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            if d + s <= self.equivalents.pre_display_size() || l {
                g1 = ABOVE_DISPLAY_SKIP_CODE;
                g2 = BELOW_DISPLAY_SKIP_CODE;
            } else {
                g1 = ABOVE_DISPLAY_SHORT_SKIP_CODE;
                g2 = BELOW_DISPLAY_SHORT_SKIP_CODE;
            };
            if l && e == 0 {
                self.app_display(j, a, Scaled(0))?;
                self.modes.prev_tail = self.modes.tail();
                let t3 = self.new_penalty(INF_PENALTY)?;
                self.memory.set_link(self.modes.tail(), t3);
                self.modes.set_tail(self.memory.link(self.modes.tail()));
            } else {
                self.modes.prev_tail = self.modes.tail();
                let t4 = self.new_param_glue(g1)?;
                self.memory.set_link(self.modes.tail(), t4);
                self.modes.set_tail(self.memory.link(self.modes.tail()));
            };
            if e != 0 {
                r = self.new_kern(z - w - e - d)?;
                if l {
                    self.memory.set_link(a, r);
                    self.memory.set_link(r, b);
                    b = a;
                    d = Scaled(0);
                } else {
                    self.memory.set_link(b, r);
                    self.memory.set_link(r, a);
                };
                b = self.hpack(b, Scaled(0), ADDITIONAL)?;
            }
            self.app_display(j, b, d)?;
            if a != 0 && e == 0 && !l {
                self.modes.prev_tail = self.modes.tail();
                let t5 = self.new_penalty(INF_PENALTY)?;
                self.memory.set_link(self.modes.tail(), t5);
                self.modes.set_tail(self.memory.link(self.modes.tail()));
                self.app_display(j, a, z - self.memory.width(a))?;
                g2 = 0;
            }
            if t != 4999994 {
                self.memory
                    .set_link(self.modes.tail(), self.memory.link(Pointer(4999994)));
                self.modes.set_tail(t);
            }
            if pre_t != 4999985 {
                self.memory
                    .set_link(self.modes.tail(), self.memory.link(Pointer(4999985)));
                self.modes.set_tail(pre_t);
            }
            self.modes.prev_tail = self.modes.tail();
            let t6 = self.new_penalty(self.equivalents.post_display_penalty())?;
            self.memory.set_link(self.modes.tail(), t6);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            if g2 > 0 {
                self.modes.prev_tail = self.modes.tail();
                let t7 = self.new_param_glue(g2)?;
                self.memory.set_link(self.modes.tail(), t7);
                self.modes.set_tail(self.memory.link(self.modes.tail()));
            }
            self.memory.flush_node_list(j)?;
            self.resume_after_display()?;
        };
        Ok(())
    }

    /// §1385
    pub fn resume_after_display(&mut self) -> Result<(), Exit> {
        if self.groups.cur_group != MATH_SHIFT_GROUP {
            return Err(Exit::Confusion(StrNumber(1576)));
        }
        self.unsave()?;
        self.modes.set_prev_graf(self.modes.prev_graf() + 3);
        self.push_nest()?;
        self.modes.set_mode(HMODE);
        self.modes.set_space_factor(1000);
        if self.equivalents.language() <= 0 {
            self.hyphenator.cur_lang = 0;
        } else if self.equivalents.language() > 255 {
            self.hyphenator.cur_lang = 0;
        } else {
            self.hyphenator.cur_lang = self.equivalents.language();
        };
        self.modes.set_clang(self.hyphenator.cur_lang);
        let t0 = (norm_min(self.equivalents.left_hyphen_min()) * 64
            + norm_min(self.equivalents.right_hyphen_min())) * 65536
            + self.hyphenator.cur_lang;
        self.modes.set_prev_graf(t0);
        self.get_x_token()?;
        if self.input.cur_cmd != SPACER {
            self.back_input()?;
        }
        if self.modes.nest_ptr == 1 {
            self.build_page()?;
        }
        Ok(())
    }
}
