//! Breaking vertical lists into pages.
//!
//! Methods of [`Tex`]:
//!
//! - [`prune_page_top`](crate::Tex::prune_page_top): A subroutine called `prune_page_top` takes a pointer to a vlist and returns a pointer to a modified vlist in which all glue, kern, and penalty nodes have been deleted before the first box or rule node.
//! - [`vert_break`](crate::Tex::vert_break): Finds optimum page break.
//! - [`vsplit`](crate::Tex::vsplit): Extracts a page of height `h` from box `n`.
//!
//! # Breaking vertical lists into pages
//!
//! Part 44 of the book, §1151 to §1163.
//!
//! ## §1151
//!
//! The [`vsplit`] procedure, which implements TeX’s `\vsplit` operation,
//! is considerably simpler than [`line_break`] because it doesn’t have to
//! worry about hyphenation, and because its mission is to discover a single
//! break instead of an optimum sequence of breakpoints.  But before we get
//! into the details of [`vsplit`], we need to consider a few more basic things.
//!
//! ## §1155
//!
//! A global variable [`best_height_plus_depth`] will be set to the natural size
//! of the box that corresponds to the optimum breakpoint found by [`vert_break`].
//! (This value is used by the insertion-splitting algorithm of the page builder.)
//!
//! ## §1156
//!
//! A subtle point to be noted here is that the maximum depth `d` might be
//! negative, so [`cur_height`] and `prev_dp` might need to be corrected even
//! after a glue or kern node.
//!
//! ## §1160
//!
//! Vertical lists that are subject to the [`vert_break`] procedure should not
//! contain infinite shrinkability, since that would permit any amount of
//! information to “fit” on one page.
//!
//! ## §1163
//!
//! It’s possible that the box begins with a penalty node that is the
//! “best” break, so we must be careful to handle this special case correctly.
//!
//! [`best_height_plus_depth`]: field@crate::page::PageBuilder::best_height_plus_depth
//! [`cur_height`]: crate::paragraph::LineBreaker::cur_height
//! [`line_break`]: crate::Tex::line_break
//! [`vert_break`]: crate::Tex::vert_break
//! [`vsplit`]: crate::Tex::vsplit

use crate::Tex;
use crate::strings::StrNumber;
use crate::arith::{INF_BAD, Scaled, badness};
use crate::print::LOG_ONLY;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::nodes::*;
use crate::equivalents::SPLIT_TOP_SKIP_CODE;
use crate::input::scan::CurValLevel;
use crate::pdf::output::is_bit_set;
use crate::build::pack::{ADDITIONAL, EXACTLY};
use crate::paragraph::LineBreaker;
use crate::etex::MARK_VAL;

impl LineBreaker {
    /// The natural height.
    ///
    /// §1154
    pub fn cur_height(&self) -> Scaled {
        self.active_width[0]
    }

    /// The natural height.
    ///
    /// §1154
    pub fn set_cur_height(&mut self, v: Scaled) {
        self.active_width[0] = v;
    }
}

