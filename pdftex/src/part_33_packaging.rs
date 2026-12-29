//! Part 33: Packaging
//!
//! # §823
//!
//! We’re essentially done with the parts of TeX that are concerned with
//! the input (`get_next`) and the output (`ship_out`). So it’s time to
//! get heavily into the remaining part, which does the real work of typesetting.
//!
//! After lists are constructed, TeX wraps them up and puts them into boxes.
//! Two major subroutines are given the responsibility for this task: `hpack`
//! applies to horizontal lists (hlists) and `vpack` applies to vertical lists
//! (vlists). The main duty of `hpack` and `vpack` is to compute the dimensions
//! of the resulting boxes, and to adjust the glue if one of those dimensions
//! is pre-specified. The computed sizes normally enclose all of the material
//! inside the new box; but some items may stick out if negative glue is used,
//! if the box is overfull, or if a `\vbox` includes other boxes that have
//! been shifted left.
//!
//! The subroutine call `hpack(p,w,m)` returns a pointer to an `hlist_node`
//! for a box containing the hlist that starts at `p`. Parameter `w` specifies
//! a width; and parameter `m` is either ‘`exactly`’ or ‘`additional`’.  Thus,
//! `hpack(p,w,exactly)` produces a box whose width is exactly `w`, while
//! `hpack(p,w,additional)` yields a box whose width is the natural width plus
//! `w`.  It is convenient to define a macro called ‘`natural`’ to cover the
//! most common case, so that we can say `hpack(p,natural)` to get a box that
//! has the natural width of list `p`.
//!
//! Similarly, `vpack(p,w,m)` returns a pointer to a `vlist_node` for a
//! box containing the vlist that starts at `p`. In this case `w` represents
//! a height instead of a width; the parameter `m` is interpreted as in `hpack`.
//!
//! # §825
//!
//! To figure out the glue setting, `hpack` and `vpack` determine how much
//! stretchability and shrinkability are present, considering all four orders
//! of infinity. The highest order of infinity that has a nonzero coefficient
//! is then used as if no other orders were present.
//!
//! For example, suppose that the given list contains six glue nodes with
//! the respective stretchabilities 3pt, 8fill, 5fil, 6pt, `-3`fil, `-8`fill.
//! Then the total is essentially 2fil; and if a total additional space of 6pt
//! is to be achieved by stretching, the actual amounts of stretch will be
//! 0pt, 0pt, 15pt, 0pt, `-9`pt, and 0pt, since only ‘fil’ glue will be
//! considered. (The ‘fill’ glue is therefore not really stretching infinitely
//! with respect to ‘fil’; nobody would actually want that to happen.)
//!
//! The arrays `total_stretch` and `total_shrink` are used to determine how much
//! glue of each kind is present. A global variable `last_badness` is used
//! to implement `\badness`.
//!
//! # §826
//!
//! If the global variable `adjust_tail` is non-null, the `hpack` routine
//! also removes all occurrences of `ins_node`, `mark_node`, and `adjust_node`
//! items and appends the resulting material onto the list that ends at
//! location `adjust_tail`.
//!
//! # §834
//!
//! The code here implicitly uses the fact that running dimensions are
//! indicated by `null_flag`, which will be ignored in the calculations
//! because it is a highly negative number.
//!
//! # §835
//!
//! The following code is part of TeX’s inner loop; i.e., adding another
//! character of text to the user’s input will cause each of these instructions
//! to be exercised one more time.
//!
//! # §836
//!
//! Although node `q` is not necessarily the immediate predecessor of node `p`,
//! it always points to some node in the list preceding `p`. Thus, we can delete
//! nodes by moving `q` when necessary. The algorithm takes linear time, and the
//! extra computation does not intrude on the inner loop unless it is necessary
//! to make a deletion.
//!
//! # §838
//!
//! Materials in `\vadjust` used with `pre` keyword will be appended to
//! `pre_adjust_tail` instead of `adjust_tail`.
//!
//! # §840
//!
//! When we get to the present part of the program, `x` is the natural width
//! of the box being packaged.
//!
//! # §841
//!
//! If `hpack` is called with `m=cal_expand_ratio` we calculate
//! `font_expand_ratio` and return without checking for overfull or underfull box.
//!
//! # §844
//!
//! In order to provide a decent indication of where an overfull or underfull
//! box originated, we use a global variable `pack_begin_line` that is
//! set nonzero only when `hpack` is being called by the paragraph builder
//! or the alignment finishing routine.
//!
//! # §855
//!
//! When we get to the present part of the program, `x` is the natural height
//! of the box being packaged.
use super::*;
/// A box dimension is increased from the natural one.
///
/// §823
pub const ADDITIONAL: i32 = 1;
/// A box dimension is pre-specified.
///
/// §823
pub const EXACTLY: i32 = 0;
impl Tex {
    /// Scans a box specification and left brace.
    ///
    /// The parameters to `hpack` and `vpack` correspond to TeX’s primitives
    /// like ‘`\hbox` `to` `300pt`’, ‘`\hbox` `spread` `10pt`’; note
    /// that ‘`\hbox`’ with no dimension following it is equivalent to
    /// ‘`\hbox` `spread` `0pt`’.  The `scan_spec` subroutine scans such
    /// constructions in the user’s input, including the mandatory left brace that
    /// follows them, and it puts the specification onto `save_stack` so that the
    /// desired box can later be obtained by executing the following code:
    ///
    /// ~~~text
    /// \vbox{\halign{#\hfil\cr
    /// |save_ptr:=save_ptr-2;|\cr
    /// |hpack(p,saved(1),saved(0)).|\cr}}
    /// ~~~
    ///
    /// Special care is necessary to ensure that the special `save_stack` codes
    /// are placed just below the new group code, because scanning can change
    /// `save_stack` when `\csname` appears.
    ///
    /// §824
    pub fn scan_spec(&mut self, mut c: i32, mut three_codes: bool) {
        let mut s: i32 = 0;
        let mut spec_code: i32 = 0;
        'l40: {
            if three_codes {
                s = self.saved(0);
            }
            if self.scan_keyword(1234) {
                spec_code = EXACTLY;
            } else if self.scan_keyword(1235) {
                spec_code = ADDITIONAL;
            } else {
                spec_code = ADDITIONAL;
                self.cur_val = 0;
                break 'l40;
            };
            self.scan_dimen(false, false, false);
        };
        if three_codes {
            self.set_saved(0, s);
            self.save_ptr += 1;
        }
        self.set_saved(0, spec_code);
        self.set_saved(1, self.cur_val);
        self.save_ptr += 2;
        self.new_save_level(c);
        self.scan_left_brace();
    }
    /// Here is `hpack`, which is place where we do font substituting when
    /// font expansion is being used. We define some constants used when calling
    /// `hpack` to deal with font expansion.
    ///
    /// §830
    pub fn check_expand_pars(&mut self, mut f: i32) -> bool {
        let mut ret: bool = false;
        let mut k: i32 = 0;
        ret = false;
        if self.pdf_font_step[f as usize] == 0
            || self.pdf_font_stretch[f as usize] == FONT_BASE
                && self.pdf_font_shrink[f as usize] == FONT_BASE
        {
            return ret;
        }
        if self.cur_font_step < 0 {
            self.cur_font_step = self.pdf_font_step[f as usize];
        } else if self.cur_font_step != self.pdf_font_step[f as usize] {
            self.pdf_error(1029, 1236);
        }
        k = self.pdf_font_stretch[f as usize];
        if k != FONT_BASE {
            if self.max_stretch_ratio < 0 {
                self.max_stretch_ratio = self.pdf_font_expand_ratio[k as usize];
            } else if self.max_stretch_ratio
                != self.pdf_font_expand_ratio[k as usize]
            {
                self.pdf_error(1029, 1237);
            }
        }
        k = self.pdf_font_shrink[f as usize];
        if k != FONT_BASE {
            if self.max_shrink_ratio < 0 {
                self.max_shrink_ratio = -self.pdf_font_expand_ratio[k as usize];
            } else if self.max_shrink_ratio
                != -self.pdf_font_expand_ratio[k as usize]
            {
                self.pdf_error(1029, 1237);
            }
        }
        ret = true;
        ret
    }
    /// §830
    pub fn char_stretch(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        let mut dw: i32 = 0;
        let mut ef: i32 = 0;
        ret = 0;
        k = self.pdf_font_stretch[f as usize];
        ef = self.get_ef_code(f, c);
        if k != FONT_BASE && ef > 0 {
            dw = self
                .font_info[(self.width_base[k as usize]
                    + self
                        .font_info[(self.char_base[k as usize] + c) as usize]
                        .qqqq_b0()) as usize]
                .int()
                - self
                    .font_info[(self.width_base[f as usize]
                        + self
                            .font_info[(self.char_base[f as usize] + c) as usize]
                            .qqqq_b0()) as usize]
                    .int();
            if dw > 0 {
                ret = self.round_xn_over_d(dw, ef, 1000);
            }
        }
        ret
    }
    /// §830
    pub fn char_shrink(&mut self, mut f: i32, mut c: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        let mut dw: i32 = 0;
        let mut ef: i32 = 0;
        ret = 0;
        k = self.pdf_font_shrink[f as usize];
        ef = self.get_ef_code(f, c);
        if k != FONT_BASE && ef > 0 {
            dw = self
                .font_info[(self.width_base[f as usize]
                    + self
                        .font_info[(self.char_base[f as usize] + c) as usize]
                        .qqqq_b0()) as usize]
                .int()
                - self
                    .font_info[(self.width_base[k as usize]
                        + self
                            .font_info[(self.char_base[k as usize] + c) as usize]
                            .qqqq_b0()) as usize]
                    .int();
            if dw > 0 {
                ret = self.round_xn_over_d(dw, ef, 1000);
            }
        }
        ret
    }
    /// §830
    pub fn get_kern(&mut self, mut f: i32, mut lc: i32, mut rc: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut i: FourQuarters = zero();
        let mut j: FourQuarters = zero();
        let mut k: i32 = 0;
        let mut machine0_at = 0;
        'machine0: loop {
            match machine0_at {
                0 => {
                    ret = 0;
                    i = self
                        .font_info[(self.char_base[f as usize] + lc) as usize]
                        .qqqq();
                    if i.b2() % 4 != LIG_TAG {
                        return ret;
                    }
                    k = self.lig_kern_base[f as usize] + i.b3();
                    j = self.font_info[k as usize].qqqq();
                    if j.b0() <= 128 {
                        machine0_at = 2;
                        continue 'machine0;
                    }
                    k = self.lig_kern_base[f as usize] + 256 * j.b2() + j.b3();
                    machine0_at = 1;
                }
                1 => {
                    j = self.font_info[k as usize].qqqq();
                    machine0_at = 2;
                }
                _ => {
                    if j.b1() == rc && j.b0() <= 128 && j.b2() >= 128 {
                        ret = self
                            .font_info[(self.kern_base[f as usize] + 256 * j.b2()
                                + j.b3()) as usize]
                            .int();
                        return ret;
                    }
                    if j.b0() == 0 {
                        k += 1;
                    } else {
                        if j.b0() >= 128 {
                            return ret;
                        }
                        k = k + j.b0() + 1;
                    };
                    machine0_at = 1;
                    continue 'machine0;
                }
            };
        };
        ret
    }
    /// §830
    pub fn kern_stretch(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut l: i32 = 0;
        let mut r: i32 = 0;
        let mut d: i32 = 0;
        ret = 0;
        if self.prev_char_p == 0 || self.link(self.prev_char_p) != p
            || self.link(p) == 0
        {
            return ret;
        }
        l = self.prev_char_p;
        r = self.link(p);
        if !self.is_char_node(l) {
            if self.type_(l) == LIGATURE_NODE {
                l += 1;
            } else {
                return ret;
            };
        }
        if !self.is_char_node(r) {
            if self.type_(r) == LIGATURE_NODE {
                r += 1;
            } else {
                return ret;
            };
        }
        if !(self.type_(l) == self.type_(r)
            && self.pdf_font_stretch[self.type_(l) as usize] != FONT_BASE)
        {
            return ret;
        }
        d = self
            .get_kern(
                self.pdf_font_stretch[self.type_(l) as usize],
                self.subtype(l),
                self.subtype(r),
            );
        ret = {
            let t0 = d - self.width(p);
            let t1 = self.get_ef_code(self.type_(l), self.subtype(l));
            self.round_xn_over_d(t0, t1, 1000)
        };
        ret
    }
    /// §830
    pub fn kern_shrink(&mut self, mut p: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut l: i32 = 0;
        let mut r: i32 = 0;
        let mut d: i32 = 0;
        ret = 0;
        if self.prev_char_p == 0 || self.link(self.prev_char_p) != p
            || self.link(p) == 0
        {
            return ret;
        }
        l = self.prev_char_p;
        r = self.link(p);
        if !self.is_char_node(l) {
            if self.type_(l) == LIGATURE_NODE {
                l += 1;
            } else {
                return ret;
            };
        }
        if !self.is_char_node(r) {
            if self.type_(r) == LIGATURE_NODE {
                r += 1;
            } else {
                return ret;
            };
        }
        if !(self.type_(l) == self.type_(r)
            && self.pdf_font_shrink[self.type_(l) as usize] != FONT_BASE)
        {
            return ret;
        }
        d = self
            .get_kern(
                self.pdf_font_shrink[self.type_(l) as usize],
                self.subtype(l),
                self.subtype(r),
            );
        ret = {
            let t0 = self.width(p) - d;
            let t1 = self.get_ef_code(self.type_(l), self.subtype(l));
            self.round_xn_over_d(t0, t1, 1000)
        };
        ret
    }
    /// §830
    pub fn do_subst_font(&mut self, mut p: i32, mut ex_ratio: i32) {
        let mut f: i32 = 0;
        let mut k: i32 = 0;
        let mut r: i32 = 0;
        let mut ef: i32 = 0;
        if !self.is_char_node(p) && self.type_(p) == DISC_NODE {
            r = self.llink(p);
            while r != 0 {
                if self.is_char_node(r) || self.type_(r) == LIGATURE_NODE {
                    self.do_subst_font(r, ex_ratio);
                }
                r = self.link(r);
            }
            r = self.rlink(p);
            while r != 0 {
                if self.is_char_node(r) || self.type_(r) == LIGATURE_NODE {
                    self.do_subst_font(r, ex_ratio);
                }
                r = self.link(r);
            }
            return;
        }
        if self.is_char_node(p) {
            r = p;
        } else if self.type_(p) == LIGATURE_NODE {
            r = p + 1;
        } else {
            self.pdf_error(1029, 1238);
        };
        f = self.type_(r);
        ef = self.get_ef_code(f, self.subtype(r));
        if ef == 0 {
            return;
        }
        if self.pdf_font_stretch[f as usize] != FONT_BASE && ex_ratio > 0 {
            k = {
                let t0 = f;
                let t1 = self
                    .ext_xn_over_d(
                        ex_ratio * ef,
                        self
                            .pdf_font_expand_ratio[self.pdf_font_stretch[f as usize]
                            as usize],
                        1000000,
                    );
                self.expand_font(t0, t1)
            };
        } else if self.pdf_font_shrink[f as usize] != FONT_BASE && ex_ratio < 0 {
            k = {
                let t2 = f;
                let t3 = self
                    .ext_xn_over_d(
                        ex_ratio * ef,
                        -self
                            .pdf_font_expand_ratio[self.pdf_font_shrink[f as usize]
                            as usize],
                        1000000,
                    );
                self.expand_font(t2, t3)
            };
        } else {
            k = f;
        };
        if k != f {
            self.set_type(r, k);
            if !self.is_char_node(p) {
                r = self.lig_ptr(p);
                while r != 0 {
                    self.set_type(r, k);
                    r = self.link(r);
                }
            }
        }
    }
    /// §830
    pub fn char_pw(&mut self, mut p: i32, mut side: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut f: i32 = 0;
        let mut c: i32 = 0;
        ret = 0;
        if side == 0 {
            self.last_leftmost_char = 0;
        } else {
            self.last_rightmost_char = 0;
        };
        if p == 0 {
            return ret;
        }
        if !self.is_char_node(p) {
            if self.type_(p) == LIGATURE_NODE {
                p += 1;
            } else {
                return ret;
            };
        }
        f = self.type_(p);
        if side == 0 {
            c = self.get_lp_code(f, self.subtype(p));
            self.last_leftmost_char = p;
        } else {
            c = self.get_rp_code(f, self.subtype(p));
            self.last_rightmost_char = p;
        };
        if c == 0 {
            return ret;
        }
        ret = self
            .round_xn_over_d(
                self
                    .font_info[(QUAD_CODE + self.param_base[f as usize]) as usize]
                    .int(),
                c,
                1000,
            );
        ret
    }
    /// §830
    pub fn new_margin_kern(&mut self, mut w: i32, mut p: i32, mut side: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut k: i32 = 0;
        k = self.get_node(MARGIN_KERN_NODE_SIZE);
        self.set_type(k, MARGIN_KERN_NODE);
        self.set_subtype(k, side);
        self.set_width(k, w);
        if p == 0 {
            self.pdf_error(1239, 1240);
        }
        self.set_margin_char(k, self.avail);
        if self.margin_char(k) == 0 {
            let t0 = self.get_avail();
            self.set_margin_char(k, t0);
        } else {
            self.avail = self.link(self.margin_char(k));
            self.set_link(self.margin_char(k), 0);
            self.dyn_used += 1;
        };
        self.set_subtype(self.margin_char(k), self.subtype(p));
        self.set_type(self.margin_char(k), self.type_(p));
        ret = k;
        ret
    }
    /// §830
    pub fn hpack(&mut self, mut p: i32, mut w: i32, mut m: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut r: i32 = 0;
        let mut q: i32 = 0;
        let mut h: i32 = 0;
        let mut d: i32 = 0;
        let mut x: i32 = 0;
        let mut s: i32 = 0;
        let mut g: i32 = 0;
        let mut o: i32 = 0;
        let mut f: i32 = 0;
        let mut i: FourQuarters = zero();
        let mut hd: i32 = 0;
        let mut font_stretch: i32 = 0;
        let mut font_shrink: i32 = 0;
        let mut k: i32 = 0;
        let mut machine0_at = 0;
        'machine0: loop {
            match machine0_at {
                0 => {
                    self.last_badness = 0;
                    r = self.get_node(BOX_NODE_SIZE);
                    self.set_type(r, HLIST_NODE);
                    self.set_subtype(r, MIN_QUARTERWORD);
                    self.set_shift_amount(r, 0);
                    q = r + LIST_OFFSET;
                    self.set_link(q, p);
                    if m == 2 {
                        self.prev_char_p = 0;
                        font_stretch = 0;
                        font_shrink = 0;
                        self.font_expand_ratio = 0;
                    }
                    h = 0;
                    d = 0;
                    x = 0;
                    self.total_stretch[0] = 0;
                    self.total_shrink[0] = 0;
                    self.total_stretch[1] = 0;
                    self.total_shrink[1] = 0;
                    self.total_stretch[2] = 0;
                    self.total_shrink[2] = 0;
                    self.total_stretch[3] = 0;
                    self.total_shrink[3] = 0;
                    if self.texxet_en() {
                        self.temp_ptr = self.get_avail();
                        self.set_info(self.temp_ptr, BEFORE);
                        self.set_link(self.temp_ptr, self.lr_ptr);
                        self.lr_ptr = self.temp_ptr;
                    }
                    while p != 0 {
                        'l21_loop: loop {
                            while self.is_char_node(p) {
                                if m >= 2 {
                                    self.prev_char_p = p;
                                    match m {
                                        2 => {
                                            f = self.type_(p);
                                            font_stretch = font_stretch
                                                + self.char_stretch(f, self.subtype(p));
                                            font_shrink = font_shrink
                                                + self.char_shrink(f, self.subtype(p));
                                        }
                                        3 => {
                                            self.do_subst_font(p, self.font_expand_ratio);
                                        }
                                        _ => {}
                                    };
                                }
                                f = self.type_(p);
                                i = self
                                    .font_info[(self.char_base[f as usize] + self.subtype(p))
                                        as usize]
                                    .qqqq();
                                hd = i.b1();
                                x
                                    += self
                                        .font_info[(self.width_base[f as usize] + i.b0()) as usize]
                                        .int();
                                s = self
                                    .font_info[(self.height_base[f as usize] + hd / 16)
                                        as usize]
                                    .int();
                                if s > h {
                                    h = s;
                                }
                                s = self
                                    .font_info[(self.depth_base[f as usize] + hd % 16) as usize]
                                    .int();
                                if s > d {
                                    d = s;
                                }
                                p = self.link(p);
                            }
                            if p != 0 {
                                match self.type_(p) {
                                    HLIST_NODE | VLIST_NODE | RULE_NODE | UNSET_NODE => {
                                        x += self.width(p);
                                        if self.type_(p) >= RULE_NODE {
                                            s = 0;
                                        } else {
                                            s = self.shift_amount(p);
                                        };
                                        if self.height(p) - s > h {
                                            h = self.height(p) - s;
                                        }
                                        if self.depth(p) + s > d {
                                            d = self.depth(p) + s;
                                        }
                                    }
                                    INS_NODE | MARK_NODE | ADJUST_NODE => {
                                        if self.adjust_tail != 0 || self.pre_adjust_tail != 0 {
                                            while self.link(q) != p {
                                                q = self.link(q);
                                            }
                                            if self.type_(p) == ADJUST_NODE {
                                                if self.subtype(p) != 0 {
                                                    if self.pre_adjust_tail == 0 {
                                                        self.confusion(1241);
                                                    }
                                                    self.set_link(self.pre_adjust_tail, self.adjust_ptr(p));
                                                    while self.link(self.pre_adjust_tail) != 0 {
                                                        self.pre_adjust_tail = self.link(self.pre_adjust_tail);
                                                    }
                                                } else {
                                                    if self.adjust_tail == 0 {
                                                        self.confusion(1241);
                                                    }
                                                    self.set_link(self.adjust_tail, self.adjust_ptr(p));
                                                    while self.link(self.adjust_tail) != 0 {
                                                        self.adjust_tail = self.link(self.adjust_tail);
                                                    }
                                                };
                                                p = self.link(p);
                                                self.free_node(self.link(q), SMALL_NODE_SIZE);
                                            } else {
                                                self.set_link(self.adjust_tail, p);
                                                self.adjust_tail = p;
                                                p = self.link(p);
                                            };
                                            self.set_link(q, p);
                                            p = q;
                                        }
                                    }
                                    WHATSIT_NODE => {
                                        if self.subtype(p) == 12 || self.subtype(p) == 14 {
                                            x += self.pdf_width(p);
                                            s = 0;
                                            if self.pdf_height(p) - s > h {
                                                h = self.pdf_height(p) - s;
                                            }
                                            if self.pdf_depth(p) + s > d {
                                                d = self.pdf_depth(p) + s;
                                            }
                                        }
                                    }
                                    GLUE_NODE => {
                                        g = self.llink(p);
                                        x += self.width(g);
                                        o = self.type_(g);
                                        self.total_stretch[o as usize] = self
                                            .total_stretch[o as usize] + self.stretch(g);
                                        o = self.subtype(g);
                                        self.total_shrink[o as usize] = self
                                            .total_shrink[o as usize] + self.shrink(g);
                                        if self.subtype(p) >= A_LEADERS {
                                            g = self.rlink(p);
                                            if self.height(g) > h {
                                                h = self.height(g);
                                            }
                                            if self.depth(g) > d {
                                                d = self.depth(g);
                                            }
                                        }
                                    }
                                    MARGIN_KERN_NODE => {
                                        if m == 2 {
                                            f = self.type_(self.margin_char(p));
                                            self.do_subst_font(self.margin_char(p), 1000);
                                            if f != self.type_(self.margin_char(p)) {
                                                font_stretch = font_stretch - self.width(p)
                                                    - self.char_pw(self.margin_char(p), self.subtype(p));
                                            }
                                            self.set_type(self.margin_char(p), f);
                                            self.do_subst_font(self.margin_char(p), -1000);
                                            if f != self.type_(self.margin_char(p)) {
                                                font_shrink = font_shrink - self.width(p)
                                                    - self.char_pw(self.margin_char(p), self.subtype(p));
                                            }
                                            self.set_type(self.margin_char(p), f);
                                        } else if m == 3 {
                                            self.do_subst_font(
                                                self.margin_char(p),
                                                self.font_expand_ratio,
                                            );
                                            let t1 = -self
                                                .char_pw(self.margin_char(p), self.subtype(p));
                                            self.set_width(p, t1);
                                        }
                                        x += self.width(p);
                                    }
                                    KERN_NODE => {
                                        if self.subtype(p) == NORMAL {
                                            if m == 2 {
                                                font_stretch = font_stretch + self.kern_stretch(p);
                                                font_shrink = font_shrink + self.kern_shrink(p);
                                            } else if m == 3 {
                                                if self.font_expand_ratio > 0 {
                                                    k = self.kern_stretch(p);
                                                } else if self.font_expand_ratio < 0 {
                                                    k = self.kern_shrink(p);
                                                } else {
                                                    self.pdfassert(false);
                                                };
                                                if k != 0 {
                                                    if self.is_char_node(self.link(p)) {
                                                        let t2 = self
                                                            .get_kern(
                                                                self.type_(self.prev_char_p),
                                                                self.subtype(self.prev_char_p),
                                                                self.subtype(self.link(p)),
                                                            );
                                                        self.set_width(p, t2);
                                                    } else if self.type_(self.link(p)) == LIGATURE_NODE {
                                                        let t3 = self
                                                            .get_kern(
                                                                self.type_(self.prev_char_p),
                                                                self.subtype(self.prev_char_p),
                                                                self.subtype(self.link(p) + 1),
                                                            );
                                                        self.set_width(p, t3);
                                                    }
                                                }
                                            }
                                        }
                                        x += self.width(p);
                                    }
                                    MATH_NODE => {
                                        x += self.width(p);
                                        if self.texxet_en() {
                                            if odd(self.subtype(p)) {
                                                if self.info(self.lr_ptr) == self.end_lr_type(p) {
                                                    self.temp_ptr = self.lr_ptr;
                                                    self.lr_ptr = self.link(self.temp_ptr);
                                                    self.set_link(self.temp_ptr, self.avail);
                                                    self.avail = self.temp_ptr;
                                                    self.dyn_used -= 1;
                                                } else {
                                                    self.lr_problems += 1;
                                                    self.set_type(p, KERN_NODE);
                                                    self.set_subtype(p, EXPLICIT);
                                                };
                                            } else {
                                                self.temp_ptr = self.get_avail();
                                                self.set_info(self.temp_ptr, self.end_lr_type(p));
                                                self.set_link(self.temp_ptr, self.lr_ptr);
                                                self.lr_ptr = self.temp_ptr;
                                            };
                                        }
                                    }
                                    LIGATURE_NODE => {
                                        if m == 3 {
                                            self.do_subst_font(p, self.font_expand_ratio);
                                        }
                                        self.mem[4999987] = self.mem[(p + 1) as usize];
                                        self.set_link(4999987, self.link(p));
                                        p = 4999987;
                                        continue 'l21_loop;
                                    }
                                    DISC_NODE => {
                                        if m == 3 {
                                            self.do_subst_font(p, self.font_expand_ratio);
                                        }
                                    }
                                    _ => {}
                                };
                                p = self.link(p);
                            }
                            break 'l21_loop;
                        };
                    }
                    if self.adjust_tail != 0 {
                        self.set_link(self.adjust_tail, 0);
                    }
                    if self.pre_adjust_tail != 0 {
                        self.set_link(self.pre_adjust_tail, 0);
                    }
                    self.set_height(r, h);
                    self.set_depth(r, d);
                    if m == ADDITIONAL {
                        w = x + w;
                    }
                    self.set_width(r, w);
                    x = w - x;
                    if x == 0 {
                        self.set_glue_sign(r, NORMAL);
                        self.set_glue_order(r, NORMAL);
                        self.set_glue_set(r, 0.0);
                        machine0_at = 2;
                        continue 'machine0;
                    } else if x > 0 {
                        if self.total_stretch[3] != 0 {
                            o = FILLL;
                        } else if self.total_stretch[2] != 0 {
                            o = FILL;
                        } else if self.total_stretch[1] != 0 {
                            o = FIL;
                        } else {
                            o = NORMAL;
                        };
                        if m == 2 && o == NORMAL && font_stretch > 0 {
                            self.font_expand_ratio = self
                                .divide_scaled(x, font_stretch, 3);
                            machine0_at = 2;
                            continue 'machine0;
                        }
                        self.set_glue_order(r, o);
                        self.set_glue_sign(r, STRETCHING);
                        if self.total_stretch[o as usize] != 0 {
                            self.set_glue_set(
                                r,
                                x as f64 / self.total_stretch[o as usize] as f64,
                            );
                        } else {
                            self.set_glue_sign(r, NORMAL);
                            self.set_glue_set(r, 0.0);
                        };
                        if o == NORMAL {
                            if self.list_ptr(r) != 0 {
                                self.last_badness = self.badness(x, self.total_stretch[0]);
                                if self.last_badness > self.hbadness() {
                                    self.print_ln();
                                    if self.last_badness > 100 {
                                        self.print_nl(1242);
                                    } else {
                                        self.print_nl(1243);
                                    };
                                    self.print(1244);
                                    self.print_int(self.last_badness);
                                    machine0_at = 1;
                                    continue 'machine0;
                                }
                            }
                        }
                        machine0_at = 2;
                        continue 'machine0;
                    } else {
                        if self.total_shrink[3] != 0 {
                            o = FILLL;
                        } else if self.total_shrink[2] != 0 {
                            o = FILL;
                        } else if self.total_shrink[1] != 0 {
                            o = FIL;
                        } else {
                            o = NORMAL;
                        };
                        if m == 2 && o == NORMAL && font_shrink > 0 {
                            self.font_expand_ratio = self
                                .divide_scaled(x, font_shrink, 3);
                            machine0_at = 2;
                            continue 'machine0;
                        }
                        self.set_glue_order(r, o);
                        self.set_glue_sign(r, SHRINKING);
                        if self.total_shrink[o as usize] != 0 {
                            self.set_glue_set(
                                r,
                                -x as f64 / self.total_shrink[o as usize] as f64,
                            );
                        } else {
                            self.set_glue_sign(r, NORMAL);
                            self.set_glue_set(r, 0.0);
                        };
                        if self.total_shrink[o as usize] < -x && o == NORMAL
                            && self.list_ptr(r) != 0
                        {
                            self.last_badness = 1000000;
                            self.set_glue_set(r, 1.0);
                            if -x - self.total_shrink[0] > self.hfuzz()
                                || self.hbadness() < 100
                            {
                                if self.overfull_rule() > 0
                                    && -x - self.total_shrink[0] > self.hfuzz()
                                {
                                    while self.link(q) != 0 {
                                        q = self.link(q);
                                    }
                                    let t4 = self.new_rule();
                                    self.set_link(q, t4);
                                    self.set_width(self.link(q), self.overfull_rule());
                                }
                                self.print_ln();
                                self.print_nl(1250);
                                self.print_scaled(-x - self.total_shrink[0]);
                                self.print(1251);
                                machine0_at = 1;
                                continue 'machine0;
                            }
                        } else if o == NORMAL {
                            if self.list_ptr(r) != 0 {
                                self.last_badness = self.badness(-x, self.total_shrink[0]);
                                if self.last_badness > self.hbadness() {
                                    self.print_ln();
                                    self.print_nl(1252);
                                    self.print_int(self.last_badness);
                                    machine0_at = 1;
                                    continue 'machine0;
                                }
                            }
                        }
                        machine0_at = 2;
                        continue 'machine0;
                    };
                }
                1 => {
                    if self.output_active {
                        self.print(1245);
                    } else {
                        if self.pack_begin_line != 0 {
                            if self.pack_begin_line > 0 {
                                self.print(1246);
                            } else {
                                self.print(1247);
                            };
                            self.print_int((self.pack_begin_line).abs());
                            self.print(1248);
                        } else {
                            self.print(1249);
                        };
                        self.print_int(self.line);
                    };
                    self.print_ln();
                    self.font_in_short_display = FONT_BASE;
                    self.short_display(self.list_ptr(r));
                    self.print_ln();
                    self.begin_diagnostic();
                    self.show_box(r);
                    self.end_diagnostic(true);
                    machine0_at = 2;
                }
                _ => {
                    if self.texxet_en() {
                        if self.info(self.lr_ptr) != BEFORE {
                            while self.link(q) != 0 {
                                q = self.link(q);
                            }
                            loop {
                                self.temp_ptr = q;
                                q = self.new_math(0, self.info(self.lr_ptr));
                                self.set_link(self.temp_ptr, q);
                                self.lr_problems += 10000;
                                self.temp_ptr = self.lr_ptr;
                                self.lr_ptr = self.link(self.temp_ptr);
                                self.set_link(self.temp_ptr, self.avail);
                                self.avail = self.temp_ptr;
                                self.dyn_used -= 1;
                                if self.info(self.lr_ptr) == BEFORE {
                                    break;
                                }
                            };
                        }
                        if self.lr_problems > 0 {
                            self.print_ln();
                            self.print_nl(2006);
                            self.print_int(self.lr_problems / 10000);
                            self.print(2007);
                            self.print_int(self.lr_problems % 10000);
                            self.print(2008);
                            self.lr_problems = 0;
                            machine0_at = 1;
                            continue 'machine0;
                        }
                        self.temp_ptr = self.lr_ptr;
                        self.lr_ptr = self.link(self.temp_ptr);
                        self.set_link(self.temp_ptr, self.avail);
                        self.avail = self.temp_ptr;
                        self.dyn_used -= 1;
                        if self.lr_ptr != 0 {
                            self.confusion(2005);
                        }
                    }
                    if m == 2 && self.font_expand_ratio != 0 {
                        self.font_expand_ratio = self
                            .fix_int(self.font_expand_ratio, -1000, 1000);
                        q = self.list_ptr(r);
                        self.free_node(r, BOX_NODE_SIZE);
                        r = self.hpack(q, w, 3);
                    }
                    ret = r;
                    break 'machine0;
                }
            };
        };
        ret
    }
    /// The `vpack` subroutine is actually a special case of a slightly more
    /// general routine called `vpackage`, which has four parameters. The fourth
    /// parameter, which is `max_dimen` in the case of `vpack`, specifies the
    /// maximum depth of the page box that is constructed. The depth is first
    /// computed by the normal rules; if it exceeds this limit, the reference
    /// point is simply moved down until the limiting depth is attained.
    ///
    /// §851
    pub fn vpackage(
        &mut self,
        mut p: i32,
        mut h: i32,
        mut m: i32,
        mut l: i32,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut r: i32 = 0;
        let mut w: i32 = 0;
        let mut d: i32 = 0;
        let mut x: i32 = 0;
        let mut s: i32 = 0;
        let mut g: i32 = 0;
        let mut o: i32 = 0;
        'l10: {
            'l50: {
                self.last_badness = 0;
                r = self.get_node(BOX_NODE_SIZE);
                self.set_type(r, VLIST_NODE);
                self.set_subtype(r, MIN_QUARTERWORD);
                self.set_shift_amount(r, 0);
                self.set_list_ptr(r, p);
                w = 0;
                d = 0;
                x = 0;
                self.total_stretch[0] = 0;
                self.total_shrink[0] = 0;
                self.total_stretch[1] = 0;
                self.total_shrink[1] = 0;
                self.total_stretch[2] = 0;
                self.total_shrink[2] = 0;
                self.total_stretch[3] = 0;
                self.total_shrink[3] = 0;
                while p != 0 {
                    if self.is_char_node(p) {
                        self.confusion(1253);
                    } else {
                        match self.type_(p) {
                            HLIST_NODE | VLIST_NODE | RULE_NODE | UNSET_NODE => {
                                x = x + d + self.height(p);
                                d = self.depth(p);
                                if self.type_(p) >= RULE_NODE {
                                    s = 0;
                                } else {
                                    s = self.shift_amount(p);
                                };
                                if self.width(p) + s > w {
                                    w = self.width(p) + s;
                                }
                            }
                            WHATSIT_NODE => {
                                if self.subtype(p) == 12 || self.subtype(p) == 14 {
                                    x = x + d + self.pdf_height(p);
                                    d = self.pdf_depth(p);
                                    s = 0;
                                    if self.pdf_width(p) + s > w {
                                        w = self.pdf_width(p) + s;
                                    }
                                }
                            }
                            GLUE_NODE => {
                                x += d;
                                d = 0;
                                g = self.llink(p);
                                x += self.width(g);
                                o = self.type_(g);
                                self.total_stretch[o as usize] = self
                                    .total_stretch[o as usize] + self.stretch(g);
                                o = self.subtype(g);
                                self.total_shrink[o as usize] = self
                                    .total_shrink[o as usize] + self.shrink(g);
                                if self.subtype(p) >= A_LEADERS {
                                    g = self.rlink(p);
                                    if self.width(g) > w {
                                        w = self.width(g);
                                    }
                                }
                            }
                            KERN_NODE => {
                                x = x + d + self.width(p);
                                d = 0;
                            }
                            _ => {}
                        };
                    };
                    p = self.link(p);
                }
                self.set_width(r, w);
                if d > l {
                    x = x + d - l;
                    self.set_depth(r, l);
                } else {
                    self.set_depth(r, d);
                };
                if m == ADDITIONAL {
                    h = x + h;
                }
                self.set_height(r, h);
                x = h - x;
                if x == 0 {
                    self.set_glue_sign(r, NORMAL);
                    self.set_glue_order(r, NORMAL);
                    self.set_glue_set(r, 0.0);
                    break 'l10;
                } else if x > 0 {
                    if self.total_stretch[3] != 0 {
                        o = FILLL;
                    } else if self.total_stretch[2] != 0 {
                        o = FILL;
                    } else if self.total_stretch[1] != 0 {
                        o = FIL;
                    } else {
                        o = NORMAL;
                    };
                    self.set_glue_order(r, o);
                    self.set_glue_sign(r, STRETCHING);
                    if self.total_stretch[o as usize] != 0 {
                        self.set_glue_set(
                            r,
                            x as f64 / self.total_stretch[o as usize] as f64,
                        );
                    } else {
                        self.set_glue_sign(r, NORMAL);
                        self.set_glue_set(r, 0.0);
                    };
                    if o == NORMAL {
                        if self.list_ptr(r) != 0 {
                            self.last_badness = self.badness(x, self.total_stretch[0]);
                            if self.last_badness > self.vbadness() {
                                self.print_ln();
                                if self.last_badness > 100 {
                                    self.print_nl(1242);
                                } else {
                                    self.print_nl(1243);
                                };
                                self.print(1254);
                                self.print_int(self.last_badness);
                                break 'l50;
                            }
                        }
                    }
                    break 'l10;
                } else {
                    if self.total_shrink[3] != 0 {
                        o = FILLL;
                    } else if self.total_shrink[2] != 0 {
                        o = FILL;
                    } else if self.total_shrink[1] != 0 {
                        o = FIL;
                    } else {
                        o = NORMAL;
                    };
                    self.set_glue_order(r, o);
                    self.set_glue_sign(r, SHRINKING);
                    if self.total_shrink[o as usize] != 0 {
                        self.set_glue_set(
                            r,
                            -x as f64 / self.total_shrink[o as usize] as f64,
                        );
                    } else {
                        self.set_glue_sign(r, NORMAL);
                        self.set_glue_set(r, 0.0);
                    };
                    if self.total_shrink[o as usize] < -x && o == NORMAL
                        && self.list_ptr(r) != 0
                    {
                        self.last_badness = 1000000;
                        self.set_glue_set(r, 1.0);
                        if -x - self.total_shrink[0] > self.vfuzz()
                            || self.vbadness() < 100
                        {
                            self.print_ln();
                            self.print_nl(1255);
                            self.print_scaled(-x - self.total_shrink[0]);
                            self.print(1256);
                            break 'l50;
                        }
                    } else if o == NORMAL {
                        if self.list_ptr(r) != 0 {
                            self.last_badness = self.badness(-x, self.total_shrink[0]);
                            if self.last_badness > self.vbadness() {
                                self.print_ln();
                                self.print_nl(1257);
                                self.print_int(self.last_badness);
                                break 'l50;
                            }
                        }
                    }
                    break 'l10;
                };
            };
            if self.output_active {
                self.print(1245);
            } else {
                if self.pack_begin_line != 0 {
                    self.print(1247);
                    self.print_int((self.pack_begin_line).abs());
                    self.print(1248);
                } else {
                    self.print(1249);
                };
                self.print_int(self.line);
                self.print_ln();
            };
            self.begin_diagnostic();
            self.show_box(r);
            self.end_diagnostic(true);
        };
        ret = r;
        ret
    }
    /// When a box is being appended to the current vertical list, the
    /// baselineskip calculation is handled by the `append_to_vlist` routine.
    ///
    /// §862
    pub fn append_to_vlist(&mut self, mut b: i32) {
        let mut d: i32 = 0;
        let mut p: i32 = 0;
        if self.prev_depth() > self.pdf_ignored_dimen() {
            d = self.width(self.baseline_skip()) - self.prev_depth()
                - self.height(b);
            if d < self.line_skip_limit() {
                p = self.new_param_glue(LINE_SKIP_CODE);
            } else {
                p = self.new_skip_param(BASELINE_SKIP_CODE);
                self.set_width(self.temp_ptr, d);
            };
            self.set_link(self.tail(), p);
            self.set_tail(p);
        }
        self.set_link(self.tail(), b);
        self.set_tail(b);
        self.set_prev_depth(self.depth(b));
    }
}
