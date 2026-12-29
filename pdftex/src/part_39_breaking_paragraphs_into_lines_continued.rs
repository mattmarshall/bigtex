//! Part 39: Breaking paragraphs into lines, continued
//!
//! # §1045
//!
//! So far we have gotten a little way into the `line_break` routine, having
//! covered its important `try_break` subroutine. Now let’s consider the
//! rest of the process.
//!
//! The main loop of `line_break` traverses the given hlist,
//! starting at `link(temp_head)`, and calls `try_break` at each legal
//! breakpoint. A variable called `auto_breaking` is set to true except
//! within math formulas, since glue nodes are not legal breakpoints when
//! they appear in formulas.
//!
//! The current node of interest in the hlist is pointed to by `cur_p`. Another
//! variable, `prev_p`, is usually one step behind `cur_p`, but the real
//! meaning of `prev_p` is this: If `type(cur_p)=glue_node` then `cur_p` is a legal
//! breakpoint if and only if `auto_breaking` is true and `prev_p` does not
//! point to a glue node, penalty node, explicit kern node, or math node.
//!
//! The following declarations provide for a few other local variables that are
//! used in special calculations.
//!
//! # §1046
//!
//! The ‘`loop`’ in the following code is performed at most
//! thrice per call of `line_break`, since it is actually a pass over the
//! entire paragraph.
//!
//! # §1047
//!
//! The active node that represents the starting point does not need a
//! corresponding passive node.
//!
//! # §1049
//!
//! Here is the main switch in the `line_break` routine, where legal breaks
//! are determined. As we move through the hlist, we need to keep the `active_width`
//! array up to date, so that the badness of individual lines is readily calculated
//! by `try_break`. It is convenient to use the short name `act_width` for
//! the component of active width that represents real width as opposed to glue.
//!
//! # §1050
//!
//! The code that passes over the characters of words in a paragraph is
//! part of TeX’s inner loop, so it has been streamlined for speed. We use
//! the fact that ‘`\parfillskip`’ glue appears at the end of each paragraph;
//! it is therefore unnecessary to check if `link(cur_p)=null` when `cur_p` is a
//! character node.
//!
//! # §1051
//!
//! When node `cur_p` is a glue node, we look at `prev_p` to see whether or not
//! a breakpoint is legal at `cur_p`, as explained above.
//!
//! # §1052
//!
//! The following code knows that discretionary texts contain
//! only character nodes, kern nodes, box nodes, rule nodes, and ligature nodes.
//!
//! # §1055
//!
//! The forced line break at the paragraph’s end will reduce the list of
//! breakpoints so that all active nodes represent breaks at `cur_p=null`.
//! On the first pass, we insist on finding an active node that has the
//! correct “looseness.” On the final pass, there will be at least one active
//! node, and we will match the desired looseness as well as we can.
//!
//! The global variable `best_bet` will be set to the active node for the best
//! way to break the paragraph, and a few other variables are used to
//! help determine what is best.
//!
//! # §1058
//!
//! The adjustment for a desired looseness is a slightly more complicated
//! version of the loop just considered. Note that if a paragraph is broken
//! into segments by displayed equations, each segment will be subject to the
//! looseness calculation, independently of the other segments.
//!
//! # §1059
//!
//! Once the best sequence of breakpoints has been found (hurray), we call on the
//! procedure `post_line_break` to finish the remainder of the work.
//! (By introducing this subprocedure, we are able to keep `line_break`
//! from getting extremely long.)
//!
//! # §1061
//!
//! The job of reversing links in a list is conveniently regarded as the job
//! of taking items off one stack and putting them on another. In this case we
//! take them off a stack pointed to by `q` and having `prev_break` fields;
//! we put them on a stack pointed to by `cur_p` and having `next_break` fields.
//! Node `r` is the passive node being moved from stack to stack.
//!
//! # §1062
//!
//! Glue and penalty and kern and math nodes are deleted at the beginning of
//! a line, except in the anomalous case that the node to be deleted is actually
//! one of the chosen breakpoints. Otherwise
//! the pruning done here is designed to match
//! the lookahead computation in `try_break`, where the `break_width` values
//! are computed for non-discretionary breakpoints.
//!
//! # §1063
//!
//! The current line to be justified appears in a horizontal list starting
//! at `link(temp_head)` and ending at `cur_break(cur_p)`. If `cur_break(cur_p)` is
//! a glue node, we reset the glue to equal the `right_skip` glue; otherwise
//! we append the `right_skip` glue at the right. If `cur_break(cur_p)` is a
//! discretionary node, we modify the list so that the discretionary break
//! is compulsory, and we set `disc_break` to `true`. We also append
//! the `left_skip` glue at the left of the line, unless it is zero.
//!
//! # §1064
//!
//! At the end of the following code, `q` will point to the final node on the
//! list about to be justified.
//!
//! # §1067
//!
//! We move the post-break list from inside node `q` to the main list by
//! reattaching it just before the present node `r`, then resetting `r`.
//!
//! # §1068
//!
//! We move the pre-break list from inside node `q` to the main list by
//! reattaching it just after the present node `q`, then resetting `q`.
//!
//! # §1070
//!
//! The following code begins with `q` at the end of the list to be
//! justified. It ends with `q` at the beginning of that list, and with
//! `link(temp_head)` pointing to the remainder of the paragraph, if any.
//!
//! # §1073
//!
//! Now `q` points to the hlist that represents the current line of the
//! paragraph. We need to compute the appropriate line width, pack the
//! line into a box of this size, and shift the box by the appropriate
//! amount of indentation.
//!
//! # §1074
//!
//! Penalties between the lines of a paragraph come from club and widow lines,
//! from the `inter_line_penalty` parameter, and from lines that end at
//! discretionary breaks.  Breaking between lines of a two-line paragraph gets
//! both club-line and widow-line penalties. The local variable `pen` will
//! be set to the sum of all relevant penalties for the current line, except
//! that the final line is never penalized.
use super::*;
impl Tex {
    /// Length from first active node to current node.
    ///
    /// §1049
    pub fn act_width(&self) -> i32 {
        self.active_width[0]
    }
    /// Length from first active node to current node.
    ///
    /// §1049
    pub fn set_act_width(&mut self, v: i32) {
        self.active_width[0] = v;
    }
    /// The total number of lines that will be set by `post_line_break`
    /// is `best_line-prev_graf-1`. The last breakpoint is specified by
    /// `break_node(best_bet)`, and this passive node points to the other breakpoints
    /// via the `prev_break` links. The finishing-up phase starts by linking the
    /// relevant passive nodes in forward order, changing `prev_break` to
    /// `next_break`. (The `next_break` fields actually reside in the same memory
    /// space as the `prev_break` fields did, but we give them a new name because
    /// of their new significance.) Then the lines are justified, one by one.
    ///
    /// §1060
    pub fn post_line_break(&mut self, mut d: bool) {
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut p: i32 = 0;
        let mut k: i32 = 0;
        let mut w: i32 = 0;
        let mut glue_break: bool = false;
        let mut ptmp: i32 = 0;
        let mut disc_break: bool = false;
        let mut post_disc_break: bool = false;
        let mut cur_width: i32 = 0;
        let mut cur_indent: i32 = 0;
        let mut t: i32 = 0;
        let mut pen: i32 = 0;
        let mut cur_line: i32 = 0;
        let mut lr_ptr: i32 = 0;
        lr_ptr = self.lr_save();
        q = self.rlink(self.best_bet);
        self.cur_p = 0;
        loop {
            r = q;
            q = self.llink(q);
            self.set_llink(r, self.cur_p);
            self.cur_p = r;
            if q == 0 {
                break;
            }
        };
        cur_line = self.prev_graf() + 1;
        loop {
            'l30: {
                if self.texxet_en() {
                    q = self.link(4999996);
                    if lr_ptr != 0 {
                        self.temp_ptr = lr_ptr;
                        r = q;
                        loop {
                            s = self.new_math(0, self.info(self.temp_ptr) - 1);
                            self.set_link(s, r);
                            r = s;
                            self.temp_ptr = self.link(self.temp_ptr);
                            if self.temp_ptr == 0 {
                                break;
                            }
                        };
                        self.set_link(4999996, r);
                    }
                    while q != self.rlink(self.cur_p) {
                        if !self.is_char_node(q) {
                            if self.type_(q) == MATH_NODE {
                                if odd(self.subtype(q)) {
                                    if lr_ptr != 0 {
                                        if self.info(lr_ptr) == self.end_lr_type(q) {
                                            self.temp_ptr = lr_ptr;
                                            lr_ptr = self.link(self.temp_ptr);
                                            self.set_link(self.temp_ptr, self.avail);
                                            self.avail = self.temp_ptr;
                                            self.dyn_used -= 1;
                                        }
                                    }
                                } else {
                                    self.temp_ptr = self.get_avail();
                                    self.set_info(self.temp_ptr, self.end_lr_type(q));
                                    self.set_link(self.temp_ptr, lr_ptr);
                                    lr_ptr = self.temp_ptr;
                                };
                            }
                        }
                        q = self.link(q);
                    }
                }
                q = self.rlink(self.cur_p);
                disc_break = false;
                post_disc_break = false;
                glue_break = false;
                if q != 0 {
                    if self.type_(q) == GLUE_NODE {
                        self.delete_glue_ref(self.llink(q));
                        self.set_llink(q, self.right_skip());
                        self.set_subtype(q, 9);
                        self.set_glue_ref_count(
                            self.right_skip(),
                            self.glue_ref_count(self.right_skip()) + 1,
                        );
                        glue_break = true;
                        break 'l30;
                    } else if self.type_(q) == DISC_NODE {
                        t = self.subtype(q);
                        if t == 0 {
                            r = self.link(q);
                        } else {
                            r = q;
                            while t > 1 {
                                r = self.link(r);
                                t -= 1;
                            }
                            s = self.link(r);
                            r = self.link(s);
                            self.set_link(s, 0);
                            self.flush_node_list(self.link(q));
                            self.set_subtype(q, 0);
                        };
                        if self.rlink(q) != 0 {
                            s = self.rlink(q);
                            while self.link(s) != 0 {
                                s = self.link(s);
                            }
                            self.set_link(s, r);
                            r = self.rlink(q);
                            self.set_rlink(q, 0);
                            post_disc_break = true;
                        }
                        if self.llink(q) != 0 {
                            s = self.llink(q);
                            self.set_link(q, s);
                            while self.link(s) != 0 {
                                s = self.link(s);
                            }
                            self.set_llink(q, 0);
                            q = s;
                        }
                        self.set_link(q, r);
                        disc_break = true;
                    } else if self.type_(q) == KERN_NODE {
                        self.set_width(q, 0);
                    } else if self.type_(q) == MATH_NODE {
                        self.set_width(q, 0);
                        if self.texxet_en() {
                            if odd(self.subtype(q)) {
                                if lr_ptr != 0 {
                                    if self.info(lr_ptr) == self.end_lr_type(q) {
                                        self.temp_ptr = lr_ptr;
                                        lr_ptr = self.link(self.temp_ptr);
                                        self.set_link(self.temp_ptr, self.avail);
                                        self.avail = self.temp_ptr;
                                        self.dyn_used -= 1;
                                    }
                                }
                            } else {
                                self.temp_ptr = self.get_avail();
                                self.set_info(self.temp_ptr, self.end_lr_type(q));
                                self.set_link(self.temp_ptr, lr_ptr);
                                lr_ptr = self.temp_ptr;
                            };
                        }
                    }
                } else {
                    q = 4999996;
                    while self.link(q) != 0 {
                        q = self.link(q);
                    }
                };
            };
            if self.pdf_protrude_chars() > 0 {
                if disc_break && (self.is_char_node(q) || self.type_(q) != DISC_NODE)
                {
                    p = q;
                    ptmp = p;
                } else {
                    p = self.prev_rightmost(self.link(4999996), q);
                    ptmp = p;
                    p = self.find_protchar_right(self.link(4999996), p);
                };
                w = self.char_pw(p, 1);
                if w != 0 {
                    k = self.new_margin_kern(-w, self.last_rightmost_char, 1);
                    self.set_link(k, self.link(ptmp));
                    self.set_link(ptmp, k);
                    if ptmp == q {
                        q = self.link(q);
                    }
                }
            }
            if !glue_break {
                r = self.new_param_glue(RIGHT_SKIP_CODE);
                self.set_link(r, self.link(q));
                self.set_link(q, r);
                q = r;
            }
            if self.texxet_en() {
                if lr_ptr != 0 {
                    s = 4999996;
                    r = self.link(s);
                    while r != q {
                        s = r;
                        r = self.link(s);
                    }
                    r = lr_ptr;
                    while r != 0 {
                        self.temp_ptr = self.new_math(0, self.info(r));
                        self.set_link(s, self.temp_ptr);
                        s = self.temp_ptr;
                        r = self.link(r);
                    }
                    self.set_link(s, q);
                }
            }
            r = self.link(q);
            self.set_link(q, 0);
            q = self.link(4999996);
            self.set_link(4999996, r);
            if self.pdf_protrude_chars() > 0 {
                p = q;
                p = self.find_protchar_left(p, false);
                w = self.char_pw(p, 0);
                if w != 0 {
                    k = self.new_margin_kern(-w, self.last_leftmost_char, 0);
                    self.set_link(k, q);
                    q = k;
                }
            }
            if self.left_skip() != MEM_BOT {
                r = self.new_param_glue(LEFT_SKIP_CODE);
                self.set_link(r, q);
                q = r;
            }
            if cur_line > self.last_special_line {
                cur_width = self.second_width;
                cur_indent = self.second_indent;
            } else if self.par_shape_ptr() == 0 {
                cur_width = self.first_width;
                cur_indent = self.first_indent;
            } else {
                cur_width = self
                    .mem[(self.par_shape_ptr() + 2 * cur_line) as usize]
                    .int();
                cur_indent = self
                    .mem[(self.par_shape_ptr() + 2 * cur_line - 1) as usize]
                    .int();
            };
            self.adjust_tail = 4999994;
            self.pre_adjust_tail = 4999985;
            if self.pdf_adjust_spacing() > 0 {
                self.just_box = self.hpack(q, cur_width, 2);
            } else {
                self.just_box = self.hpack(q, cur_width, EXACTLY);
            };
            self.set_shift_amount(self.just_box, cur_indent);
            if self.pdf_each_line_height() != self.pdf_ignored_dimen() {
                self.set_height(self.just_box, self.pdf_each_line_height());
            }
            if self.pdf_each_line_depth() != self.pdf_ignored_dimen() {
                self.set_depth(self.just_box, self.pdf_each_line_depth());
            }
            if self.pdf_first_line_height() != self.pdf_ignored_dimen()
                && cur_line == self.prev_graf() + 1
            {
                self.set_height(self.just_box, self.pdf_first_line_height());
            }
            if self.pdf_last_line_depth() != self.pdf_ignored_dimen()
                && cur_line + 1 == self.best_line
            {
                self.set_depth(self.just_box, self.pdf_last_line_depth());
            }
            if 4999985 != self.pre_adjust_tail {
                self.set_link(self.tail(), self.link(4999985));
                self.set_tail(self.pre_adjust_tail);
            }
            self.pre_adjust_tail = 0;
            self.append_to_vlist(self.just_box);
            if 4999994 != self.adjust_tail {
                self.set_link(self.tail(), self.link(4999994));
                self.set_tail(self.adjust_tail);
            }
            self.adjust_tail = 0;
            if cur_line + 1 != self.best_line {
                q = self.inter_line_penalties_ptr();
                if q != 0 {
                    r = cur_line;
                    if r > self.penalty(q) {
                        r = self.penalty(q);
                    }
                    pen = self.penalty(q + r);
                } else {
                    pen = self.inter_line_penalty();
                };
                q = self.club_penalties_ptr();
                if q != 0 {
                    r = cur_line - self.prev_graf();
                    if r > self.penalty(q) {
                        r = self.penalty(q);
                    }
                    pen += self.penalty(q + r);
                } else if cur_line == self.prev_graf() + 1 {
                    pen += self.club_penalty();
                }
                if d {
                    q = self.display_widow_penalties_ptr();
                } else {
                    q = self.widow_penalties_ptr();
                };
                if q != 0 {
                    r = self.best_line - cur_line - 1;
                    if r > self.penalty(q) {
                        r = self.penalty(q);
                    }
                    pen += self.penalty(q + r);
                } else if cur_line + 2 == self.best_line {
                    if d {
                        pen += self.display_widow_penalty();
                    } else {
                        pen += self.widow_penalty();
                    };
                }
                if disc_break {
                    pen += self.broken_penalty();
                }
                if pen != 0 {
                    r = self.new_penalty(pen);
                    self.set_link(self.tail(), r);
                    self.set_tail(r);
                }
            }
            cur_line += 1;
            self.cur_p = self.llink(self.cur_p);
            if self.cur_p != 0 {
                if !post_disc_break {
                    r = 4999996;
                    'l31: loop {
                        q = self.link(r);
                        if q == self.rlink(self.cur_p) {
                            break 'l31;
                        }
                        if self.is_char_node(q) {
                            break 'l31;
                        }
                        if self.non_discardable(q) {
                            break 'l31;
                        }
                        if self.type_(q) == KERN_NODE {
                            if self.subtype(q) != EXPLICIT {
                                break 'l31;
                            }
                        }
                        r = q;
                        if self.type_(q) == MATH_NODE {
                            if self.texxet_en() {
                                if odd(self.subtype(q)) {
                                    if lr_ptr != 0 {
                                        if self.info(lr_ptr) == self.end_lr_type(q) {
                                            self.temp_ptr = lr_ptr;
                                            lr_ptr = self.link(self.temp_ptr);
                                            self.set_link(self.temp_ptr, self.avail);
                                            self.avail = self.temp_ptr;
                                            self.dyn_used -= 1;
                                        }
                                    }
                                } else {
                                    self.temp_ptr = self.get_avail();
                                    self.set_info(self.temp_ptr, self.end_lr_type(q));
                                    self.set_link(self.temp_ptr, lr_ptr);
                                    lr_ptr = self.temp_ptr;
                                };
                            }
                        }
                    };
                    if r != 4999996 {
                        self.set_link(r, 0);
                        self.flush_node_list(self.link(4999996));
                        self.set_link(4999996, q);
                    }
                }
            }
            if self.cur_p == 0 {
                break;
            }
        };
        if cur_line != self.best_line || self.link(4999996) != 0 {
            self.confusion(1342);
        }
        self.set_prev_graf(self.best_line - 1);
        self.set_lr_save(lr_ptr);
    }
}
