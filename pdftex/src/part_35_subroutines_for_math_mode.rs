//! Part 35: Subroutines for math mode
//!
//! # §883
//!
//! Before an mlist is converted to an hlist, TeX makes sure that
//! the fonts in family 2 have enough parameters to be math-symbol
//! fonts, and that the fonts in family 3 have enough parameters to be
//! math-extension fonts. The math-symbol parameters are referred to by using the
//! following macros, which take a size code as their parameter; for example,
//! `num1(cur_size)` gives the value of the `num1` parameter for the current size.
//!
//! # §884
//!
//! The math-extension parameters have similar macros, but the size code is
//! omitted (since it is always `cur_size` when we refer to such parameters).
//!
//! # §885
//!
//! We also need to compute the change in style between mlists and their
//! subsidiaries. The following macros define the subsidiary style for
//! an overlined nucleus (`cramped_style`), for a subscript or a superscript
//! (`sub_style` or `sup_style`), or for a numerator or denominator (`num_style`
//! or `denom_style`).
//!
//! # §886
//!
//! When the style changes, the following piece of program computes associated
//! information:
//!
//! # §890
//!
//! The search process is complicated slightly by the facts that some of the
//! characters might not be present in some of the fonts, and they might not
//! be probed in increasing order of height.
//!
//! # §893
//!
//! When the following code is executed, `char_tag(q)` will be equal to
//! `ext_tag` if and only if a built-up symbol is supposed to be returned.
//!
//! # §897
//!
//! The width of an extensible character is the width of the repeatable
//! module. If this module does not have positive height plus depth,
//! we don’t use any copies of it, otherwise we use as few as possible
//! (in groups of two if there is a middle part).
use super::*;
/// Size code for the smallest size in a family.
///
/// §882
pub const SCRIPT_SCRIPT_SIZE: i32 = 32;
/// Size code for the medium size in a family.
///
/// §882
pub const SCRIPT_SIZE: i32 = 16;
/// Size code for the largest size in a family.
///
/// §882
pub const TEXT_SIZE: i32 = 0;
/// §884
pub const TOTAL_MATHEX_PARAMS: i32 = 13;
/// §883
pub const TOTAL_MATHSY_PARAMS: i32 = 22;
impl Tex {
    /// §884
    pub fn mathex(&self, p: i32) -> i32 {
        self.font_info[(p
                + self.param_base[self.fam_fnt(3 + self.cur_size) as usize])
                as usize]
            .int()
    }
    /// Thickness of `\over` bars.
    ///
    /// §884
    pub fn default_rule_thickness(&self) -> i32 {
        self.mathex(8)
    }
    /// Minimum clearance above a displayed op.
    ///
    /// §884
    pub fn big_op_spacing1(&self) -> i32 {
        self.mathex(9)
    }
    /// Minimum clearance below a displayed op.
    ///
    /// §884
    pub fn big_op_spacing2(&self) -> i32 {
        self.mathex(10)
    }
    /// Minimum baselineskip above displayed op.
    ///
    /// §884
    pub fn big_op_spacing3(&self) -> i32 {
        self.mathex(11)
    }
    /// Minimum baselineskip below displayed op.
    ///
    /// §884
    pub fn big_op_spacing4(&self) -> i32 {
        self.mathex(12)
    }
    /// Padding above and below displayed limits.
    ///
    /// §884
    pub fn big_op_spacing5(&self) -> i32 {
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
    /// §882
    pub fn print_size(&mut self, mut s: i32) {
        if s == TEXT_SIZE {
            self.print_esc(427);
        } else if s == SCRIPT_SIZE {
            self.print_esc(428);
        } else {
            self.print_esc(429);
        };
    }
    /// Construct the bar for a fraction.
    ///
    /// Here is a function that returns a pointer to a rule node having a given
    /// thickness `t`. The rule will extend horizontally to the boundary of the vlist
    /// that eventually contains it.
    ///
    /// §887
    pub fn fraction_rule(&mut self, mut t: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        p = self.new_rule();
        self.set_height(p, t);
        self.set_depth(p, 0);
        ret = p;
        ret
    }
    /// The `overbar` function returns a pointer to a vlist box that consists of
    /// a given box `b`, above which has been placed a kern of height `k` under a
    /// fraction rule of thickness `t` under additional space of height `t`.
    ///
    /// §888
    pub fn overbar(&mut self, mut b: i32, mut k: i32, mut t: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        p = self.new_kern(k);
        self.set_link(p, b);
        q = self.fraction_rule(t);
        self.set_link(q, p);
        p = self.new_kern(t);
        self.set_link(p, q);
        ret = self.vpackage(p, 0, ADDITIONAL, 1073741823);
        ret
    }
    /// Here is a subroutine that creates a new box, whose list contains a
    /// single character, and whose width includes the italic correction for
    /// that character. The height or depth of the box will be negative, if
    /// the height or depth of the character is negative; thus, this routine
    /// may deliver a slightly different result than `hpack` would produce.
    ///
    /// §892
    pub fn char_box(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: FourQuarters = zero();
        let mut hd: i32 = 0;
        let mut b: i32 = 0;
        let mut p: i32 = 0;
        q = self.font_info[(self.char_base[f as usize] + c) as usize].qqqq();
        hd = q.b1();
        b = self.new_null_box();
        self.set_width(
            b,
            self.font_info[(self.width_base[f as usize] + q.b0()) as usize].int()
                + self
                    .font_info[(self.italic_base[f as usize] + q.b2() / 4) as usize]
                    .int(),
        );
        self.set_height(
            b,
            self.font_info[(self.height_base[f as usize] + hd / 16) as usize].int(),
        );
        self.set_depth(
            b,
            self.font_info[(self.depth_base[f as usize] + hd % 16) as usize].int(),
        );
        p = self.get_avail();
        self.set_subtype(p, c);
        self.set_type(p, f);
        self.set_list_ptr(b, p);
        ret = b;
        ret
    }
    /// When we build an extensible character, it’s handy to have the
    /// following subroutine, which puts a given character on top
    /// of the characters already in box `b`:
    ///
    /// §894
    pub fn stack_into_box(&mut self, mut b: i32, mut f: i32, mut c: i32) {
        let mut p: i32 = 0;
        p = self.char_box(f, c);
        self.set_link(p, self.list_ptr(b));
        self.set_list_ptr(b, p);
        self.set_height(b, self.height(p));
    }
    /// Another handy subroutine computes the height plus depth of
    /// a given character:
    ///
    /// §895
    pub fn height_plus_depth(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: FourQuarters = zero();
        let mut hd: i32 = 0;
        q = self.font_info[(self.char_base[f as usize] + c) as usize].qqqq();
        hd = q.b1();
        ret = self.font_info[(self.height_base[f as usize] + hd / 16) as usize].int()
            + self.font_info[(self.depth_base[f as usize] + hd % 16) as usize].int();
        ret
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
    /// The value returned is a box whose `shift_amount` has been set so that
    /// the box is vertically centered with respect to the axis in the given size.
    /// If a built-up symbol is returned, the height of the box before shifting
    /// will be the height of its topmost component.
    ///
    /// §889
    pub fn var_delimiter(&mut self, mut d: i32, mut s: i32, mut v: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut b: i32 = 0;
        let mut f: i32 = 0;
        let mut g: i32 = 0;
        let mut c: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut m: i32 = 0;
        let mut n: i32 = 0;
        let mut u: i32 = 0;
        let mut w: i32 = 0;
        let mut q: FourQuarters = zero();
        let mut hd: i32 = 0;
        let mut r: FourQuarters = zero();
        let mut z: i32 = 0;
        let mut large_attempt: bool = false;
        f = FONT_BASE;
        w = 0;
        large_attempt = false;
        z = self.small_fam(d);
        x = self.small_char(d);
        'l40: loop {
            if z != 0 || x != MIN_QUARTERWORD {
                z = z + s + 16;
                loop {
                    z -= 16;
                    g = self.fam_fnt(z);
                    if g != FONT_BASE {
                        y = x;
                        if y >= self.font_bc[g as usize] as i32
                            && y <= self.font_ec[g as usize] as i32
                        {
                            'l22_loop: loop {
                                q = self
                                    .font_info[(self.char_base[g as usize] + y) as usize]
                                    .qqqq();
                                if q.b0() > MIN_QUARTERWORD {
                                    if q.b2() % 4 == EXT_TAG {
                                        f = g;
                                        c = y;
                                        break 'l40;
                                    }
                                    hd = q.b1();
                                    u = self
                                        .font_info[(self.height_base[g as usize] + hd / 16)
                                            as usize]
                                        .int()
                                        + self
                                            .font_info[(self.depth_base[g as usize] + hd % 16) as usize]
                                            .int();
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
            z = self.large_fam(d);
            x = self.large_char(d);
        };
        if f != FONT_BASE {
            if q.b2() % 4 == EXT_TAG {
                b = self.new_null_box();
                self.set_type(b, VLIST_NODE);
                r = self
                    .font_info[(self.exten_base[f as usize] + q.b3()) as usize]
                    .qqqq();
                c = r.b3();
                u = self.height_plus_depth(f, c);
                w = 0;
                q = self.font_info[(self.char_base[f as usize] + c) as usize].qqqq();
                self.set_width(
                    b,
                    self
                        .font_info[(self.width_base[f as usize] + q.b0()) as usize]
                        .int()
                        + self
                            .font_info[(self.italic_base[f as usize] + q.b2() / 4)
                                as usize]
                            .int(),
                );
                c = r.b2();
                if c != MIN_QUARTERWORD {
                    w = w + self.height_plus_depth(f, c);
                }
                c = r.b1();
                if c != MIN_QUARTERWORD {
                    w = w + self.height_plus_depth(f, c);
                }
                c = r.b0();
                if c != MIN_QUARTERWORD {
                    w = w + self.height_plus_depth(f, c);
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
                self.set_depth(b, w - self.height(b));
            } else {
                b = self.char_box(f, c);
            };
        } else {
            b = self.new_null_box();
            self.set_width(b, self.null_delimiter_space());
        };
        let t2 = self.half(self.height(b) - self.depth(b))
            - self
                .font_info[(22 + self.param_base[self.fam_fnt(2 + s) as usize])
                    as usize]
                .int();
        self.set_shift_amount(b, t2);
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
    /// §898
    pub fn rebox(&mut self, mut b: i32, mut w: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut f: i32 = 0;
        let mut v: i32 = 0;
        if self.width(b) != w && self.list_ptr(b) != 0 {
            if self.type_(b) == VLIST_NODE {
                b = self.hpack(b, 0, ADDITIONAL);
            }
            p = self.list_ptr(b);
            if self.is_char_node(p) && self.link(p) == 0 {
                f = self.type_(p);
                v = self
                    .font_info[(self.width_base[f as usize]
                        + self
                            .font_info[(self.char_base[f as usize] + self.subtype(p))
                                as usize]
                            .qqqq_b0()) as usize]
                    .int();
                if v != self.width(b) {
                    let t0 = self.new_kern(self.width(b) - v);
                    self.set_link(p, t0);
                }
            }
            self.free_node(b, BOX_NODE_SIZE);
            b = self.new_glue(12);
            self.set_link(b, p);
            while self.link(p) != 0 {
                p = self.link(p);
            }
            let t1 = self.new_glue(12);
            self.set_link(p, t1);
            ret = self.hpack(b, w, EXACTLY);
        } else {
            self.set_width(b, w);
            ret = b;
        };
        ret
    }
    /// Here is a subroutine that creates a new glue specification from another
    /// one that is expressed in ‘`mu`’, given the value of the math unit.
    ///
    /// §899
    pub fn math_glue(&mut self, mut g: i32, mut m: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut p: i32 = 0;
        let mut n: i32 = 0;
        let mut f: i32 = 0;
        n = self.x_over_n(m, 65536);
        f = self.remainder;
        if f < 0 {
            n -= 1;
            f += 65536;
        }
        p = self.get_node(GLUE_SPEC_SIZE);
        let t3 = {
            let t0 = n;
            let t1 = self.width(g);
            let t2 = self.xn_over_d(self.width(g), f, 65536);
            self.mult_and_add(t0, t1, t2, 1073741823)
        };
        self.set_width(p, t3);
        self.set_type(p, self.type_(g));
        if self.type_(p) == NORMAL {
            let t7 = {
                let t4 = n;
                let t5 = self.stretch(g);
                let t6 = self.xn_over_d(self.stretch(g), f, 65536);
                self.mult_and_add(t4, t5, t6, 1073741823)
            };
            self.set_stretch(p, t7);
        } else {
            self.set_stretch(p, self.stretch(g));
        };
        self.set_subtype(p, self.subtype(g));
        if self.subtype(p) == NORMAL {
            let t11 = {
                let t8 = n;
                let t9 = self.shrink(g);
                let t10 = self.xn_over_d(self.shrink(g), f, 65536);
                self.mult_and_add(t8, t9, t10, 1073741823)
            };
            self.set_shrink(p, t11);
        } else {
            self.set_shrink(p, self.shrink(g));
        };
        ret = p;
        ret
    }
    /// The `math_kern` subroutine removes `mu_glue` from a kern node, given
    /// the value of the math unit.
    ///
    /// §900
    pub fn math_kern(&mut self, mut p: i32, mut m: i32) {
        let mut n: i32 = 0;
        let mut f: i32 = 0;
        if self.subtype(p) == MU_GLUE {
            n = self.x_over_n(m, 65536);
            f = self.remainder;
            if f < 0 {
                n -= 1;
                f += 65536;
            }
            let t3 = {
                let t0 = n;
                let t1 = self.width(p);
                let t2 = self.xn_over_d(self.width(p), f, 65536);
                self.mult_and_add(t0, t1, t2, 1073741823)
            };
            self.set_width(p, t3);
            self.set_subtype(p, EXPLICIT);
        }
    }
    /// Sometimes it is necessary to destroy an mlist. The following
    /// subroutine empties the current list, assuming that `abs(mode)=mmode`.
    ///
    /// §901
    pub fn flush_math(&mut self) {
        self.flush_node_list(self.link(self.head()));
        self.flush_node_list(self.incompleat_noad());
        self.set_link(self.head(), 0);
        self.set_tail(self.head());
        self.set_incompleat_noad(0);
    }
}
