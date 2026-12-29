//! Part 36: Typesetting math formulas
//!
//! # §902
//!
//! TeX’s most important routine for dealing with formulas is called
//! `mlist_to_hlist`.  After a formula has been scanned and represented as an
//! mlist, this routine converts it to an hlist that can be placed into a box
//! or incorporated into the text of a paragraph. There are three implicit
//! parameters, passed in global variables: `cur_mlist` points to the first
//! node or noad in the given mlist (and it might be `null`); `cur_style` is a
//! style code; and `mlist_penalties` is `true` if penalty nodes for potential
//! line breaks are to be inserted into the resulting hlist. After
//! `mlist_to_hlist` has acted, `link(temp_head)` points to the translated hlist.
//!
//! Since mlists can be inside mlists, the procedure is recursive. And since this
//! is not part of TeX’s inner loop, the program has been written in a manner
//! that stresses compactness over efficiency.
//!
//! # §904
//!
//! Here we save memory space in a common case.
//!
//! # §907
//!
//! The outputs of `fetch` are placed in global variables.
//!
//! # §908
//!
//! We need to do a lot of different things, so `mlist_to_hlist` makes two
//! passes over the given mlist.
//!
//! The first pass does most of the processing: It removes “mu” spacing from
//! glue, it recursively evaluates all subsidiary mlists so that only the
//! top-level mlist remains to be handled, it puts fractions and square roots
//! and such things into boxes, it attaches subscripts and superscripts, and
//! it computes the overall height and depth of the top-level mlist so that
//! the size of delimiters for a `left_noad` and a `right_noad` will be known.
//! The hlist resulting from each noad is recorded in that noad’s `new_hlist`
//! field, an integer field that replaces the `nucleus` or `thickness`.
//!
//! The second pass eliminates all noads and inserts the correct glue and
//! penalties between nodes.
//!
//! # §910
//!
//! We use the fact that no character nodes appear in an mlist, hence
//! the field `type(q)` is always present.
//!
//! # §911
//!
//! One of the things we must do on the first pass is change a `bin_noad` to
//! an `ord_noad` if the `bin_noad` is not in the context of a binary operator.
//! The values of `r` and `r_type` make this fairly easy.
//!
//! # §915
//!
//! Conditional math glue (‘`\nonscript`’) results in a `glue_node`
//! pointing to `zero_glue`, with `subtype(q)=cond_math_glue`; in such a case
//! the node following will be eliminated if it is a glue or kern node and if the
//! current size is different from `text_size`. Unconditional math glue
//! (‘`\muskip`’) is converted to normal glue by multiplying the dimensions
//! by `cur_mu`.
//!
//! # §928
//!
//! The numerator and denominator must be separated by a certain minimum
//! clearance, called `clr` in the following program. The difference between
//! `clr` and the actual clearance is twice `delta`.
//!
//! # §929
//!
//! In the case of a fraction line, the minimum clearance depends on the actual
//! thickness of the line.
//!
//! # §933
//!
//! The following program builds a vlist box `v` for displayed limits. The
//! width of the box is not affected by the fact that the limits may be skewed.
//!
//! # §934
//!
//! We use `shift_up` and `shift_down` in the following program for the
//! amount of glue between the displayed operator `y` and its limits `x` and
//! `z`. The vlist inside box `v` will consist of `x` followed by `y` followed
//! by `z`, with kern nodes for the spaces between and around them.
//!
//! # §936
//!
//! Note that a ligature between an `ord_noad` and another kind of noad
//! is replaced by an `ord_noad`, when the two noads collapse into one.
//! But we could make a parenthesis (say) change shape when it follows
//! certain letters. Presumably a font designer will define such
//! ligatures only when this convention makes sense.
//!
//! ~~~text
//! \chardef\?='174 % vertical line to indicate character retention
//! ~~~
//!
//! # §937
//!
//! When we get to the following part of the program, we have “fallen through”
//! from cases that did not lead to `check_dimensions` or `done_with_noad` or
//! `done_with_node`. Thus, `q` points to a noad whose nucleus may need to be
//! converted to an hlist, and whose subscripts and superscripts need to be
//! appended if they are present.
//!
//! If `nucleus(q)` is not a `math_char`, the variable `delta` is the amount
//! by which a superscript should be moved right with respect to a subscript
//! when both are present.
//!
//! # §940
//!
//! When there is a subscript without a superscript, the top of the subscript
//! should not exceed the baseline plus four-fifths of the x-height.
//!
//! # §941
//!
//! The bottom of a superscript should never descend below the baseline plus
//! one-fourth of the x-height.
//!
//! # §942
//!
//! When both subscript and superscript are present, the subscript must be
//! separated from the superscript by at least four times `default_rule_thickness`.
//! If this condition would be violated, the subscript moves down, after which
//! both subscript and superscript move up so that the bottom of the superscript
//! is at least as high as the baseline plus four-fifths of the x-height.
//!
//! # §943
//!
//! We have now tied up all the loose ends of the first pass of `mlist_to_hlist`.
//! The second pass simply goes through and hooks everything together with the
//! proper glue and penalties. It also handles the `left_noad` and `right_noad` that
//! might be present, since `max_h` and `max_d` are now known. Variable `p` points
//! to a node at the current end of the final hlist.
//!
//! # §944
//!
//! Just before doing the big `case` switch in the second pass, the program
//! sets up default values so that most of the branches are short.
//!
//! # §947
//!
//! The inter-element spacing in math formulas depends on an `8×8` table that
//! TeX preloads as a 64-digit string. The elements of this string have the
//! following significance:
//!
//! ~~~text
//! \vbox{\halign{#\hfil\cr
//! \.0 means no space;\cr
//! \.1 means a conditional thin space (\.{\\nonscript\\mskip\\thinmuskip});\cr
//! \.2 means a thin space (\.{\\mskip\\thinmuskip});\cr
//! \.3 means a conditional medium space
//!   (\.{\\nonscript\\mskip\\medmuskip});\cr
//! \.4 means a conditional thick space
//!   (\.{\\nonscript\\mskip\\thickmuskip});\cr
//! \.* means an impossible case.\cr}}
//! ~~~
//!
//! This is all pretty cryptic, but *The TeXbook* explains what is
//! supposed to happen, and the string makes it happen.
//!
//! A global variable `magic_offset` is computed so that if `a` and `b` are
//! in the range `ord_noad..inner_noad`, then `str_pool[a*8+b+magic_offset]`
//! is the digit for spacing between noad types `a` and `b`.
//!
//! If Pascal had provided a good way to preload constant arrays, this part of
//! the program would not have been so strange.
//!
//! # §950
//!
//! We insert a penalty node after the hlist entries of noad `q` if `pen`
//! is not an “infinite” penalty, and if the node immediately following `q`
//! is not a penalty node or a `rel_noad` or absent entirely.
use super::*;
/// §947
pub const MATH_SPACING: i32 = 1291;
impl Tex {
    /// The translation of an mlist.
    ///
    /// §908
    pub fn new_hlist(&self, p: i32) -> i32 {
        self.mem[(p + 1) as usize].int()
    }
    /// The translation of an mlist.
    ///
    /// §908
    pub fn set_new_hlist(&mut self, p: i32, v: i32) {
        self.mem[(p + 1) as usize].set_int(v);
    }
    /// The recursion in `mlist_to_hlist` is due primarily to a subroutine
    /// called `clean_box` that puts a given noad field into a box using a given
    /// math style; `mlist_to_hlist` can call `clean_box`, which can call
    /// `mlist_to_hlist`.
    ///
    /// The box returned by `clean_box` is “clean” in the
    /// sense that its `shift_amount` is zero.
    ///
    /// §903
    pub fn clean_box(&mut self, mut p: i32, mut s: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut q: i32 = 0;
        let mut save_style: i32 = 0;
        let mut x: i32 = 0;
        let mut r: i32 = 0;
        'l40: {
            match self.link(p) {
                MATH_CHAR => {
                    self.cur_mlist = self.new_noad();
                    self.mem[(self.cur_mlist + 1) as usize] = self.mem[p as usize];
                }
                SUB_BOX => {
                    q = self.info(p);
                    break 'l40;
                }
                SUB_MLIST => {
                    self.cur_mlist = self.info(p);
                }
                _ => {
                    q = self.new_null_box();
                    break 'l40;
                }
            };
            save_style = self.cur_style;
            self.cur_style = s;
            self.mlist_penalties = false;
            self.mlist_to_hlist();
            q = self.link(4999996);
            self.cur_style = save_style;
            if self.cur_style < SCRIPT_STYLE {
                self.cur_size = TEXT_SIZE;
            } else {
                self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
            };
            self.cur_mu = self
                .x_over_n(
                    self
                        .font_info[(6
                            + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                            as usize]
                        .int(),
                    18,
                );
        };
        if self.is_char_node(q) || q == 0 {
            x = self.hpack(q, 0, ADDITIONAL);
        } else if self.link(q) == 0 && self.type_(q) <= VLIST_NODE
            && self.shift_amount(q) == 0
        {
            x = q;
        } else {
            x = self.hpack(q, 0, ADDITIONAL);
        };
        q = self.list_ptr(x);
        if self.is_char_node(q) {
            r = self.link(q);
            if r != 0 {
                if self.link(r) == 0 {
                    if !self.is_char_node(r) {
                        if self.type_(r) == KERN_NODE {
                            self.free_node(r, SMALL_NODE_SIZE);
                            self.set_link(q, 0);
                        }
                    }
                }
            }
        }
        ret = x;
        ret
    }
    /// Unpack the `math_char` field `a`.
    ///
    /// It is convenient to have a procedure that converts a `math_char`
    /// field to an “unpacked” form. The `fetch` routine sets `cur_f`, `cur_c`,
    /// and `cur_i` to the font code, character code, and character information bytes of
    /// a given noad field. It also takes care of issuing error messages for
    /// nonexistent characters; in such cases, `char_exists(cur_i)` will be `false`
    /// after `fetch` has acted, and the field will also have been reset to `empty`.
    ///
    /// §905
    pub fn fetch(&mut self, mut a: i32) {
        self.cur_c = self.subtype(a);
        self.cur_f = self.fam_fnt(self.type_(a) + self.cur_size);
        if self.cur_f == FONT_BASE {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(347);
            self.print_size(self.cur_size);
            self.print_char(32);
            self.print_int(self.type_(a));
            self.print(1283);
            self.print(self.cur_c);
            self.print_char(41);
            self.help_ptr = 4;
            self.help_line[3] = 1284;
            self.help_line[2] = 1285;
            self.help_line[1] = 1286;
            self.help_line[0] = 1287;
            self.error();
            self.cur_i = self.null_character;
            self.set_link(a, EMPTY);
        } else {
            if self.cur_c >= self.font_bc[self.cur_f as usize] as i32
                && self.cur_c <= self.font_ec[self.cur_f as usize] as i32
            {
                self.cur_i = self
                    .font_info[(self.char_base[self.cur_f as usize] + self.cur_c)
                        as usize]
                    .qqqq();
            } else {
                self.cur_i = self.null_character;
            };
            if !(self.cur_i.b0() > MIN_QUARTERWORD) {
                self.char_warning(self.cur_f, self.cur_c);
                self.set_link(a, EMPTY);
                self.cur_i = self.null_character;
            }
        };
    }
    /// Most of the actual construction work of `mlist_to_hlist` is done
    /// by procedures with names
    /// like `make_fraction`, `make_radical`, etc. To illustrate
    /// the general setup of such procedures, let’s begin with a couple of
    /// simple ones.
    ///
    /// §917
    pub fn make_over(&mut self, mut q: i32) {
        let t1 = {
            let t0 = self.clean_box(q + 1, 2 * (self.cur_style / 2) + CRAMPED);
            self.overbar(
                t0,
                3 * self.default_rule_thickness(),
                self.default_rule_thickness(),
            )
        };
        self.set_info(q + 1, t1);
        self.set_link(q + 1, SUB_BOX);
    }
    /// §918
    pub fn make_under(&mut self, mut q: i32) {
        let mut p: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut delta: i32 = 0;
        x = self.clean_box(q + 1, self.cur_style);
        p = self.new_kern(3 * self.default_rule_thickness());
        self.set_link(x, p);
        let t0 = self.fraction_rule(self.default_rule_thickness());
        self.set_link(p, t0);
        y = self.vpackage(x, 0, ADDITIONAL, 1073741823);
        delta = self.height(y) + self.depth(y) + self.default_rule_thickness();
        self.set_height(y, self.height(x));
        self.set_depth(y, delta - self.height(y));
        self.set_info(q + 1, y);
        self.set_link(q + 1, SUB_BOX);
    }
    /// §919
    pub fn make_vcenter(&mut self, mut q: i32) {
        let mut v: i32 = 0;
        let mut delta: i32 = 0;
        v = self.info(q + 1);
        if self.type_(v) != VLIST_NODE {
            self.confusion(610);
        }
        delta = self.height(v) + self.depth(v);
        let t0 = self
            .font_info[(22
                + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                as usize]
            .int() + self.half(delta);
        self.set_height(v, t0);
        self.set_depth(v, delta - self.height(v));
    }
    /// According to the rules in the `DVI` file specifications, we ensure alignment
    /// between a square root sign and the rule above its nucleus by assuming that the
    /// baseline of the square-root symbol is the same as the bottom of the rule. The
    /// height of the square-root symbol will be the thickness of the rule, and the
    /// depth of the square-root symbol should exceed or equal the height-plus-depth
    /// of the nucleus plus a certain minimum clearance `clr`. The symbol will be
    /// placed so that the actual clearance is `clr` plus half the excess.
    ///
    /// §920
    pub fn make_radical(&mut self, mut q: i32) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut delta: i32 = 0;
        let mut clr: i32 = 0;
        x = self.clean_box(q + 1, 2 * (self.cur_style / 2) + CRAMPED);
        if self.cur_style < TEXT_STYLE {
            clr = self.default_rule_thickness()
                + (self
                    .font_info[(5
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int())
                    .abs() / 4;
        } else {
            clr = self.default_rule_thickness();
            clr += (clr).abs() / 4;
        };
        y = self
            .var_delimiter(
                q + 4,
                self.cur_size,
                self.height(x) + self.depth(x) + clr + self.default_rule_thickness(),
            );
        delta = self.depth(y) - (self.height(x) + self.depth(x) + clr);
        if delta > 0 {
            clr = clr + self.half(delta);
        }
        self.set_shift_amount(y, -(self.height(x) + clr));
        let t0 = self.overbar(x, clr, self.height(y));
        self.set_link(y, t0);
        let t1 = self.hpack(y, 0, ADDITIONAL);
        self.set_info(q + 1, t1);
        self.set_link(q + 1, SUB_BOX);
    }
    /// Slants are not considered when placing accents in math mode. The accenter is
    /// centered over the accentee, and the accent width is treated as zero with
    /// respect to the size of the final box.
    ///
    /// §921
    pub fn make_math_accent(&mut self, mut q: i32) {
        let mut p: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut a: i32 = 0;
        let mut c: i32 = 0;
        let mut f: i32 = 0;
        let mut i: FourQuarters = zero();
        let mut s: i32 = 0;
        let mut h: i32 = 0;
        let mut delta: i32 = 0;
        let mut w: i32 = 0;
        self.fetch(q + 4);
        if self.cur_i.b0() > MIN_QUARTERWORD {
            'l30: {
                'l31: {
                    i = self.cur_i;
                    c = self.cur_c;
                    f = self.cur_f;
                    s = 0;
                    if self.link(q + 1) == MATH_CHAR {
                        self.fetch(q + 1);
                        if self.cur_i.b2() % 4 == LIG_TAG {
                            a = self.lig_kern_base[self.cur_f as usize]
                                + self.cur_i.b3();
                            self.cur_i = self.font_info[a as usize].qqqq();
                            if self.cur_i.b0() > 128 {
                                a = self.lig_kern_base[self.cur_f as usize]
                                    + 256 * self.cur_i.b2() + self.cur_i.b3();
                                self.cur_i = self.font_info[a as usize].qqqq();
                            }
                            loop {
                                if self.cur_i.b1() == self.skew_char[self.cur_f as usize] {
                                    if self.cur_i.b2() >= 128 {
                                        if self.cur_i.b0() <= 128 {
                                            s = self
                                                .font_info[(self.kern_base[self.cur_f as usize]
                                                    + 256 * self.cur_i.b2() + self.cur_i.b3()) as usize]
                                                .int();
                                        }
                                    }
                                    break 'l31;
                                }
                                if self.cur_i.b0() >= 128 {
                                    break 'l31;
                                }
                                a = a + self.cur_i.b0() + 1;
                                self.cur_i = self.font_info[a as usize].qqqq();
                            };
                        }
                    }
                };
                x = self.clean_box(q + 1, 2 * (self.cur_style / 2) + CRAMPED);
                w = self.width(x);
                h = self.height(x);
                loop {
                    if i.b2() % 4 != LIST_TAG {
                        break 'l30;
                    }
                    y = i.b3();
                    i = self
                        .font_info[(self.char_base[f as usize] + y) as usize]
                        .qqqq();
                    if !(i.b0() > MIN_QUARTERWORD) {
                        break 'l30;
                    }
                    if self
                        .font_info[(self.width_base[f as usize] + i.b0()) as usize]
                        .int() > w
                    {
                        break 'l30;
                    }
                    c = y;
                };
            };
            if h
                < self
                    .font_info[(X_HEIGHT_CODE + self.param_base[f as usize])
                        as usize]
                    .int()
            {
                delta = h;
            } else {
                delta = self
                    .font_info[(X_HEIGHT_CODE + self.param_base[f as usize])
                        as usize]
                    .int();
            };
            if self.link(q + 2) != EMPTY || self.link(q + 3) != EMPTY {
                if self.link(q + 1) == MATH_CHAR {
                    self.flush_node_list(x);
                    x = self.new_noad();
                    self.mem[(x + 1) as usize] = self.mem[(q + 1) as usize];
                    self.mem[(x + 2) as usize] = self.mem[(q + 2) as usize];
                    self.mem[(x + 3) as usize] = self.mem[(q + 3) as usize];
                    self.mem[(q + 2) as usize].set_hh(self.empty_field);
                    self.mem[(q + 3) as usize].set_hh(self.empty_field);
                    self.set_link(q + 1, SUB_MLIST);
                    self.set_info(q + 1, x);
                    x = self.clean_box(q + 1, self.cur_style);
                    delta = delta + self.height(x) - h;
                    h = self.height(x);
                }
            }
            y = self.char_box(f, c);
            let t0 = s + self.half(w - self.width(y));
            self.set_shift_amount(y, t0);
            self.set_width(y, 0);
            p = self.new_kern(-delta);
            self.set_link(p, x);
            self.set_link(y, p);
            y = self.vpackage(y, 0, ADDITIONAL, 1073741823);
            self.set_width(y, self.width(x));
            if self.height(y) < h {
                p = self.new_kern(h - self.height(y));
                self.set_link(p, self.list_ptr(y));
                self.set_list_ptr(y, p);
                self.set_height(y, h);
            }
            self.set_info(q + 1, y);
            self.set_link(q + 1, SUB_BOX);
        }
    }
    /// The `make_fraction` procedure is a bit different because it sets
    /// `new_hlist(q)` directly rather than making a sub-box.
    ///
    /// §926
    pub fn make_fraction(&mut self, mut q: i32) {
        let mut p: i32 = 0;
        let mut v: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut z: i32 = 0;
        let mut delta: i32 = 0;
        let mut delta1: i32 = 0;
        let mut delta2: i32 = 0;
        let mut shift_up: i32 = 0;
        let mut shift_down: i32 = 0;
        let mut clr: i32 = 0;
        if self.width(q) == 1073741824 {
            self.set_width(q, self.default_rule_thickness());
        }
        x = self.clean_box(q + 2, self.cur_style + 2 - 2 * (self.cur_style / 6));
        z = self
            .clean_box(
                q + 3,
                2 * (self.cur_style / 2) + 3 - 2 * (self.cur_style / 6),
            );
        if self.width(x) < self.width(z) {
            x = self.rebox(x, self.width(z));
        } else {
            z = self.rebox(z, self.width(x));
        };
        if self.cur_style < TEXT_STYLE {
            shift_up = self
                .font_info[(8
                    + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                    as usize]
                .int();
            shift_down = self
                .font_info[(11
                    + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                    as usize]
                .int();
        } else {
            shift_down = self
                .font_info[(12
                    + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                    as usize]
                .int();
            if self.width(q) != 0 {
                shift_up = self
                    .font_info[(9
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int();
            } else {
                shift_up = self
                    .font_info[(10
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int();
            };
        };
        if self.width(q) == 0 {
            if self.cur_style < TEXT_STYLE {
                clr = 7 * self.default_rule_thickness();
            } else {
                clr = 3 * self.default_rule_thickness();
            };
            delta = self
                .half(
                    clr - (shift_up - self.depth(x) - (self.height(z) - shift_down)),
                );
            if delta > 0 {
                shift_up += delta;
                shift_down += delta;
            }
        } else {
            if self.cur_style < TEXT_STYLE {
                clr = 3 * self.width(q);
            } else {
                clr = self.width(q);
            };
            delta = self.half(self.width(q));
            delta1 = clr
                - (shift_up - self.depth(x)
                    - (self
                        .font_info[(22
                            + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                            as usize]
                        .int() + delta));
            delta2 = clr
                - (self
                    .font_info[(22
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int() - delta - (self.height(z) - shift_down));
            if delta1 > 0 {
                shift_up += delta1;
            }
            if delta2 > 0 {
                shift_down += delta2;
            }
        };
        v = self.new_null_box();
        self.set_type(v, VLIST_NODE);
        self.set_height(v, shift_up + self.height(x));
        self.set_depth(v, self.depth(z) + shift_down);
        self.set_width(v, self.width(x));
        if self.width(q) == 0 {
            p = self
                .new_kern(shift_up - self.depth(x) - (self.height(z) - shift_down));
            self.set_link(p, z);
        } else {
            y = self.fraction_rule(self.width(q));
            p = self
                .new_kern(
                    self
                        .font_info[(22
                            + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                            as usize]
                        .int() - delta - (self.height(z) - shift_down),
                );
            self.set_link(y, p);
            self.set_link(p, z);
            p = self
                .new_kern(
                    shift_up - self.depth(x)
                        - (self
                            .font_info[(22
                                + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                                as usize]
                            .int() + delta),
                );
            self.set_link(p, y);
        };
        self.set_link(x, p);
        self.set_list_ptr(v, x);
        if self.cur_style < TEXT_STYLE {
            delta = self
                .font_info[(20
                    + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                    as usize]
                .int();
        } else {
            delta = self
                .font_info[(21
                    + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                    as usize]
                .int();
        };
        x = self.var_delimiter(q + 4, self.cur_size, delta);
        self.set_link(x, v);
        z = self.var_delimiter(q + 5, self.cur_size, delta);
        self.set_link(v, z);
        let t0 = self.hpack(x, 0, ADDITIONAL);
        self.set_new_hlist(q, t0);
    }
    /// If the nucleus of an `op_noad` is a single character, it is to be
    /// centered vertically with respect to the axis, after first being enlarged
    /// (via a character list in the font) if we are in display style.  The normal
    /// convention for placing displayed limits is to put them above and below the
    /// operator in display style.
    ///
    /// The italic correction is removed from the character if there is a subscript
    /// and the limits are not being displayed. The `make_op`
    /// routine returns the value that should be used as an offset between
    /// subscript and superscript.
    ///
    /// After `make_op` has acted, `subtype(q)` will be `limits` if and only if
    /// the limits have been set above and below the operator. In that case,
    /// `new_hlist(q)` will already contain the desired final box.
    ///
    /// §932
    pub fn make_op(&mut self, mut q: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut delta: i32 = 0;
        let mut p: i32 = 0;
        let mut v: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut z: i32 = 0;
        let mut c: i32 = 0;
        let mut i: FourQuarters = zero();
        let mut shift_up: i32 = 0;
        let mut shift_down: i32 = 0;
        if self.subtype(q) == NORMAL && self.cur_style < TEXT_STYLE {
            self.set_subtype(q, LIMITS);
        }
        if self.link(q + 1) == MATH_CHAR {
            self.fetch(q + 1);
            if self.cur_style < TEXT_STYLE && self.cur_i.b2() % 4 == LIST_TAG {
                c = self.cur_i.b3();
                i = self
                    .font_info[(self.char_base[self.cur_f as usize] + c) as usize]
                    .qqqq();
                if i.b0() > MIN_QUARTERWORD {
                    self.cur_c = c;
                    self.cur_i = i;
                    self.set_subtype(q + 1, c);
                }
            }
            delta = self
                .font_info[(self.italic_base[self.cur_f as usize]
                    + self.cur_i.b2() / 4) as usize]
                .int();
            x = self.clean_box(q + 1, self.cur_style);
            if self.link(q + 3) != EMPTY && self.subtype(q) != LIMITS {
                self.set_width(x, self.width(x) - delta);
            }
            let t0 = self.half(self.height(x) - self.depth(x))
                - self
                    .font_info[(22
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int();
            self.set_shift_amount(x, t0);
            self.set_link(q + 1, SUB_BOX);
            self.set_info(q + 1, x);
        } else {
            delta = 0;
        };
        if self.subtype(q) == LIMITS {
            x = self
                .clean_box(
                    q + 2,
                    2 * (self.cur_style / 4) + SCRIPT_STYLE + self.cur_style % 2,
                );
            y = self.clean_box(q + 1, self.cur_style);
            z = self.clean_box(q + 3, 2 * (self.cur_style / 4) + 5);
            v = self.new_null_box();
            self.set_type(v, VLIST_NODE);
            self.set_width(v, self.width(y));
            if self.width(x) > self.width(v) {
                self.set_width(v, self.width(x));
            }
            if self.width(z) > self.width(v) {
                self.set_width(v, self.width(z));
            }
            x = self.rebox(x, self.width(v));
            y = self.rebox(y, self.width(v));
            z = self.rebox(z, self.width(v));
            let t1 = self.half(delta);
            self.set_shift_amount(x, t1);
            self.set_shift_amount(z, -self.shift_amount(x));
            self.set_height(v, self.height(y));
            self.set_depth(v, self.depth(y));
            if self.link(q + 2) == EMPTY {
                self.free_node(x, BOX_NODE_SIZE);
                self.set_list_ptr(v, y);
            } else {
                shift_up = self.big_op_spacing3() - self.depth(x);
                if shift_up < self.big_op_spacing1() {
                    shift_up = self.big_op_spacing1();
                }
                p = self.new_kern(shift_up);
                self.set_link(p, y);
                self.set_link(x, p);
                p = self.new_kern(self.big_op_spacing5());
                self.set_link(p, x);
                self.set_list_ptr(v, p);
                self.set_height(
                    v,
                    self.height(v) + self.big_op_spacing5() + self.height(x)
                        + self.depth(x) + shift_up,
                );
            };
            if self.link(q + 3) == EMPTY {
                self.free_node(z, BOX_NODE_SIZE);
            } else {
                shift_down = self.big_op_spacing4() - self.height(z);
                if shift_down < self.big_op_spacing2() {
                    shift_down = self.big_op_spacing2();
                }
                p = self.new_kern(shift_down);
                self.set_link(y, p);
                self.set_link(p, z);
                p = self.new_kern(self.big_op_spacing5());
                self.set_link(z, p);
                self.set_depth(
                    v,
                    self.depth(v) + self.big_op_spacing5() + self.height(z)
                        + self.depth(z) + shift_down,
                );
            };
            self.set_new_hlist(q, v);
        }
        ret = delta;
        ret
    }
    /// A ligature found in a math formula does not create a `ligature_node`, because
    /// there is no question of hyphenation afterwards; the ligature will simply be
    /// stored in an ordinary `char_node`, after residing in an `ord_noad`.
    ///
    /// The `math_type` is converted to `math_text_char` here if we would not want to
    /// apply an italic correction to the current character unless it belongs
    /// to a math font (i.e., a font with `space=0`).
    ///
    /// No boundary characters enter into these ligatures.
    ///
    /// §935
    pub fn make_ord(&mut self, mut q: i32) {
        let mut a: i32 = 0;
        let mut p: i32 = 0;
        let mut r: i32 = 0;
        'l20_loop: loop {
            if self.link(q + 3) == EMPTY {
                if self.link(q + 2) == EMPTY {
                    if self.link(q + 1) == MATH_CHAR {
                        p = self.link(q);
                        if p != 0 {
                            if self.type_(p) >= ORD_NOAD && self.type_(p) <= PUNCT_NOAD
                            {
                                if self.link(p + 1) == MATH_CHAR {
                                    if self.type_(p + 1) == self.type_(q + 1) {
                                        self.set_link(q + 1, MATH_TEXT_CHAR);
                                        self.fetch(q + 1);
                                        if self.cur_i.b2() % 4 == LIG_TAG {
                                            a = self.lig_kern_base[self.cur_f as usize]
                                                + self.cur_i.b3();
                                            self.cur_c = self.subtype(p + 1);
                                            self.cur_i = self.font_info[a as usize].qqqq();
                                            if self.cur_i.b0() > 128 {
                                                a = self.lig_kern_base[self.cur_f as usize]
                                                    + 256 * self.cur_i.b2() + self.cur_i.b3();
                                                self.cur_i = self.font_info[a as usize].qqqq();
                                            }
                                            loop {
                                                if self.cur_i.b1() == self.cur_c {
                                                    if self.cur_i.b0() <= 128 {
                                                        if self.cur_i.b2() >= 128 {
                                                            p = self
                                                                .new_kern(
                                                                    self
                                                                        .font_info[(self.kern_base[self.cur_f as usize]
                                                                            + 256 * self.cur_i.b2() + self.cur_i.b3()) as usize]
                                                                        .int(),
                                                                );
                                                            self.set_link(p, self.link(q));
                                                            self.set_link(q, p);
                                                            return;
                                                        } else {
                                                            if self.interrupt != 0 {
                                                                self.pause_for_instructions();
                                                            }
                                                            match self.cur_i.b2() {
                                                                1 | 5 => {
                                                                    self.set_subtype(q + 1, self.cur_i.b3());
                                                                }
                                                                2 | 6 => {
                                                                    self.set_subtype(p + 1, self.cur_i.b3());
                                                                }
                                                                3 | 7 | 11 => {
                                                                    r = self.new_noad();
                                                                    self.set_subtype(r + 1, self.cur_i.b3());
                                                                    self.set_type(r + 1, self.type_(q + 1));
                                                                    self.set_link(q, r);
                                                                    self.set_link(r, p);
                                                                    if self.cur_i.b2() < 11 {
                                                                        self.set_link(r + 1, MATH_CHAR);
                                                                    } else {
                                                                        self.set_link(r + 1, MATH_TEXT_CHAR);
                                                                    };
                                                                }
                                                                _ => {
                                                                    self.set_link(q, self.link(p));
                                                                    self.set_subtype(q + 1, self.cur_i.b3());
                                                                    self.mem[(q + 3) as usize] = self.mem[(p + 3) as usize];
                                                                    self.mem[(q + 2) as usize] = self.mem[(p + 2) as usize];
                                                                    self.free_node(p, NOAD_SIZE);
                                                                }
                                                            };
                                                            if self.cur_i.b2() > 3 {
                                                                return;
                                                            }
                                                            self.set_link(q + 1, MATH_CHAR);
                                                            continue 'l20_loop;
                                                        };
                                                    }
                                                }
                                                if self.cur_i.b0() >= 128 {
                                                    return;
                                                }
                                                a = a + self.cur_i.b0() + 1;
                                                self.cur_i = self.font_info[a as usize].qqqq();
                                            };
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            break 'l20_loop;
        };
    }
    /// The purpose of `make_scripts(q,delta)` is to attach the subscript and/or
    /// superscript of noad `q` to the list that starts at `new_hlist(q)`,
    /// given that the subscript and superscript aren’t both empty. The superscript
    /// will appear to the right of the subscript by a given distance `delta`.
    ///
    /// We set `shift_down` and `shift_up` to the minimum amounts to shift the
    /// baseline of subscripts and superscripts based on the given nucleus.
    ///
    /// §939
    pub fn make_scripts(&mut self, mut q: i32, mut delta: i32) {
        let mut p: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut z: i32 = 0;
        let mut shift_up: i32 = 0;
        let mut shift_down: i32 = 0;
        let mut clr: i32 = 0;
        let mut t: i32 = 0;
        p = self.new_hlist(q);
        if self.is_char_node(p) {
            shift_up = 0;
            shift_down = 0;
        } else {
            z = self.hpack(p, 0, ADDITIONAL);
            if self.cur_style < SCRIPT_STYLE {
                t = SCRIPT_SIZE;
            } else {
                t = SCRIPT_SCRIPT_SIZE;
            };
            shift_up = self.height(z)
                - self
                    .font_info[(18 + self.param_base[self.fam_fnt(2 + t) as usize])
                        as usize]
                    .int();
            shift_down = self.depth(z)
                + self
                    .font_info[(19 + self.param_base[self.fam_fnt(2 + t) as usize])
                        as usize]
                    .int();
            self.free_node(z, BOX_NODE_SIZE);
        };
        if self.link(q + 2) == EMPTY {
            x = self.clean_box(q + 3, 2 * (self.cur_style / 4) + 5);
            self.set_width(x, self.width(x) + self.script_space());
            if shift_down
                < self
                    .font_info[(16
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int()
            {
                shift_down = self
                    .font_info[(16
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int();
            }
            clr = self.height(x)
                - (self
                    .font_info[(5
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int() * 4)
                    .abs() / 5;
            if shift_down < clr {
                shift_down = clr;
            }
            self.set_shift_amount(x, shift_down);
        } else {
            x = self
                .clean_box(
                    q + 2,
                    2 * (self.cur_style / 4) + SCRIPT_STYLE + self.cur_style % 2,
                );
            self.set_width(x, self.width(x) + self.script_space());
            if odd(self.cur_style) {
                clr = self
                    .font_info[(15
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int();
            } else if self.cur_style < TEXT_STYLE {
                clr = self
                    .font_info[(13
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int();
            } else {
                clr = self
                    .font_info[(14
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int();
            };
            if shift_up < clr {
                shift_up = clr;
            }
            clr = self.depth(x)
                + (self
                    .font_info[(5
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int())
                    .abs() / 4;
            if shift_up < clr {
                shift_up = clr;
            }
            if self.link(q + 3) == EMPTY {
                self.set_shift_amount(x, -shift_up);
            } else {
                y = self.clean_box(q + 3, 2 * (self.cur_style / 4) + 5);
                self.set_width(y, self.width(y) + self.script_space());
                if shift_down
                    < self
                        .font_info[(17
                            + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                            as usize]
                        .int()
                {
                    shift_down = self
                        .font_info[(17
                            + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                            as usize]
                        .int();
                }
                clr = 4 * self.default_rule_thickness()
                    - (shift_up - self.depth(x) - (self.height(y) - shift_down));
                if clr > 0 {
                    shift_down += clr;
                    clr = (self
                        .font_info[(5
                            + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                            as usize]
                        .int() * 4)
                        .abs() / 5 - (shift_up - self.depth(x));
                    if clr > 0 {
                        shift_up += clr;
                        shift_down -= clr;
                    }
                }
                self.set_shift_amount(x, delta);
                p = self
                    .new_kern(
                        shift_up - self.depth(x) - (self.height(y) - shift_down),
                    );
                self.set_link(x, p);
                self.set_link(p, y);
                x = self.vpackage(x, 0, ADDITIONAL, 1073741823);
                self.set_shift_amount(x, shift_down);
            };
        };
        if self.new_hlist(q) == 0 {
            self.set_new_hlist(q, x);
        } else {
            p = self.new_hlist(q);
            while self.link(p) != 0 {
                p = self.link(p);
            }
            self.set_link(p, x);
        };
    }
    /// The `make_left_right` function constructs a left or right delimiter of
    /// the required size and returns the value `open_noad` or `close_noad`. The
    /// `right_noad` and `left_noad` will both be based on the original `style`,
    /// so they will have consistent sizes.
    ///
    /// We use the fact that `right_noad-left_noad=close_noad-open_noad`.
    ///
    /// §945
    pub fn make_left_right(
        &mut self,
        mut q: i32,
        mut style: i32,
        mut max_d: i32,
        mut max_h: i32,
    ) -> i32 {
        let mut ret: i32 = 0;
        let mut delta: i32 = 0;
        let mut delta1: i32 = 0;
        let mut delta2: i32 = 0;
        self.cur_style = style;
        if self.cur_style < SCRIPT_STYLE {
            self.cur_size = TEXT_SIZE;
        } else {
            self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
        };
        self.cur_mu = self
            .x_over_n(
                self
                    .font_info[(6
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int(),
                18,
            );
        delta2 = max_d
            + self
                .font_info[(22
                    + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                    as usize]
                .int();
        delta1 = max_h + max_d - delta2;
        if delta2 > delta1 {
            delta1 = delta2;
        }
        delta = delta1 / 500 * self.delimiter_factor();
        delta2 = delta1 + delta1 - self.delimiter_shortfall();
        if delta < delta2 {
            delta = delta2;
        }
        let t0 = self.var_delimiter(q + 1, self.cur_size, delta);
        self.set_new_hlist(q, t0);
        ret = self.type_(q) - 10;
        ret
    }
    /// Here is the overall plan of `mlist_to_hlist`, and the list of its
    /// local variables.
    ///
    /// §909
    pub fn mlist_to_hlist(&mut self) {
        let mut mlist: i32 = 0;
        let mut penalties: bool = false;
        let mut style: i32 = 0;
        let mut save_style: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut r_type: i32 = 0;
        let mut t: i32 = 0;
        let mut p: i32 = 0;
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut z: i32 = 0;
        let mut pen: i32 = 0;
        let mut s: i32 = 0;
        let mut max_h: i32 = 0;
        let mut max_d: i32 = 0;
        let mut delta: i32 = 0;
        mlist = self.cur_mlist;
        penalties = self.mlist_penalties;
        style = self.cur_style;
        q = mlist;
        r = 0;
        r_type = OP_NOAD;
        max_h = 0;
        max_d = 0;
        if self.cur_style < SCRIPT_STYLE {
            self.cur_size = TEXT_SIZE;
        } else {
            self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
        };
        self.cur_mu = self
            .x_over_n(
                self
                    .font_info[(6
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int(),
                18,
            );
        while q != 0 {
            'l81: {
                'l80: {
                    'l82: {
                        'l21_loop: loop {
                            delta = 0;
                            match self.type_(q) {
                                BIN_NOAD => {
                                    match r_type {
                                        BIN_NOAD
                                        | OP_NOAD
                                        | REL_NOAD
                                        | OPEN_NOAD
                                        | PUNCT_NOAD
                                        | LEFT_NOAD => {
                                            self.set_type(q, ORD_NOAD);
                                            continue 'l21_loop;
                                        }
                                        _ => {}
                                    };
                                }
                                REL_NOAD | CLOSE_NOAD | PUNCT_NOAD | RIGHT_NOAD => {
                                    if r_type == BIN_NOAD {
                                        self.set_type(r, ORD_NOAD);
                                    }
                                    if self.type_(q) == RIGHT_NOAD {
                                        break 'l80;
                                    }
                                }
                                LEFT_NOAD => {
                                    break 'l80;
                                }
                                FRACTION_NOAD => {
                                    self.make_fraction(q);
                                    break 'l82;
                                }
                                OP_NOAD => {
                                    delta = self.make_op(q);
                                    if self.subtype(q) == LIMITS {
                                        break 'l82;
                                    }
                                }
                                ORD_NOAD => {
                                    self.make_ord(q);
                                }
                                OPEN_NOAD | INNER_NOAD => {}
                                RADICAL_NOAD => {
                                    self.make_radical(q);
                                }
                                OVER_NOAD => {
                                    self.make_over(q);
                                }
                                UNDER_NOAD => {
                                    self.make_under(q);
                                }
                                ACCENT_NOAD => {
                                    self.make_math_accent(q);
                                }
                                VCENTER_NOAD => {
                                    self.make_vcenter(q);
                                }
                                STYLE_NODE => {
                                    self.cur_style = self.subtype(q);
                                    if self.cur_style < SCRIPT_STYLE {
                                        self.cur_size = TEXT_SIZE;
                                    } else {
                                        self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
                                    };
                                    self.cur_mu = self
                                        .x_over_n(
                                            self
                                                .font_info[(6
                                                    + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                                                    as usize]
                                                .int(),
                                            18,
                                        );
                                    break 'l81;
                                }
                                CHOICE_NODE => {
                                    match self.cur_style / 2 {
                                        0 => {
                                            p = self.display_mlist(q);
                                            self.set_display_mlist(q, 0);
                                        }
                                        1 => {
                                            p = self.text_mlist(q);
                                            self.set_text_mlist(q, 0);
                                        }
                                        2 => {
                                            p = self.script_mlist(q);
                                            self.set_script_mlist(q, 0);
                                        }
                                        3 => {
                                            p = self.script_script_mlist(q);
                                            self.set_script_script_mlist(q, 0);
                                        }
                                        _ => {}
                                    };
                                    self.flush_node_list(self.display_mlist(q));
                                    self.flush_node_list(self.text_mlist(q));
                                    self.flush_node_list(self.script_mlist(q));
                                    self.flush_node_list(self.script_script_mlist(q));
                                    self.set_type(q, STYLE_NODE);
                                    self.set_subtype(q, self.cur_style);
                                    self.set_width(q, 0);
                                    self.set_depth(q, 0);
                                    if p != 0 {
                                        z = self.link(q);
                                        self.set_link(q, p);
                                        while self.link(p) != 0 {
                                            p = self.link(p);
                                        }
                                        self.set_link(p, z);
                                    }
                                    break 'l81;
                                }
                                INS_NODE
                                | MARK_NODE
                                | ADJUST_NODE
                                | WHATSIT_NODE
                                | PENALTY_NODE
                                | DISC_NODE => {
                                    break 'l81;
                                }
                                RULE_NODE => {
                                    if self.height(q) > max_h {
                                        max_h = self.height(q);
                                    }
                                    if self.depth(q) > max_d {
                                        max_d = self.depth(q);
                                    }
                                    break 'l81;
                                }
                                GLUE_NODE => {
                                    if self.subtype(q) == MU_GLUE {
                                        x = self.llink(q);
                                        y = self.math_glue(x, self.cur_mu);
                                        self.delete_glue_ref(x);
                                        self.set_llink(q, y);
                                        self.set_subtype(q, NORMAL);
                                    } else if self.cur_size != TEXT_SIZE
                                        && self.subtype(q) == COND_MATH_GLUE
                                    {
                                        p = self.link(q);
                                        if p != 0 {
                                            if self.type_(p) == GLUE_NODE || self.type_(p) == KERN_NODE
                                            {
                                                self.set_link(q, self.link(p));
                                                self.set_link(p, 0);
                                                self.flush_node_list(p);
                                            }
                                        }
                                    }
                                    break 'l81;
                                }
                                KERN_NODE => {
                                    self.math_kern(q, self.cur_mu);
                                    break 'l81;
                                }
                                _ => {
                                    self.confusion(1288);
                                }
                            };
                            match self.link(q + 1) {
                                MATH_CHAR | MATH_TEXT_CHAR => {
                                    self.fetch(q + 1);
                                    if self.cur_i.b0() > MIN_QUARTERWORD {
                                        delta = self
                                            .font_info[(self.italic_base[self.cur_f as usize]
                                                + self.cur_i.b2() / 4) as usize]
                                            .int();
                                        p = self.new_character(self.cur_f, self.cur_c);
                                        if self.link(q + 1) == MATH_TEXT_CHAR
                                            && self
                                                .font_info[(SPACE_CODE
                                                    + self.param_base[self.cur_f as usize]) as usize]
                                                .int() != 0
                                        {
                                            delta = 0;
                                        }
                                        if self.link(q + 3) == EMPTY && delta != 0 {
                                            let t0 = self.new_kern(delta);
                                            self.set_link(p, t0);
                                            delta = 0;
                                        }
                                    } else {
                                        p = 0;
                                    };
                                }
                                EMPTY => {
                                    p = 0;
                                }
                                SUB_BOX => {
                                    p = self.info(q + 1);
                                }
                                SUB_MLIST => {
                                    self.cur_mlist = self.info(q + 1);
                                    save_style = self.cur_style;
                                    self.mlist_penalties = false;
                                    self.mlist_to_hlist();
                                    self.cur_style = save_style;
                                    if self.cur_style < SCRIPT_STYLE {
                                        self.cur_size = TEXT_SIZE;
                                    } else {
                                        self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
                                    };
                                    self.cur_mu = self
                                        .x_over_n(
                                            self
                                                .font_info[(6
                                                    + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                                                    as usize]
                                                .int(),
                                            18,
                                        );
                                    p = self.hpack(self.link(4999996), 0, ADDITIONAL);
                                }
                                _ => {
                                    self.confusion(1289);
                                }
                            };
                            self.set_new_hlist(q, p);
                            if self.link(q + 3) == EMPTY && self.link(q + 2) == EMPTY {
                                break 'l82;
                            }
                            self.make_scripts(q, delta);
                            break 'l21_loop;
                        };
                    };
                    z = self.hpack(self.new_hlist(q), 0, ADDITIONAL);
                    if self.height(z) > max_h {
                        max_h = self.height(z);
                    }
                    if self.depth(z) > max_d {
                        max_d = self.depth(z);
                    }
                    self.free_node(z, BOX_NODE_SIZE);
                };
                r = q;
                r_type = self.type_(r);
                if r_type == RIGHT_NOAD {
                    r_type = LEFT_NOAD;
                    self.cur_style = style;
                    if self.cur_style < SCRIPT_STYLE {
                        self.cur_size = TEXT_SIZE;
                    } else {
                        self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
                    };
                    self.cur_mu = self
                        .x_over_n(
                            self
                                .font_info[(6
                                    + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                                    as usize]
                                .int(),
                            18,
                        );
                }
            };
            q = self.link(q);
        }
        if r_type == BIN_NOAD {
            self.set_type(r, ORD_NOAD);
        }
        p = 4999996;
        self.set_link(p, 0);
        q = mlist;
        r_type = 0;
        self.cur_style = style;
        if self.cur_style < SCRIPT_STYLE {
            self.cur_size = TEXT_SIZE;
        } else {
            self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
        };
        self.cur_mu = self
            .x_over_n(
                self
                    .font_info[(6
                        + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                        as usize]
                    .int(),
                18,
            );
        while q != 0 {
            'l30: {
                'l83: {
                    t = ORD_NOAD;
                    s = NOAD_SIZE;
                    pen = INF_PENALTY;
                    match self.type_(q) {
                        OP_NOAD
                        | OPEN_NOAD
                        | CLOSE_NOAD
                        | PUNCT_NOAD
                        | INNER_NOAD => {
                            t = self.type_(q);
                        }
                        BIN_NOAD => {
                            t = BIN_NOAD;
                            pen = self.bin_op_penalty();
                        }
                        REL_NOAD => {
                            t = REL_NOAD;
                            pen = self.rel_penalty();
                        }
                        ORD_NOAD | VCENTER_NOAD | OVER_NOAD | UNDER_NOAD => {}
                        RADICAL_NOAD => {
                            s = RADICAL_NOAD_SIZE;
                        }
                        ACCENT_NOAD => {
                            s = ACCENT_NOAD_SIZE;
                        }
                        FRACTION_NOAD => {
                            s = FRACTION_NOAD_SIZE;
                        }
                        LEFT_NOAD | RIGHT_NOAD => {
                            t = self.make_left_right(q, style, max_d, max_h);
                        }
                        STYLE_NODE => {
                            self.cur_style = self.subtype(q);
                            s = STYLE_NODE_SIZE;
                            if self.cur_style < SCRIPT_STYLE {
                                self.cur_size = TEXT_SIZE;
                            } else {
                                self.cur_size = 16 * ((self.cur_style - TEXT_STYLE) / 2);
                            };
                            self.cur_mu = self
                                .x_over_n(
                                    self
                                        .font_info[(6
                                            + self.param_base[self.fam_fnt(2 + self.cur_size) as usize])
                                            as usize]
                                        .int(),
                                    18,
                                );
                            break 'l83;
                        }
                        WHATSIT_NODE
                        | PENALTY_NODE
                        | RULE_NODE
                        | DISC_NODE
                        | ADJUST_NODE
                        | INS_NODE
                        | MARK_NODE
                        | GLUE_NODE
                        | KERN_NODE => {
                            self.set_link(p, q);
                            p = q;
                            q = self.link(q);
                            self.set_link(p, 0);
                            break 'l30;
                        }
                        _ => {
                            self.confusion(1290);
                        }
                    };
                    if r_type > 0 {
                        match self
                            .str_pool[(r_type * 8 + t + self.magic_offset) as usize]
                            as i32
                        {
                            48 => {
                                x = 0;
                            }
                            49 => {
                                if self.cur_style < SCRIPT_STYLE {
                                    x = THIN_MU_SKIP_CODE;
                                } else {
                                    x = 0;
                                };
                            }
                            50 => {
                                x = THIN_MU_SKIP_CODE;
                            }
                            51 => {
                                if self.cur_style < SCRIPT_STYLE {
                                    x = MED_MU_SKIP_CODE;
                                } else {
                                    x = 0;
                                };
                            }
                            52 => {
                                if self.cur_style < SCRIPT_STYLE {
                                    x = THICK_MU_SKIP_CODE;
                                } else {
                                    x = 0;
                                };
                            }
                            _ => {
                                self.confusion(1292);
                            }
                        };
                        if x != 0 {
                            y = self.math_glue(self.glue_par(x), self.cur_mu);
                            z = self.new_glue(y);
                            self.set_glue_ref_count(y, 0);
                            self.set_link(p, z);
                            p = z;
                            self.set_subtype(z, x + 1);
                        }
                    }
                    if self.new_hlist(q) != 0 {
                        self.set_link(p, self.new_hlist(q));
                        loop {
                            p = self.link(p);
                            if self.link(p) == 0 {
                                break;
                            }
                        };
                    }
                    if penalties {
                        if self.link(q) != 0 {
                            if pen < INF_PENALTY {
                                r_type = self.type_(self.link(q));
                                if r_type != PENALTY_NODE {
                                    if r_type != REL_NOAD {
                                        z = self.new_penalty(pen);
                                        self.set_link(p, z);
                                        p = z;
                                    }
                                }
                            }
                        }
                    }
                    if self.type_(q) == RIGHT_NOAD {
                        t = OPEN_NOAD;
                    }
                    r_type = t;
                };
                r = q;
                q = self.link(q);
                self.free_node(r, s);
            };
        }
    }
}
