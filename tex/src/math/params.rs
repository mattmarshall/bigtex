//! The dimensions of math fonts, and boxes of variable size.
//!
//! Methods of [`Tex`]:
//!
//! - [`mathex`](crate::Tex::mathex)
//! - [`default_rule_thickness`](crate::Tex::default_rule_thickness): Thickness of `\over` bars.
//! - [`big_op_spacing1`](crate::Tex::big_op_spacing1): Minimum clearance above a displayed op.
//! - [`big_op_spacing2`](crate::Tex::big_op_spacing2): Minimum clearance below a displayed op.
//! - [`big_op_spacing3`](crate::Tex::big_op_spacing3): Minimum baselineskip above displayed op.
//! - [`big_op_spacing4`](crate::Tex::big_op_spacing4): Minimum baselineskip below displayed op.
//! - [`big_op_spacing5`](crate::Tex::big_op_spacing5): Padding above and below displayed limits.
//! - [`print_size`](crate::Tex::print_size): In order to convert mlists to hlists, i.e., noads to nodes, we need several subroutines that are conveniently dealt with now.
//! - [`fraction_rule`](crate::Tex::fraction_rule): Construct the bar for a fraction.
//! - [`overbar`](crate::Tex::overbar): The `overbar` function returns a pointer to a vlist box that consists of a given box `b`, above which has been placed a kern of height `k` under a fraction rule of thickness `t` under additional space of height `t`.
//! - [`char_box`](crate::Tex::char_box): Here is a subroutine that creates a new box, whose list contains a single character, and whose width includes the italic correction for that character.
//! - [`stack_into_box`](crate::Tex::stack_into_box): When we build an extensible character, it’s handy to have the following subroutine, which puts a given character on top of the characters already in box `b`:
//! - [`var_delimiter`](crate::Tex::var_delimiter): The `var_delimiter` function, which finds or constructs a sufficiently large delimiter, is the most interesting of the auxiliary functions that currently concern us.
//! - [`rebox`](crate::Tex::rebox): The next subroutine is much simpler; it is used for numerators and denominators of fractions as well as for displayed operators and their limits above and below.
//! - [`math_glue`](crate::Tex::math_glue): Here is a subroutine that creates a new glue specification from another one that is expressed in ‘`mu`’, given the value of the math unit.
//! - [`math_kern`](crate::Tex::math_kern): The `math_kern` subroutine removes `mu_glue` from a kern node, given the value of the math unit.
//! - [`flush_math`](crate::Tex::flush_math): Sometimes it is necessary to destroy an mlist.
//!
//! # Subroutines for math mode
//!
//! Part 35 of the book, §702 to §721.
//!
//! ## §703
//!
//! Before an mlist is converted to an hlist, TeX makes sure that
//! the fonts in family 2 have enough parameters to be math-symbol
//! fonts, and that the fonts in family 3 have enough parameters to be
//! math-extension fonts. The math-symbol parameters are referred to by using the
//! following macros, which take a size code as their parameter; for example,
//! `num1(cur_size)` gives the value of the `num1` parameter for the current size.
//!
//! ## §704
//!
//! The math-extension parameters have similar macros, but the size code is
//! omitted (since it is always [`cur_size`] when we refer to such parameters).
//!
//! ## §705
//!
//! We also need to compute the change in style between mlists and their
//! subsidiaries. The following macros define the subsidiary style for
//! an overlined nucleus (`cramped_style`), for a subscript or a superscript
//! (`sub_style` or `sup_style`), or for a numerator or denominator (`num_style`
//! or `denom_style`).
//!
//! ## §706
//!
//! When the style changes, the following piece of program computes associated
//! information:
//!
//! ## §710
//!
//! The search process is complicated slightly by the facts that some of the
//! characters might not be present in some of the fonts, and they might not
//! be probed in increasing order of height.
//!
//! ## §713
//!
//! When the following code is executed, `char_tag(q)` will be equal to
//! [`ext_tag`] if and only if a built-up symbol is supposed to be returned.
//!
//! ## §717
//!
//! The width of an extensible character is the width of the repeatable
//! module. If this module does not have positive height plus depth,
//! we don’t use any copies of it, otherwise we use as few as possible
//! (in groups of two if there is a middle part).
//!
//! [`cur_size`]: field@crate::math::typeset::MathStyle::cur_size
//! [`ext_tag`]: crate::fonts::EXT_TAG

