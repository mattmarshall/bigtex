//! Part 33: Packaging
//!
//! # §647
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
//! # §649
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
//! # §650
//!
//! If the global variable `adjust_tail` is non-null, the `hpack` routine
//! also removes all occurrences of `ins_node`, `mark_node`, and `adjust_node`
//! items and appends the resulting material onto the list that ends at
//! location `adjust_tail`.
//!
//! # §656
//!
//! The code here implicitly uses the fact that running dimensions are
//! indicated by `null_flag`, which will be ignored in the calculations
//! because it is a highly negative number.
//!
//! # §657
//!
//! The following code is part of TeX’s inner loop; i.e., adding another
//! character of text to the user’s input will cause each of these instructions
//! to be exercised one more time.
//!
//! # §658
//!
//! Although node `q` is not necessarily the immediate predecessor of node `p`,
//! it always points to some node in the list preceding `p`. Thus, we can delete
//! nodes by moving `q` when necessary. The algorithm takes linear time, and the
//! extra computation does not intrude on the inner loop unless it is necessary
//! to make a deletion.
//!
//! # §660
//!
//! When we get to the present part of the program, `x` is the natural width
//! of the box being packaged.
//!
//! # §664
//!
//! In order to provide a decent indication of where an overfull or underfull
//! box originated, we use a global variable `pack_begin_line` that is
//! set nonzero only when `hpack` is being called by the paragraph builder
//! or the alignment finishing routine.
//!
//! # §675
//!
//! When we get to the present part of the program, `x` is the natural height
//! of the box being packaged.
use super::*;
/// A box dimension is increased from the natural one.
///
/// §647
pub const ADDITIONAL: i32 = 1;
/// A box dimension is pre-specified.
///
/// §647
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
    /// §648
    pub fn scan_spec(&mut self, mut c: i32, mut three_codes: bool) {
        let mut s: i32 = 0;
        let mut spec_code: i32 = 0;
        'l40: {
            if three_codes {
                s = self.saved(0);
            }
            if self.scan_keyword(844) {
                spec_code = EXACTLY;
            } else if self.scan_keyword(845) {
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
    /// Here now is `hpack`, which contains few if any surprises.
    ///
    /// §652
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
        'l10: {
            'l50: {
                self.last_badness = 0;
                r = self.get_node(BOX_NODE_SIZE);
                self.set_type(r, HLIST_NODE);
                self.set_subtype(r, MIN_QUARTERWORD);
                self.set_shift_amount(r, 0);
                q = r + LIST_OFFSET;
                self.set_link(q, p);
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
                while p != 0 {
                    'l21_loop: loop {
                        while self.is_char_node(p) {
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
                                    if self.adjust_tail != 0 {
                                        while self.link(q) != p {
                                            q = self.link(q);
                                        }
                                        if self.type_(p) == ADJUST_NODE {
                                            self.set_link(self.adjust_tail, self.mark_ptr(p));
                                            while self.link(self.adjust_tail) != 0 {
                                                self.adjust_tail = self.link(self.adjust_tail);
                                            }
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
                                WHATSIT_NODE => {}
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
                                KERN_NODE | MATH_NODE => {
                                    x += self.width(p);
                                }
                                LIGATURE_NODE => {
                                    self.mem[4999987] = self.mem[(p + 1) as usize];
                                    self.set_link(4999987, self.link(p));
                                    p = 4999987;
                                    continue 'l21_loop;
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
                            if self.last_badness > self.hbadness() {
                                self.print_ln();
                                if self.last_badness > 100 {
                                    self.print_nl(846);
                                } else {
                                    self.print_nl(847);
                                };
                                self.print(848);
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
                        if -x - self.total_shrink[0] > self.hfuzz()
                            || self.hbadness() < 100
                        {
                            if self.overfull_rule() > 0
                                && -x - self.total_shrink[0] > self.hfuzz()
                            {
                                while self.link(q) != 0 {
                                    q = self.link(q);
                                }
                                let t0 = self.new_rule();
                                self.set_link(q, t0);
                                self.set_width(self.link(q), self.overfull_rule());
                            }
                            self.print_ln();
                            self.print_nl(854);
                            self.print_scaled(-x - self.total_shrink[0]);
                            self.print(855);
                            break 'l50;
                        }
                    } else if o == NORMAL {
                        if self.list_ptr(r) != 0 {
                            self.last_badness = self.badness(-x, self.total_shrink[0]);
                            if self.last_badness > self.hbadness() {
                                self.print_ln();
                                self.print_nl(856);
                                self.print_int(self.last_badness);
                                break 'l50;
                            }
                        }
                    }
                    break 'l10;
                };
            };
            if self.output_active {
                self.print(849);
            } else {
                if self.pack_begin_line != 0 {
                    if self.pack_begin_line > 0 {
                        self.print(850);
                    } else {
                        self.print(851);
                    };
                    self.print_int((self.pack_begin_line).abs());
                    self.print(852);
                } else {
                    self.print(853);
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
        };
        ret = r;
        ret
    }
    /// The `vpack` subroutine is actually a special case of a slightly more
    /// general routine called `vpackage`, which has four parameters. The fourth
    /// parameter, which is `max_dimen` in the case of `vpack`, specifies the
    /// maximum depth of the page box that is constructed. The depth is first
    /// computed by the normal rules; if it exceeds this limit, the reference
    /// point is simply moved down until the limiting depth is attained.
    ///
    /// §671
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
                        self.confusion(857);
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
                            WHATSIT_NODE => {}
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
                                    self.print_nl(846);
                                } else {
                                    self.print_nl(847);
                                };
                                self.print(858);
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
                            self.print_nl(859);
                            self.print_scaled(-x - self.total_shrink[0]);
                            self.print(860);
                            break 'l50;
                        }
                    } else if o == NORMAL {
                        if self.list_ptr(r) != 0 {
                            self.last_badness = self.badness(-x, self.total_shrink[0]);
                            if self.last_badness > self.vbadness() {
                                self.print_ln();
                                self.print_nl(861);
                                self.print_int(self.last_badness);
                                break 'l50;
                            }
                        }
                    }
                    break 'l10;
                };
            };
            if self.output_active {
                self.print(849);
            } else {
                if self.pack_begin_line != 0 {
                    self.print(851);
                    self.print_int((self.pack_begin_line).abs());
                    self.print(852);
                } else {
                    self.print(853);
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
    /// §682
    pub fn append_to_vlist(&mut self, mut b: i32) {
        let mut d: i32 = 0;
        let mut p: i32 = 0;
        if self.prev_depth() > -65536000 {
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
