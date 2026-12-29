//! Part 44: Breaking vertical lists into pages
//!
//! # §1151
//!
//! The `vsplit` procedure, which implements TeX’s `\vsplit` operation,
//! is considerably simpler than `line_break` because it doesn’t have to
//! worry about hyphenation, and because its mission is to discover a single
//! break instead of an optimum sequence of breakpoints.  But before we get
//! into the details of `vsplit`, we need to consider a few more basic things.
//!
//! # §1155
//!
//! A global variable `best_height_plus_depth` will be set to the natural size
//! of the box that corresponds to the optimum breakpoint found by `vert_break`.
//! (This value is used by the insertion-splitting algorithm of the page builder.)
//!
//! # §1156
//!
//! A subtle point to be noted here is that the maximum depth `d` might be
//! negative, so `cur_height` and `prev_dp` might need to be corrected even
//! after a glue or kern node.
//!
//! # §1160
//!
//! Vertical lists that are subject to the `vert_break` procedure should not
//! contain infinite shrinkability, since that would permit any amount of
//! information to “fit” on one page.
//!
//! # §1163
//!
//! It’s possible that the box begins with a penalty node that is the
//! “best” break, so we must be careful to handle this special case correctly.
use super::*;
impl Tex {
    /// The natural height.
    ///
    /// §1154
    pub fn cur_height(&self) -> i32 {
        self.active_width[0]
    }
    /// The natural height.
    ///
    /// §1154
    pub fn set_cur_height(&mut self, v: i32) {
        self.active_width[0] = v;
    }
    /// A subroutine called `prune_page_top` takes a pointer to a vlist and
    /// returns a pointer to a modified vlist in which all glue, kern, and penalty nodes
    /// have been deleted before the first box or rule node. However, the first
    /// box or rule is actually preceded by a newly created glue node designed so that
    /// the topmost baseline will be at distance `split_top_skip` from the top,
    /// whenever this is possible without backspacing.
    ///
    /// When the second argument `s` is `false` the deleted nodes are destroyed,
    /// otherwise they are collected in a list starting at `split_disc`.
    ///
    /// In this routine and those that follow, we make use of the fact that a
    /// vertical list contains no character nodes, hence the `type` field exists
    /// for each node in the list.
    ///
    /// §1152
    pub fn prune_page_top(&mut self, mut p: i32, mut s: bool) -> i32 {
        let mut ret: i32 = 0;
        let mut prev_p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        prev_p = 4999996;
        self.set_link(4999996, p);
        while p != 0 {
            let mut case0_of = self.type_(p);
            'case0: loop {
                match case0_of {
                    HLIST_NODE | VLIST_NODE | RULE_NODE => {
                        q = self.new_skip_param(SPLIT_TOP_SKIP_CODE);
                        self.set_link(prev_p, q);
                        self.set_link(q, p);
                        if self.width(self.temp_ptr) > self.height(p) {
                            self.set_width(
                                self.temp_ptr,
                                self.width(self.temp_ptr) - self.height(p),
                            );
                        } else {
                            self.set_width(self.temp_ptr, 0);
                        };
                        p = 0;
                    }
                    WHATSIT_NODE | MARK_NODE | INS_NODE => {
                        if self.type_(p) == WHATSIT_NODE
                            && (self.subtype(p) == 37 || self.subtype(p) == 38)
                        {
                            self.print(1362);
                            case0_of = 10;
                            continue 'case0;
                        }
                        prev_p = p;
                        p = self.link(prev_p);
                    }
                    GLUE_NODE | KERN_NODE | PENALTY_NODE => {
                        q = p;
                        p = self.link(q);
                        self.set_link(q, 0);
                        self.set_link(prev_p, p);
                        if s {
                            if self.split_disc() == 0 {
                                self.set_split_disc(q);
                            } else {
                                self.set_link(r, q);
                            };
                            r = q;
                        } else {
                            self.flush_node_list(q);
                        };
                    }
                    _ => {
                        self.confusion(1364);
                    }
                };
                break 'case0;
            };
        }
        ret = self.link(4999996);
        ret
    }
    /// Finds optimum page break.
    ///
    /// The next subroutine finds the best place to break a given vertical list
    /// so as to obtain a box of height `h`, with maximum depth `d`.
    /// A pointer to the beginning of the vertical list is given,
    /// and a pointer to the optimum breakpoint is returned. The list is effectively
    /// followed by a forced break, i.e., a penalty node with the `eject_penalty`;
    /// if the best break occurs at this artificial node, the value `null` is returned.
    ///
    /// An array of six `scaled` distances is used to keep track of the height
    /// from the beginning of the list to the current place, just as in `line_break`.
    /// In fact, we use one of the same arrays, only changing its name to reflect
    /// its new significance.
    ///
    /// §1154
    pub fn vert_break(&mut self, mut p: i32, mut h: i32, mut d: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut prev_p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut pi: i32 = 0;
        let mut b: i32 = 0;
        let mut least_cost: i32 = 0;
        let mut best_place: i32 = 0;
        let mut prev_dp: i32 = 0;
        let mut t: i32 = 0;
        prev_p = p;
        least_cost = 1073741823;
        self.active_width[0] = 0;
        self.active_width[1] = 0;
        self.active_width[2] = 0;
        self.active_width[3] = 0;
        self.active_width[4] = 0;
        self.active_width[5] = 0;
        prev_dp = 0;
        'l30: loop {
            'l45: {
                'l90: {
                    if p == 0 {
                        pi = EJECT_PENALTY;
                    } else {
                        match self.type_(p) {
                            HLIST_NODE | VLIST_NODE | RULE_NODE => {
                                self.set_cur_height(
                                    self.cur_height() + prev_dp + self.height(p),
                                );
                                prev_dp = self.depth(p);
                                break 'l45;
                            }
                            WHATSIT_NODE => {
                                if self.subtype(p) == 12 || self.subtype(p) == 14 {
                                    self.set_cur_height(
                                        self.cur_height() + prev_dp + self.pdf_height(p),
                                    );
                                    prev_dp = self.pdf_depth(p);
                                }
                                break 'l45;
                            }
                            GLUE_NODE => {
                                if self.precedes_break(prev_p) {
                                    pi = 0;
                                } else {
                                    break 'l90;
                                };
                            }
                            KERN_NODE => {
                                if self.link(p) == 0 {
                                    t = PENALTY_NODE;
                                } else {
                                    t = self.type_(self.link(p));
                                };
                                if t == GLUE_NODE {
                                    pi = 0;
                                } else {
                                    break 'l90;
                                };
                            }
                            PENALTY_NODE => {
                                pi = self.penalty(p);
                            }
                            MARK_NODE | INS_NODE => {
                                break 'l45;
                            }
                            _ => {
                                self.confusion(1365);
                            }
                        };
                    };
                    if pi < INF_PENALTY {
                        if self.cur_height() < h {
                            if self.active_width[2] != 0 || self.active_width[3] != 0
                                || self.active_width[4] != 0
                            {
                                b = 0;
                            } else {
                                b = self
                                    .badness(h - self.cur_height(), self.active_width[1]);
                            };
                        } else if self.cur_height() - h > self.active_width[5] {
                            b = 1073741823;
                        } else {
                            b = self
                                .badness(self.cur_height() - h, self.active_width[5]);
                        };
                        if b < 1073741823 {
                            if pi <= EJECT_PENALTY {
                                b = pi;
                            } else if b < INF_BAD {
                                b += pi;
                            } else {
                                b = 100000;
                            };
                        }
                        if b <= least_cost {
                            best_place = p;
                            least_cost = b;
                            self.best_height_plus_depth = self.cur_height() + prev_dp;
                        }
                        if b == 1073741823 || pi <= EJECT_PENALTY {
                            break 'l30;
                        }
                    }
                    if self.type_(p) < GLUE_NODE || self.type_(p) > KERN_NODE {
                        break 'l45;
                    }
                };
                if self.type_(p) == KERN_NODE {
                    q = p;
                } else {
                    q = self.llink(p);
                    self.active_width[(2 + self.type_(q) - 1) as usize] = self
                        .active_width[(2 + self.type_(q) - 1) as usize]
                        + self.stretch(q);
                    self.active_width[5] = self.active_width[5] + self.shrink(q);
                    if self.subtype(q) != NORMAL && self.shrink(q) != 0 {
                        if self.is_bit_set(self.ignore_primitive_error(), 1) {
                            self.old_selector_ignored_err = self.selector;
                            self.selector = LOG_ONLY;
                            self.log_file.write_ln();
                            self.log_file.write_text(b"ignored: ");
                            self.print(1366);
                            self.selector = self.old_selector_ignored_err;
                        } else {
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(264);
                            self.print(1366);
                            self.help_ptr = 4;
                            self.help_line[3] = 1367;
                            self.help_line[2] = 1368;
                            self.help_line[1] = 1369;
                            self.help_line[0] = 1321;
                            self.error();
                        };
                        r = self.new_spec(q);
                        self.set_subtype(r, NORMAL);
                        self.delete_glue_ref(q);
                        self.set_llink(p, r);
                        q = r;
                    }
                };
                self.set_cur_height(self.cur_height() + prev_dp + self.width(q));
                prev_dp = 0;
            };
            if prev_dp > d {
                self.set_cur_height(self.cur_height() + prev_dp - d);
                prev_dp = d;
            }
            prev_p = p;
            p = self.link(prev_p);
        };
        ret = best_place;
        ret
    }
    /// Extracts a page of height `h` from box `n`.
    ///
    /// Now we are ready to consider `vsplit` itself. Most of
    /// its work is accomplished by the two subroutines that we have just considered.
    ///
    /// Given the number of a vlist box `n`, and given a desired page height `h`,
    /// the `vsplit` function finds the best initial segment of the vlist and
    /// returns a box for a page of height `h`. The remainder of the vlist, if
    /// any, replaces the original box, after removing glue and penalties and
    /// adjusting for `split_top_skip`. Mark nodes in the split-off box are used to
    /// set the values of `split_first_mark` and `split_bot_mark`; we use the
    /// fact that `split_first_mark=null` if and only if `split_bot_mark=null`.
    ///
    /// The original box becomes “void” if and only if it has been entirely
    /// extracted.  The extracted box is “void” if and only if the original
    /// box was void (or if it was, erroneously, an hlist box).
    ///
    /// §1161
    pub fn vsplit(&mut self, mut n: i32, mut h: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut v: i32 = 0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        'l30: {
            self.cur_val = n;
            if self.cur_val < 256 {
                v = self.box_(self.cur_val);
            } else {
                self.find_sa_element(4, self.cur_val, false);
                if self.cur_ptr == 0 {
                    v = 0;
                } else {
                    v = self.sa_ptr(self.cur_ptr);
                };
            };
            self.flush_node_list(self.split_disc());
            self.set_split_disc(0);
            if self.sa_mark() != 0 {
                if self.do_marks(0, 0, self.sa_mark()) {
                    self.set_sa_mark(0);
                }
            }
            if self.split_first_mark() != 0 {
                self.delete_token_ref(self.split_first_mark());
                self.set_split_first_mark(0);
                self.delete_token_ref(self.split_bot_mark());
                self.set_split_bot_mark(0);
            }
            if v == 0 {
                ret = 0;
                return ret;
            }
            if self.type_(v) != VLIST_NODE {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(347);
                self.print_esc(1370);
                self.print(1371);
                self.print_esc(1372);
                self.help_ptr = 2;
                self.help_line[1] = 1373;
                self.help_line[0] = 1374;
                self.error();
                ret = 0;
                return ret;
            }
            q = self.vert_break(self.list_ptr(v), h, self.split_max_depth());
            p = self.list_ptr(v);
            if p == q {
                self.set_list_ptr(v, 0);
            } else {
                loop {
                    if self.type_(p) == MARK_NODE {
                        if self.mark_class(p) != 0 {
                            self.find_sa_element(MARK_VAL, self.mark_class(p), true);
                            if self.sa_split_first_mark(self.cur_ptr) == 0 {
                                self.set_sa_split_first_mark(
                                    self.cur_ptr,
                                    self.mark_ptr(p),
                                );
                                self.set_token_ref_count(
                                    self.mark_ptr(p),
                                    self.token_ref_count(self.mark_ptr(p)) + 1,
                                );
                            } else {
                                self.delete_token_ref(self.sa_split_bot_mark(self.cur_ptr));
                            };
                            self.set_sa_split_bot_mark(self.cur_ptr, self.mark_ptr(p));
                            self.set_token_ref_count(
                                self.mark_ptr(p),
                                self.token_ref_count(self.mark_ptr(p)) + 1,
                            );
                        } else if self.split_first_mark() == 0 {
                            self.set_split_first_mark(self.mark_ptr(p));
                            self.set_split_bot_mark(self.split_first_mark());
                            self.set_token_ref_count(
                                self.split_first_mark(),
                                self.token_ref_count(self.split_first_mark()) + 2,
                            );
                        } else {
                            self.delete_token_ref(self.split_bot_mark());
                            self.set_split_bot_mark(self.mark_ptr(p));
                            self.set_token_ref_count(
                                self.split_bot_mark(),
                                self.token_ref_count(self.split_bot_mark()) + 1,
                            );
                        };
                    }
                    if self.link(p) == q {
                        self.set_link(p, 0);
                        break 'l30;
                    }
                    p = self.link(p);
                };
            };
        };
        q = self.prune_page_top(q, self.saving_vdiscards() > 0);
        p = self.list_ptr(v);
        self.free_node(v, BOX_NODE_SIZE);
        if q != 0 {
            q = self.vpackage(q, 0, ADDITIONAL, 1073741823);
        }
        if self.cur_val < 256 {
            self.set_box(self.cur_val, q);
        } else {
            self.find_sa_element(4, self.cur_val, false);
            if self.cur_ptr != 0 {
                self.set_sa_ptr(self.cur_ptr, q);
                self.set_sa_ref(self.cur_ptr, self.sa_ref(self.cur_ptr) + 1);
                self.delete_sa_ref(self.cur_ptr);
            }
        };
        ret = self.vpackage(p, h, EXACTLY, self.split_max_depth());
        ret
    }
}