use crate::Tex;
use crate::config::FONT_BASE;
use crate::strings::StrNumber;
use crate::arith::{Scaled, half};
use crate::memory::Pointer;
use crate::memory::word::{FourQuarters, MIN_QUARTERWORD};
use crate::memory::nodes::{
    BOX_NODE_SIZE, EXPLICIT, GLUE_SPEC_SIZE, MU_GLUE, NORMAL, Type, VLIST_NODE,
};
use crate::fonts::{EXT_TAG, Fonts, InternalFontNumber, LIST_TAG};
use crate::build::pack::{ADDITIONAL, EXACTLY};
use pascal_rt::zero;

/// Size code for the smallest size in a family.
///
/// §702
pub const SCRIPT_SCRIPT_SIZE: i32 = 32;

/// Size code for the medium size in a family.
///
/// §702
pub const SCRIPT_SIZE: i32 = 16;

/// Size code for the largest size in a family.
///
/// §702
pub const TEXT_SIZE: i32 = 0;

/// §704
pub const TOTAL_MATHEX_PARAMS: i32 = 13;

/// §703
pub const TOTAL_MATHSY_PARAMS: i32 = 22;

impl Fonts {
    /// Another handy subroutine computes the height plus depth of
    /// a given character:
    ///
    /// §715
    pub fn height_plus_depth(
        &mut self,
        mut f: InternalFontNumber,
        mut c: i32,
    ) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut q: FourQuarters = zero();
        let mut hd: i32 = 0;
        q = self.font_info[(self.char_base[f.index()] + c) as usize].qqqq();
        hd = q.b1();
        ret = Scaled(
            self.font_info[(self.height_base[f.index()] + hd / 16) as usize].int()
                + self.font_info[(self.depth_base[f.index()] + hd % 16) as usize].int(),
        );
        ret
    }
}

/// # The dimensions of math fonts, and boxes of variable size
///
/// See [`math::params`](crate::math::params).
impl Tex {
    /// §704
    pub fn mathex(&self, p: i32) -> Scaled {
        Scaled(
            self
                .fonts
                .font_info[(p
                    + self
                        .fonts
                        .param_base[self
                        .equivalents
                        .fam_fnt(3 + self.math.cur_size)
                        .index()]) as usize]
                .int(),
        )
    }

    /// Thickness of `\over` bars.
    ///
    /// §704
    pub fn default_rule_thickness(&self) -> Scaled {
        self.mathex(8)
    }

    /// Minimum clearance above a displayed op.
    ///
    /// §704
    pub fn big_op_spacing1(&self) -> Scaled {
        self.mathex(9)
    }

    /// Minimum clearance below a displayed op.
    ///
    /// §704
    pub fn big_op_spacing2(&self) -> Scaled {
        self.mathex(10)
    }

    /// Minimum baselineskip above displayed op.
    ///
    /// §704
    pub fn big_op_spacing3(&self) -> Scaled {
        self.mathex(11)
    }

    /// Minimum baselineskip below displayed op.
    ///
    /// §704
    pub fn big_op_spacing4(&self) -> Scaled {
        self.mathex(12)
    }

    /// Padding above and below displayed limits.
    ///
    /// §704
    pub fn big_op_spacing5(&self) -> Scaled {
        self.mathex(13)
    }