/// # Breaking vertical lists into pages
///
/// See [`page::split`](crate::page::split).
impl Tex {
    /// A subroutine called `prune_page_top` takes a pointer to a vlist and
    /// returns a pointer to a modified vlist in which all glue, kern, and penalty nodes
    /// have been deleted before the first box or rule node. However, the first
    /// box or rule is actually preceded by a newly created glue node designed so that
    /// the topmost baseline will be at distance [`split_top_skip`] from the top,
    /// whenever this is possible without backspacing.
    ///
    /// When the second argument `s` is `false` the deleted nodes are destroyed,
    /// otherwise they are collected in a list starting at [`split_disc`].
    ///
    /// In this routine and those that follow, we make use of the fact that a
    /// vertical list contains no character nodes, hence the [`type`] field exists
    /// for each node in the list.
    ///
    /// §1152
    ///
    /// [`split_disc`]: crate::etex::Etex::split_disc
    /// [`split_top_skip`]: crate::equivalents::Equivalents::split_top_skip
    /// [`type`]: crate::memory::Memory::type_
    pub fn prune_page_top(
        &mut self,
        mut p: Pointer,
        mut s: bool,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut prev_p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        prev_p = Pointer(4999996);
        self.memory.set_link(Pointer(4999996), p);
        while p != 0 {
            let mut case0_of = self.memory.type_(p).0;
            'case0: loop {
                match case0_of {
                    0 | 1 | 2 => {
                        q = self.new_skip_param(SPLIT_TOP_SKIP_CODE)?;
                        self.memory.set_link(prev_p, q);
                        self.memory.set_link(q, p);
                        if self.memory.width(self.memory.temp_ptr)
                            > self.memory.height(p)
                        {
                            self.memory
                                .set_width(
                                    self.memory.temp_ptr,
                                    self.memory.width(self.memory.temp_ptr)
                                        - self.memory.height(p),
                                );
                        } else {
                            self.memory.set_width(self.memory.temp_ptr, Scaled(0));
                        };
                        p = Pointer(0);
                    }
                    8 | 4 | 3 => {
                        if self.memory.type_(p) == WHATSIT_NODE
                            && (self.memory.subtype(p) == 37
                                || self.memory.subtype(p) == 38)
                        {
                            self.printer
                                .print(1362, &mut self.equivalents, &mut self.strings);
                            case0_of = 10;
                            continue 'case0;
                        }
                        prev_p = p;
                        p = self.memory.link(prev_p);
                    }
                    10 | 11 | 12 => {
                        q = p;
                        p = self.memory.link(q);
                        self.memory.set_link(q, Pointer(0));
                        self.memory.set_link(prev_p, p);
                        if s {
                            if self.etex.split_disc() == 0 {
                                self.etex.set_split_disc(q);
                            } else {
                                self.memory.set_link(r, q);
                            };
                            r = q;
                        } else {
                            self.memory.flush_node_list(q)?;
                        };
                    }
                    _ => {
                        return Err(Exit::Confusion(StrNumber(1364)));
                    }
                };
                break 'case0;
            };
        }
        ret = self.memory.link(Pointer(4999996));
        Ok(ret)
    }

    /// Finds optimum page break.
    ///
    /// The next subroutine finds the best place to break a given vertical list
    /// so as to obtain a box of height `h`, with maximum depth `d`.
    /// A pointer to the beginning of the vertical list is given,
    /// and a pointer to the optimum breakpoint is returned. The list is effectively
    /// followed by a forced break, i.e., a penalty node with the [`eject_penalty`];
    /// if the best break occurs at this artificial node, the value `null` is returned.
    ///
    /// An array of six [`scaled`] distances is used to keep track of the height
    /// from the beginning of the list to the current place, just as in [`line_break`].
    /// In fact, we use one of the same arrays, only changing its name to reflect
    /// its new significance.
    ///
    /// §1154
    ///
    /// [`eject_penalty`]: crate::memory::nodes::EJECT_PENALTY
    /// [`line_break`]: crate::Tex::line_break
    /// [`scaled`]: crate::arith::Scaled
    pub fn vert_break(
        &mut self,
        mut p: Pointer,
        mut h: Scaled,
        mut d: Scaled,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut prev_p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut pi: i32 = 0;
        let mut b: i32 = 0;
        let mut least_cost: i32 = 0;
        let mut best_place: Pointer = Pointer(0);
        let mut prev_dp: Scaled = Scaled(0);
        let mut t: Type = Type(0);
        prev_p = p;
        least_cost = 1073741823;
        self.line_breaker.active_width[0] = Scaled(0);
        self.line_breaker.active_width[1] = Scaled(0);
        self.line_breaker.active_width[2] = Scaled(0);
        self.line_breaker.active_width[3] = Scaled(0);
        self.line_breaker.active_width[4] = Scaled(0);
        self.line_breaker.active_width[5] = Scaled(0);
        prev_dp = Scaled(0);
        'l30: loop {
            'l45: {
                'l90: {
                    if p == 0 {
                        pi = EJECT_PENALTY;
                    } else {
                        match self.memory.type_(p) {
                            HLIST_NODE | VLIST_NODE | RULE_NODE => {
                                self.line_breaker
                                    .set_cur_height(
                                        self.line_breaker.cur_height() + prev_dp
                                            + self.memory.height(p),
                                    );
                                prev_dp = self.memory.depth(p);
                                break 'l45;
                            }
                            WHATSIT_NODE => {
                                if self.memory.subtype(p) == 12
                                    || self.memory.subtype(p) == 14
                                {
                                    self.line_breaker
                                        .set_cur_height(
                                            self.line_breaker.cur_height() + prev_dp
                                                + self.memory.pdf_height(p),
                                        );
                                    prev_dp = self.memory.pdf_depth(p);
                                }
                                break 'l45;
                            }
                            GLUE_NODE => {
                                if self.memory.precedes_break(prev_p) {
                                    pi = 0;
                                } else {
                                    break 'l90;
                                };
                            }
                            KERN_NODE => {
                                if self.memory.link(p) == 0 {
                                    t = PENALTY_NODE;
                                } else {
                                    t = self.memory.type_(self.memory.link(p));
                                };
                                if t == GLUE_NODE {
                                    pi = 0;
                                } else {
                                    break 'l90;
                                };
                            }
                            PENALTY_NODE => {
                                pi = self.memory.penalty(p);
                            }
                            MARK_NODE | INS_NODE => {
                                break 'l45;
                            }
                            _ => {
                                return Err(Exit::Confusion(StrNumber(1365)));
                            }
                        };
                    };
                    if pi < INF_PENALTY {
                        if self.line_breaker.cur_height() < h {
                            if self.line_breaker.active_width[2] != 0
                                || self.line_breaker.active_width[3] != 0
                                || self.line_breaker.active_width[4] != 0
                            {
                                b = 0;
                            } else {
                                b = badness(
                                    h - self.line_breaker.cur_height(),
                                    self.line_breaker.active_width[1],
                                );
                            };
                        } else if self.line_breaker.cur_height() - h
                            > self.line_breaker.active_width[5]
                        {
                            b = 1073741823;
                        } else {
                            b = badness(
                                self.line_breaker.cur_height() - h,
                                self.line_breaker.active_width[5],
                            );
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
                            self.page.best_height_plus_depth = self
                                .line_breaker
                                .cur_height() + prev_dp;
                        }
                        if b == 1073741823 || pi <= EJECT_PENALTY {
                            break 'l30;
                        }
                    }
                    if self.memory.type_(p) < GLUE_NODE
                        || self.memory.type_(p) > KERN_NODE
                    {
                        break 'l45;
                    }
                };
                if self.memory.type_(p) == KERN_NODE {
                    q = p;
                } else {
                    q = self.memory.llink(p);
                    self
                        .line_breaker
                        .active_width[(2 + self.memory.type_(q).0 - 1) as usize] = self
                        .line_breaker
                        .active_width[(2 + self.memory.type_(q).0 - 1) as usize]
                        + self.memory.stretch(q);
                    self.line_breaker.active_width[5] = self.line_breaker.active_width[5]
                        + self.memory.shrink(q);
                    if self.memory.subtype(q) != NORMAL && self.memory.shrink(q) != 0 {
                        if is_bit_set(self.equivalents.ignore_primitive_error(), 1) {
                            self.equivalents.old_selector_ignored_err = self
                                .printer
                                .selector;
                            self.printer.selector = LOG_ONLY;
                            self.printer.log_file.write_ln();
                            self.printer.log_file.write_text(b"ignored: ");
                            self.printer
                                .print(1366, &mut self.equivalents, &mut self.strings);
                            self.printer.selector = self
                                .equivalents
                                .old_selector_ignored_err;
                        } else {
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.printer
                                .print_nl(
                                    StrNumber(264),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(1366, &mut self.equivalents, &mut self.strings);
                            self.errors.help_ptr = 4;
                            self.errors.help_line[3] = StrNumber(1367);
                            self.errors.help_line[2] = StrNumber(1368);
                            self.errors.help_line[1] = StrNumber(1369);
                            self.errors.help_line[0] = StrNumber(1321);
                            self.error()?;
                        };
                        r = self.new_spec(q)?;
                        self.memory.set_subtype(r, NORMAL);
                        self.memory.delete_glue_ref(q);
                        self.memory.set_llink(p, r);
                        q = r;
                    }
                };
                self.line_breaker
                    .set_cur_height(
                        self.line_breaker.cur_height() + prev_dp + self.memory.width(q),
                    );
                prev_dp = Scaled(0);
            };
            if prev_dp > d {
                self.line_breaker
                    .set_cur_height(self.line_breaker.cur_height() + prev_dp - d);
                prev_dp = d;
            }
            prev_p = p;
            p = self.memory.link(prev_p);
        };
        ret = best_place;
        Ok(ret)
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
    /// adjusting for [`split_top_skip`]. Mark nodes in the split-off box are used to
    /// set the values of [`split_first_mark`] and [`split_bot_mark`]; we use the
    /// fact that `split_first_mark=null` if and only if `split_bot_mark=null`.
    ///
    /// The original box becomes “void” if and only if it has been entirely
    /// extracted.  The extracted box is “void” if and only if the original
    /// box was void (or if it was, erroneously, an hlist box).
    ///
    /// §1161
    ///
    /// [`split_bot_mark`]: crate::input::expand::Expansion::split_bot_mark
    /// [`split_first_mark`]: crate::input::expand::Expansion::split_first_mark
    /// [`split_top_skip`]: crate::equivalents::Equivalents::split_top_skip
    pub fn vsplit(&mut self, mut n: i32, mut h: Scaled) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut v: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        'l30: {
            self.scanner.cur_val = n;
            if self.scanner.cur_val < 256 {
                v = self.equivalents.box_(self.scanner.cur_val);
            } else {
                self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
                if self.etex.cur_ptr == 0 {
                    v = Pointer(0);
                } else {
                    v = self.memory.sa_ptr(self.etex.cur_ptr);
                };
            };
            self.memory.flush_node_list(self.etex.split_disc())?;
            self.etex.set_split_disc(Pointer(0));
            if self.etex.sa_mark() != 0 {
                if self.etex.do_marks(0, 0, self.etex.sa_mark(), &mut self.memory) {
                    self.etex.set_sa_mark(Pointer(0));
                }
            }
            if self.expansion.split_first_mark() != 0 {
                self.memory.delete_token_ref(Pointer(self.expansion.split_first_mark()));
                self.expansion.set_split_first_mark(0);
                self.memory.delete_token_ref(Pointer(self.expansion.split_bot_mark()));
                self.expansion.set_split_bot_mark(0);
            }
            if v == 0 {
                ret = Pointer(0);
                return Ok(ret);
            }
            if self.memory.type_(v) != VLIST_NODE {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(347, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(
                        StrNumber(1370),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(1371, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(
                        StrNumber(1372),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1373);
                self.errors.help_line[0] = StrNumber(1374);
                self.error()?;
                ret = Pointer(0);
                return Ok(ret);
            }
            q = self
                .vert_break(
                    self.memory.list_ptr(v),
                    h,
                    self.equivalents.split_max_depth(),
                )?;
            p = self.memory.list_ptr(v);
            if p == q {
                self.memory.set_list_ptr(v, Pointer(0));
            } else {
                loop {
                    if self.memory.type_(p) == MARK_NODE {
                        if self.memory.mark_class(p) != 0 {
                            self.find_sa_element(
                                MARK_VAL,
                                self.memory.mark_class(p),
                                true,
                            )?;
                            if self.memory.sa_split_first_mark(self.etex.cur_ptr) == 0 {
                                self.memory
                                    .set_sa_split_first_mark(
                                        self.etex.cur_ptr,
                                        Pointer(self.memory.mark_ptr(p)),
                                    );
                                self.memory
                                    .set_token_ref_count(
                                        self.memory.mark_ptr(p),
                                        self.memory.token_ref_count(self.memory.mark_ptr(p)) + 1,
                                    );
                            } else {
                                self.memory
                                    .delete_token_ref(
                                        Pointer(self.memory.sa_split_bot_mark(self.etex.cur_ptr)),
                                    );
                            };
                            self.memory
                                .set_sa_split_bot_mark(
                                    self.etex.cur_ptr,
                                    self.memory.mark_ptr(p),
                                );
                            self.memory
                                .set_token_ref_count(
                                    self.memory.mark_ptr(p),
                                    self.memory.token_ref_count(self.memory.mark_ptr(p)) + 1,
                                );
                        } else if self.expansion.split_first_mark() == 0 {
                            self.expansion.set_split_first_mark(self.memory.mark_ptr(p));
                            self.expansion
                                .set_split_bot_mark(self.expansion.split_first_mark());
                            self.memory
                                .set_token_ref_count(
                                    self.expansion.split_first_mark(),
                                    self
                                        .memory
                                        .token_ref_count(self.expansion.split_first_mark()) + 2,
                                );
                        } else {
                            self.memory
                                .delete_token_ref(Pointer(self.expansion.split_bot_mark()));
                            self.expansion.set_split_bot_mark(self.memory.mark_ptr(p));
                            self.memory
                                .set_token_ref_count(
                                    self.expansion.split_bot_mark(),
                                    self.memory.token_ref_count(self.expansion.split_bot_mark())
                                        + 1,
                                );
                        };
                    }
                    if self.memory.link(p) == q {
                        self.memory.set_link(p, Pointer(0));
                        break 'l30;
                    }
                    p = self.memory.link(p);
                };
            };
        };
        q = self.prune_page_top(q, self.equivalents.saving_vdiscards() > 0)?;
        p = self.memory.list_ptr(v);
        self.memory.free_node(v, BOX_NODE_SIZE);
        if q != 0 {
            q = self.vpackage(q, Scaled(0), ADDITIONAL, Scaled(1073741823))?;
        }
        if self.scanner.cur_val < 256 {
            self.equivalents.set_box(self.scanner.cur_val, q);
        } else {
            self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
            if self.etex.cur_ptr != 0 {
                self.memory.set_sa_ptr(self.etex.cur_ptr, q);
                self.memory
                    .set_sa_ref(
                        self.etex.cur_ptr,
                        self.memory.sa_ref(self.etex.cur_ptr) + 1,
                    );
                self.etex.delete_sa_ref(self.etex.cur_ptr, &mut self.memory);
            }
        };
        ret = self.vpackage(p, h, EXACTLY, self.equivalents.split_max_depth())?;
        Ok(ret)
    }
}