    /// In order to convert mlists to hlists, i.e., noads to nodes, we need several
    /// subroutines that are conveniently dealt with now.
    ///
    /// Let us first introduce the macros that make it easy to get at the parameters and
    /// other font information. A size code, which is a multiple of 16, is added to a
    /// family number to get an index into the table of internal font numbers
    /// for each combination of family and size.  (Be alert: Size codes get
    /// larger as the type gets smaller.)
    ///
    /// §702
    pub fn print_size(&mut self, mut s: i32) {
        if s == TEXT_SIZE {
            self.print_esc(StrNumber(411));
        } else if s == SCRIPT_SIZE {
            self.print_esc(StrNumber(412));
        } else {
            self.print_esc(StrNumber(413));
        };
    }

    /// Construct the bar for a fraction.
    ///
    /// Here is a function that returns a pointer to a rule node having a given
    /// thickness `t`. The rule will extend horizontally to the boundary of the vlist
    /// that eventually contains it.
    ///
    /// §707
    pub fn fraction_rule(&mut self, mut t: Scaled) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.new_rule();
        self.memory.set_height(p, t);
        self.memory.set_depth(p, Scaled(0));
        ret = p;
        ret
    }

    /// The `overbar` function returns a pointer to a vlist box that consists of
    /// a given box `b`, above which has been placed a kern of height `k` under a
    /// fraction rule of thickness `t` under additional space of height `t`.
    ///
    /// §708
    pub fn overbar(&mut self, mut b: Pointer, mut k: Scaled, mut t: Scaled) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        p = self.new_kern(k);
        self.memory.set_link(p, b);
        q = self.fraction_rule(t);
        self.memory.set_link(q, p);
        p = self.new_kern(t);
        self.memory.set_link(p, q);
        ret = self.vpackage(p, Scaled(0), ADDITIONAL, Scaled(1073741823));
        ret
    }

    /// Here is a subroutine that creates a new box, whose list contains a
    /// single character, and whose width includes the italic correction for
    /// that character. The height or depth of the box will be negative, if
    /// the height or depth of the character is negative; thus, this routine
    /// may deliver a slightly different result than [`hpack`] would produce.
    ///
    /// §712
    ///
    /// [`hpack`]: crate::Tex::hpack
    pub fn char_box(&mut self, mut f: InternalFontNumber, mut c: i32) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut q: FourQuarters = zero();
        let mut hd: i32 = 0;
        let mut b: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        q = self.fonts.font_info[(self.fonts.char_base[f.index()] + c) as usize].qqqq();
        hd = q.b1();
        b = self.new_null_box();
        self.memory
            .set_width(
                b,
                Scaled(
                    self
                        .fonts
                        .font_info[(self.fonts.width_base[f.index()] + q.b0()) as usize]
                        .int()
                        + self
                            .fonts
                            .font_info[(self.fonts.italic_base[f.index()] + q.b2() / 4)
                                as usize]
                            .int(),
                ),
            );
        self.memory
            .set_height(
                b,
                Scaled(
                    self
                        .fonts
                        .font_info[(self.fonts.height_base[f.index()] + hd / 16)
                            as usize]
                        .int(),
                ),
            );
        self.memory
            .set_depth(
                b,
                Scaled(
                    self
                        .fonts
                        .font_info[(self.fonts.depth_base[f.index()] + hd % 16) as usize]
                        .int(),
                ),
            );
        p = self.get_avail();
        self.memory.set_subtype(p, c);
        self.memory.set_type(p, Type(f.0));
        self.memory.set_list_ptr(b, p);
        ret = b;
        ret
    }

    /// When we build an extensible character, it’s handy to have the
    /// following subroutine, which puts a given character on top
    /// of the characters already in box `b`:
    ///
    /// §714
    pub fn stack_into_box(
        &mut self,
        mut b: Pointer,
        mut f: InternalFontNumber,
        mut c: i32,
    ) {
        let mut p: Pointer = Pointer(0);
        p = self.char_box(f, c);
        self.memory.set_link(p, self.memory.list_ptr(b));
        self.memory.set_list_ptr(b, p);
        self.memory.set_height(b, self.memory.height(p));
    }

    /// The `var_delimiter` function, which finds or constructs a sufficiently
    /// large delimiter, is the most interesting of the auxiliary functions that
    /// currently concern us. Given a pointer `d` to a delimiter field in some noad,
    /// together with a size code `s` and a vertical distance `v`, this function
    /// returns a pointer to a box that contains the smallest variant of `d` whose
    /// height plus depth is `v` or more. (And if no variant is large enough, it
    /// returns the largest available variant.) In particular, this routine will
    /// construct arbitrarily large delimiters from extensible components, if
    /// `d` leads to such characters.
    ///
    /// The value returned is a box whose [`shift_amount`] has been set so that
    /// the box is vertically centered with respect to the axis in the given size.
    /// If a built-up symbol is returned, the height of the box before shifting
    /// will be the height of its topmost component.
    ///
    /// §709
    ///
    /// [`shift_amount`]: crate::memory::Memory::shift_amount
    pub fn var_delimiter(
        &mut self,
        mut d: Pointer,
        mut s: i32,
        mut v: Scaled,
    ) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut b: Pointer = Pointer(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut g: InternalFontNumber = InternalFontNumber(0);
        let mut c: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut u: Scaled = Scaled(0);
        let mut w: Scaled = Scaled(0);
        let mut q: FourQuarters = zero();
        let mut hd: i32 = 0;
        let mut r: FourQuarters = zero();
        let mut z: i32 = 0;
        let mut large_attempt: bool = false;
        f = InternalFontNumber(FONT_BASE);
        w = Scaled(0);
        large_attempt = false;
        z = self.memory.small_fam(d);
        x = self.memory.small_char(d);
        'l40: loop {
            if z != 0 || x != MIN_QUARTERWORD {
                z = z + s + 16;
                loop {
                    z -= 16;
                    g = self.equivalents.fam_fnt(z);
                    if g != FONT_BASE {
                        y = x;
                        if y >= self.fonts.font_bc[g.index()] as i32
                            && y <= self.fonts.font_ec[g.index()] as i32
                        {
                            'l22_loop: loop {
                                q = self
                                    .fonts
                                    .font_info[(self.fonts.char_base[g.index()] + y) as usize]
                                    .qqqq();
                                if q.b0() > MIN_QUARTERWORD {
                                    if q.b2() % 4 == EXT_TAG {
                                        f = g;
                                        c = y;
                                        break 'l40;
                                    }
                                    hd = q.b1();
                                    u = Scaled(
                                        self
                                            .fonts
                                            .font_info[(self.fonts.height_base[g.index()] + hd / 16)
                                                as usize]
                                            .int()
                                            + self
                                                .fonts
                                                .font_info[(self.fonts.depth_base[g.index()] + hd % 16)
                                                    as usize]
                                                .int(),
                                    );
                                    if u > w {
                                        f = g;
                                        c = y;
                                        w = u;
                                        if u >= v {
                                            break 'l40;
                                        }
                                    }
                                    if q.b2() % 4 == LIST_TAG {
                                        y = q.b3();
                                        continue 'l22_loop;
                                    }
                                }
                                break 'l22_loop;
                            };
                        }
                    }
                    if z < 16 {
                        break;
                    }
                };
            }
            if large_attempt {
                break 'l40;
            }
            large_attempt = true;
            z = self.memory.large_fam(d);
            x = self.memory.large_char(d);
        };
        if f != FONT_BASE {
            if q.b2() % 4 == EXT_TAG {
                b = self.new_null_box();
                self.memory.set_type(b, VLIST_NODE);
                r = self
                    .fonts
                    .font_info[(self.fonts.exten_base[f.index()] + q.b3()) as usize]
                    .qqqq();
                c = r.b3();
                u = self.fonts.height_plus_depth(f, c);
                w = Scaled(0);
                q = self
                    .fonts
                    .font_info[(self.fonts.char_base[f.index()] + c) as usize]
                    .qqqq();
                self.memory
                    .set_width(
                        b,
                        Scaled(
                            self
                                .fonts
                                .font_info[(self.fonts.width_base[f.index()] + q.b0())
                                    as usize]
                                .int()
                                + self
                                    .fonts
                                    .font_info[(self.fonts.italic_base[f.index()] + q.b2() / 4)
                                        as usize]
                                    .int(),
                        ),
                    );
                c = r.b2();
                if c != MIN_QUARTERWORD {
                    w = w + self.fonts.height_plus_depth(f, c);
                }
                c = r.b1();
                if c != MIN_QUARTERWORD {
                    w = w + self.fonts.height_plus_depth(f, c);
                }
                c = r.b0();
                if c != MIN_QUARTERWORD {
                    w = w + self.fonts.height_plus_depth(f, c);
                }
                n = 0;
                if u > 0 {
                    while w < v {
                        w += u;
                        n += 1;
                        if r.b1() != MIN_QUARTERWORD {
                            w += u;
                        }
                    }
                }
                c = r.b2();
                if c != MIN_QUARTERWORD {
                    self.stack_into_box(b, f, c);
                }
                c = r.b3();
                for i0 in 1..=n {
                    m = i0;
                    self.stack_into_box(b, f, c);
                }
                c = r.b1();
                if c != MIN_QUARTERWORD {
                    self.stack_into_box(b, f, c);
                    c = r.b3();
                    for i1 in 1..=n {
                        m = i1;
                        self.stack_into_box(b, f, c);
                    }
                }
                c = r.b0();
                if c != MIN_QUARTERWORD {
                    self.stack_into_box(b, f, c);
                }
                self.memory.set_depth(b, w - self.memory.height(b));
            } else {
                b = self.char_box(f, c);
            };
        } else {
            b = self.new_null_box();
            self.memory.set_width(b, Scaled(self.equivalents.null_delimiter_space()));
        };
        let t2 = Scaled(
            half((self.memory.height(b) - self.memory.depth(b)).0)
                - self
                    .fonts
                    .font_info[(22
                        + self.fonts.param_base[self.equivalents.fam_fnt(2 + s).index()])
                        as usize]
                    .int(),
        );
        self.memory.set_shift_amount(b, t2);
        ret = b;
        ret
    }

    /// The next subroutine is much simpler; it is used for numerators and
    /// denominators of fractions as well as for displayed operators and
    /// their limits above and below. It takes a given box `b` and
    /// changes it so that the new box is centered in a box of width `w`.
    /// The centering is done by putting `\hss` glue at the left and right
    /// of the list inside `b`, then packaging the new box; thus, the
    /// actual box might not really be centered, if it already contains
    /// infinite glue.
    ///
    /// The given box might contain a single character whose italic correction
    /// has been added to the width of the box; in this case a compensating
    /// kern is inserted.
    ///
    /// §718
    pub fn rebox(&mut self, mut b: Pointer, mut w: Scaled) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut v: Scaled = Scaled(0);
        if self.memory.width(b) != w && self.memory.list_ptr(b) != 0 {
            if self.memory.type_(b) == VLIST_NODE {
                b = self.hpack(b, Scaled(0), ADDITIONAL);
            }
            p = self.memory.list_ptr(b);
            if self.memory.is_char_node(p) && self.memory.link(p) == 0 {
                f = InternalFontNumber(self.memory.type_(p).0);
                v = Scaled(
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
                if v != self.memory.width(b) {
                    let t0 = self.new_kern(self.memory.width(b) - v);
                    self.memory.set_link(p, t0);
                }
            }
            self.memory.free_node(b, BOX_NODE_SIZE);
            b = self.new_glue(Pointer(12));
            self.memory.set_link(b, p);
            while self.memory.link(p) != 0 {
                p = self.memory.link(p);
            }
            let t1 = self.new_glue(Pointer(12));
            self.memory.set_link(p, t1);
            ret = self.hpack(b, w, EXACTLY);
        } else {
            self.memory.set_width(b, w);
            ret = b;
        };
        ret
    }

    /// Here is a subroutine that creates a new glue specification from another
    /// one that is expressed in ‘`mu`’, given the value of the math unit.
    ///
    /// §719
    pub fn math_glue(&mut self, mut g: Pointer, mut m: Scaled) -> Pointer {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut n: i32 = 0;
        let mut f: Scaled = Scaled(0);
        n = self.arith.x_over_n(m, 65536).0;
        f = self.arith.remainder;
        if f < 0 {
            n -= 1;
            f += 65536;
        }
        p = self.get_node(GLUE_SPEC_SIZE);
        let t3 = {
            let t0 = n;
            let t1 = self.memory.width(g);
            let t2 = self.arith.xn_over_d(self.memory.width(g), f.0, 65536);
            self.arith.mult_and_add(t0, t1, t2, Scaled(1073741823))
        };
        self.memory.set_width(p, t3);
        self.memory.set_type(p, self.memory.type_(g));
        if self.memory.type_(p) == NORMAL {
            let t7 = {
                let t4 = n;
                let t5 = self.memory.stretch(g);
                let t6 = self.arith.xn_over_d(self.memory.stretch(g), f.0, 65536);
                self.arith.mult_and_add(t4, t5, t6, Scaled(1073741823))
            };
            self.memory.set_stretch(p, t7);
        } else {
            self.memory.set_stretch(p, self.memory.stretch(g));
        };
        self.memory.set_subtype(p, self.memory.subtype(g));
        if self.memory.subtype(p) == NORMAL {
            let t11 = {
                let t8 = n;
                let t9 = self.memory.shrink(g);
                let t10 = self.arith.xn_over_d(self.memory.shrink(g), f.0, 65536);
                self.arith.mult_and_add(t8, t9, t10, Scaled(1073741823))
            };
            self.memory.set_shrink(p, t11);
        } else {
            self.memory.set_shrink(p, self.memory.shrink(g));
        };
        ret = p;
        ret
    }

    /// The `math_kern` subroutine removes [`mu_glue`] from a kern node, given
    /// the value of the math unit.
    ///
    /// §720
    ///
    /// [`mu_glue`]: crate::memory::nodes::MU_GLUE
    pub fn math_kern(&mut self, mut p: Pointer, mut m: Scaled) {
        let mut n: i32 = 0;
        let mut f: Scaled = Scaled(0);
        if self.memory.subtype(p) == MU_GLUE {
            n = self.arith.x_over_n(m, 65536).0;
            f = self.arith.remainder;
            if f < 0 {
                n -= 1;
                f += 65536;
            }
            let t3 = {
                let t0 = n;
                let t1 = self.memory.width(p);
                let t2 = self.arith.xn_over_d(self.memory.width(p), f.0, 65536);
                self.arith.mult_and_add(t0, t1, t2, Scaled(1073741823))
            };
            self.memory.set_width(p, t3);
            self.memory.set_subtype(p, EXPLICIT);
        }
    }

    /// Sometimes it is necessary to destroy an mlist. The following
    /// subroutine empties the current list, assuming that `abs(mode)=mmode`.
    ///
    /// §721
    pub fn flush_math(&mut self) {
        self.flush_node_list(self.memory.link(self.modes.head()));
        self.flush_node_list(self.modes.incompleat_noad());
        self.memory.set_link(self.modes.head(), Pointer(0));
        self.modes.set_tail(self.modes.head());
        self.modes.set_incompleat_noad(Pointer(0));
    }
}
