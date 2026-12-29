//! Part 45: The page builder
//!
//! # §1164
//!
//! When TeX appends new material to its main vlist in vertical mode, it uses
//! a method something like `vsplit` to decide where a page ends, except that
//! the calculations are done “on line” as new items come in.
//! The main complication in this process is that insertions must be put
//! into their boxes and removed from the vlist, in a more-or-less optimum manner.
//!
//! We shall use the term “current page” for that part of the main vlist that
//! is being considered as a candidate for being broken off and sent to the
//! user’s output routine. The current page starts at `link(page_head)`, and
//! it ends at `page_tail`.  We have `page_head=page_tail` if this list is empty.
//!
//! Utter chaos would reign if the user kept changing page specifications
//! while a page is being constructed, so the page builder keeps the pertinent
//! specifications frozen as soon as the page receives its first box or
//! insertion.  The global variable `page_contents` is `empty` when the
//! current page contains only mark nodes and content-less whatsit nodes; it
//! is `inserts_only` if the page contains only insertion nodes in addition to
//! marks and whatsits.  Glue nodes, kern nodes, and penalty nodes are
//! discarded until a box or rule node appears, at which time `page_contents`
//! changes to `box_there`.  As soon as `page_contents` becomes non-`empty`,
//! the current `vsize` and `max_depth` are squirreled away into `page_goal`
//! and `page_max_depth`; the latter values will be used until the page has
//! been forwarded to the user’s output routine. The `\topskip` adjustment
//! is made when `page_contents` changes to `box_there`.
//!
//! Although `page_goal` starts out equal to `vsize`, it is decreased by the
//! scaled natural height-plus-depth of the insertions considered so far, and by
//! the `\skip` corrections for those insertions. Therefore it represents
//! the size into which the non-inserted material should fit, assuming that
//! all insertions in the current page have been made.
//!
//! The global variables `best_page_break` and `least_page_cost` correspond
//! respectively to the local variables `best_place` and `least_cost` in the
//! `vert_break` routine that we have already studied; i.e., they record the
//! location and value of the best place currently known for breaking the
//! current page. The value of `page_goal` at the time of the best break is
//! stored in `best_size`.
//!
//! # §1165
//!
//! The page builder has another data structure to keep track of insertions.
//! This is a list of four-word nodes, starting and ending at `page_ins_head`.
//! That is, the first element of the list is node `r=link(page_ins_head)`;
//! node `r_j` is followed by `r=link(r)`; and if there are
//! `n` items we have `r=page_ins_head`. The `subtype` field of
//! each node in this list refers to an insertion number; for example, ‘`\insert 250`’ would correspond to a node whose `subtype` is `qi(250)`
//! (the same as the `subtype` field of the relevant `ins_node`). These `subtype`
//! fields are in increasing order, and `subtype(page_ins_head)= qi(255)`, so `page_ins_head` serves as a convenient sentinel
//! at the end of the list. A record is present for each insertion number that
//! appears in the current page.
//!
//! The `type` field in these nodes distinguishes two possibilities that
//! might occur as we look ahead before deciding on the optimum page break.
//! If `type(r)=inserting`, then `height(r)` contains the total of the
//! height-plus-depth dimensions of the box and all its inserts seen so far.
//! If `type(r)=split_up`, then no more insertions will be made into this box,
//! because at least one previous insertion was too big to fit on the current
//! page; `broken_ptr(r)` points to the node where that insertion will be
//! split, if TeX decides to split it, `broken_ins(r)` points to the
//! insertion node that was tentatively split, and `height(r)` includes also the
//! natural height plus depth of the part that would be split off.
//!
//! In both cases, `last_ins_ptr(r)` points to the last `ins_node`
//! encountered for box `qo(subtype(r))` that would be at least partially
//! inserted on the next page; and `best_ins_ptr(r)` points to the last
//! such `ins_node` that should actually be inserted, to get the page with
//! minimum badness among all page breaks considered so far. We have
//! `best_ins_ptr(r)=null` if and only if no insertion for this box should
//! be made to produce this optimum page.
//!
//! The data structure definitions here use the fact that the `height` field
//! appears in the fourth word of a box node.
//!
//! # §1166
//!
//! An array `page_so_far` records the heights and depths of everything
//! on the current page. This array contains six `scaled` numbers, like the
//! similar arrays already considered in `line_break` and `vert_break`; and it
//! also contains `page_goal` and `page_depth`, since these values are
//! all accessible to the user via `set_page_dimen` commands. The
//! value of `page_so_far[1]` is also called `page_total`.  The stretch
//! and shrink components of the `\skip` corrections for each insertion are
//! included in `page_so_far`, but the natural space components of these
//! corrections are not, since they have been subtracted from `page_goal`.
//!
//! The variable `page_depth` records the depth of the current page; it has been
//! adjusted so that it is at most `page_max_depth`. The variable
//! `last_glue` points to the glue specification of the most recent node
//! contributed from the contribution list, if this was a glue node; otherwise
//! `last_glue=max_halfword`. (If the contribution list is nonempty,
//! however, the value of `last_glue` is not necessarily accurate.)
//! The variables `last_penalty`, `last_kern`, and `last_node_type`
//! are similar.  And
//! finally, `insert_penalties` holds the sum of the penalties associated with
//! all split and floating insertions.
//!
//! # §1172
//!
//! Pages are built by appending nodes to the current list in TeX’s
//! vertical mode, which is at the outermost level of the semantic nest. This
//! vlist is split into two parts; the “current page” that we have been
//! talking so much about already, and the “contribution list” that receives
//! new nodes as they are created.  The current page contains everything that
//! the page builder has accounted for in its data structures, as described
//! above, while the contribution list contains other things that have been
//! generated by other parts of TeX but have not yet been
//! seen by the page builder.
//! The contribution list starts at `link(contrib_head)`, and it ends at the
//! current node in TeX’s vertical mode.
//!
//! When TeX has appended new material in vertical mode, it calls the procedure
//! `build_page`, which tries to catch up by moving nodes from the contribution
//! list to the current page. This procedure will succeed in its goal of
//! emptying the contribution list, unless a page break is discovered, i.e.,
//! unless the current page has grown to the point where the optimum next
//! page break has been determined. In the latter case, the nodes after the
//! optimum break will go back onto the contribution list, and control will
//! effectively pass to the user’s output routine.
//!
//! We make `type(page_head)=glue_node`, so that an initial glue node on
//! the current page will not be considered a valid breakpoint.
//!
//! # §1173
//!
//! The global variable `output_active` is true during the time the
//! user’s output routine is driving TeX.
//!
//! # §1175
//!
//! The page builder is ready to start a fresh page if we initialize
//! the following state variables. (However, the page insertion list is initialized
//! elsewhere.)
//!
//! # §1181
//!
//! The code here is an example of a many-way switch into routines that
//! merge together in different places. Some people call this unstructured
//! programming, but the author doesn’t see much wrong with it, as long as
//! the various labels have a well-understood meaning.
//!
//! # §1184
//!
//! The title of this section is already so long, it seems best to avoid
//! making it more accurate but still longer, by mentioning the fact that a
//! kern node at the end of the contribution list will not be contributed until
//! we know its successor.
//!
//! # §1193
//!
//! We take note of the value of `\skip` `n` and the height plus depth
//! of `\box` `n` only when the first `\insert` `n` node is
//! encountered for a new page. A user who changes the contents of `\box` `n`
//! after that first `\insert` `n` had better be either extremely careful
//! or extremely lucky, or both.
//!
//! # §1194
//!
//! Here is the code that will split a long footnote between pages, in an
//! emergency. The current situation deserves to be recapitulated: Node `p`
//! is an insertion into box `n`; the insertion will not fit, in its entirety,
//! either because it would make the total contents of box `n` greater than
//! `\dimen` `n`, or because it would make the incremental amount of growth
//! `h` greater than the available space `delta`, or both. (This amount `h` has
//! been weighted by the insertion scaling factor, i.e., by `\count` `n`
//! over 1000.) Now we will choose the best way to break the vlist of the
//! insertion, using the same criteria as in the `\vsplit` operation.
//!
//! # §1198
//!
//! As the page is finally being prepared for output,
//! pointer `p` runs through the vlist, with `prev_p` trailing behind;
//! pointer `q` is the tail of a list of insertions that
//! are being held over for a subsequent page.
//!
//! # §1201
//!
//! When the following code is executed, the current page runs from node
//! `link(page_head)` to node `prev_p`, and the nodes from `p` to `page_tail`
//! are to be placed back at the front of the contribution list. Furthermore
//! the heldover insertions appear in a list from `link(hold_head)` to `q`; we
//! will put them into the current page list for safekeeping while the user’s
//! output routine is active.  We might have `q=hold_head`; and `p=null` if
//! and only if `prev_p=page_tail`. Error messages are suppressed within
//! `vpackage`, since the box might appear to be overfull or underfull simply
//! because the stretch and shrink from the `\skip` registers for inserts
//! are not actually present in the box.
//!
//! # §1202
//!
//! If many insertions are supposed to go into the same box, we want to know
//! the position of the last node in that box, so that we don’t need to waste time
//! when linking further information into it. The `last_ins_ptr` fields of the
//! page insertion nodes are therefore used for this purpose during the
//! packaging phase.
//!
//! # §1204
//!
//! We will set `best_ins_ptr:=null` and package the box corresponding to
//! insertion node `r`, just after making the final insertion into that box.
//! If this final insertion is ‘`split_up`’, the remainder after splitting
//! and pruning (if any) will be carried over to the next page.
//!
//! # §1207
//!
//! The list of heldover insertions, running from `link(page_head)` to
//! `page_tail`, must be moved to the contribution list when the user has
//! specified no output routine.
//!
//! # §1210
//!
//! When the user’s output routine finishes, it has constructed a vlist
//! in internal vertical mode, and TeX will do the following:
use super::*;
/// `page_contents` when a box or rule has been contributed.
///
/// §1164
pub const BOX_THERE: i32 = 2;
/// An insertion class that has not yet overflowed.
///
/// §1165
pub const INSERTING: i32 = 0;
/// `page_contents` when an insert node has been contributed, but no boxes.
///
/// §1164
pub const INSERTS_ONLY: i32 = 1;
/// Number of words for a page insertion node.
///
/// §1165
pub const PAGE_INS_NODE_SIZE: i32 = 4;
/// An overflowed insertion class.
///
/// §1165
pub const SPLIT_UP: i32 = 1;
impl Tex {
    /// An insertion for this class will break here if anywhere.
    ///
    /// §1165
    pub fn broken_ptr(&self, p: i32) -> i32 {
        self.link(p + 1)
    }
    /// An insertion for this class will break here if anywhere.
    ///
    /// §1165
    pub fn set_broken_ptr(&mut self, p: i32, v: i32) {
        self.set_link(p + 1, v);
    }
    /// This insertion might break at `broken_ptr`.
    ///
    /// §1165
    pub fn broken_ins(&self, p: i32) -> i32 {
        self.info(p + 1)
    }
    /// This insertion might break at `broken_ptr`.
    ///
    /// §1165
    pub fn set_broken_ins(&mut self, p: i32, v: i32) {
        self.set_info(p + 1, v);
    }
    /// The most recent insertion for this `subtype`.
    ///
    /// §1165
    pub fn last_ins_ptr(&self, p: i32) -> i32 {
        self.link(p + 2)
    }
    /// The most recent insertion for this `subtype`.
    ///
    /// §1165
    pub fn set_last_ins_ptr(&mut self, p: i32, v: i32) {
        self.set_link(p + 2, v);
    }
    /// The optimum most recent insertion.
    ///
    /// §1165
    pub fn best_ins_ptr(&self, p: i32) -> i32 {
        self.info(p + 2)
    }
    /// The optimum most recent insertion.
    ///
    /// §1165
    pub fn set_best_ins_ptr(&mut self, p: i32, v: i32) {
        self.set_info(p + 2, v);
    }
    /// Desired height of information on page being built.
    ///
    /// §1166
    pub fn page_goal(&self) -> i32 {
        self.page_so_far[0]
    }
    /// Desired height of information on page being built.
    ///
    /// §1166
    pub fn set_page_goal(&mut self, v: i32) {
        self.page_so_far[0] = v;
    }
    /// Height of the current page.
    ///
    /// §1166
    pub fn page_total(&self) -> i32 {
        self.page_so_far[1]
    }
    /// Height of the current page.
    ///
    /// §1166
    pub fn set_page_total(&mut self, v: i32) {
        self.page_so_far[1] = v;
    }
    /// Shrinkability of the current page.
    ///
    /// §1166
    pub fn page_shrink(&self) -> i32 {
        self.page_so_far[6]
    }
    /// Shrinkability of the current page.
    ///
    /// §1166
    pub fn set_page_shrink(&mut self, v: i32) {
        self.page_so_far[6] = v;
    }
    /// Depth of the current page.
    ///
    /// §1166
    pub fn page_depth(&self) -> i32 {
        self.page_so_far[7]
    }
    /// Depth of the current page.
    ///
    /// §1166
    pub fn set_page_depth(&mut self, v: i32) {
        self.page_so_far[7] = v;
    }
    /// Tail of the contribution list.
    ///
    /// §1179
    pub fn set_contrib_tail(&mut self, v: i32) {
        self.nest[0].tail_field = v;
    }
    /// §1169
    pub fn print_totals(&mut self) {
        self.print_scaled(self.page_total());
        if self.page_so_far[2] != 0 {
            self.print(319);
            self.print_scaled(self.page_so_far[2]);
            self.print(347);
        }
        if self.page_so_far[3] != 0 {
            self.print(319);
            self.print_scaled(self.page_so_far[3]);
            self.print(318);
        }
        if self.page_so_far[4] != 0 {
            self.print(319);
            self.print_scaled(self.page_so_far[4]);
            self.print(1383);
        }
        if self.page_so_far[5] != 0 {
            self.print(319);
            self.print_scaled(self.page_so_far[5]);
            self.print(1384);
        }
        if self.page_shrink() != 0 {
            self.print(320);
            self.print_scaled(self.page_shrink());
        }
    }
    /// Here is a procedure that is called when the `page_contents` is changing
    /// from `empty` to `inserts_only` or `box_there`.
    ///
    /// §1171
    pub fn freeze_page_specs(&mut self, mut s: i32) {
        self.page_contents = s;
        self.set_page_goal(self.vsize());
        self.page_max_depth = self.max_depth();
        self.set_page_depth(0);
        self.page_so_far[1] = 0;
        self.page_so_far[2] = 0;
        self.page_so_far[3] = 0;
        self.page_so_far[4] = 0;
        self.page_so_far[5] = 0;
        self.page_so_far[6] = 0;
        self.least_page_cost = 1073741823;
        if self.tracing_pages() > 0 {
            self.begin_diagnostic();
            self.print_nl(1392);
            self.print_scaled(self.page_goal());
            self.print(1393);
            self.print_scaled(self.page_max_depth);
            self.end_diagnostic(false);
        }
    }
    /// At certain times box 255 is supposed to be void (i.e., `null`),
    /// or an insertion box is supposed to be ready to accept a vertical list.
    /// If not, an error message is printed, and the following subroutine
    /// flushes the unwanted contents, reporting them to the user.
    ///
    /// §1176
    pub fn box_error(&mut self, mut n: i32) {
        self.error();
        self.begin_diagnostic();
        self.print_nl(987);
        self.show_box(self.box_(n));
        self.end_diagnostic(true);
        self.flush_node_list(self.box_(n));
        self.set_box(n, 0);
    }
    /// The following procedure guarantees that a given box register
    /// does not contain an `\hbox`.
    ///
    /// §1177
    pub fn ensure_vbox(&mut self, mut n: i32) {
        let mut p: i32 = 0;
        p = self.box_(n);
        if p != 0 {
            if self.type_(p) == HLIST_NODE {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1394);
                self.help_ptr = 3;
                self.help_line[2] = 1395;
                self.help_line[1] = 1396;
                self.help_line[0] = 1397;
                self.box_error(n);
            }
        }
    }
    /// When the page builder has looked at as much material as could appear before
    /// the next page break, it makes its decision. The break that gave minimum
    /// badness will be used to put a completed “page” into box 255, with insertions
    /// appended to their other boxes.
    ///
    /// We also set the values of `top_mark`, `first_mark`, and `bot_mark`. The
    /// program uses the fact that `bot_mark<>null` implies `first_mark<>null`;
    /// it also knows that `bot_mark=null` implies `top_mark=first_mark=null`.
    ///
    /// The `fire_up` subroutine prepares to output the current page at the best
    /// place; then it fires up the user’s output routine, if there is one,
    /// or it simply ships out the page. There is one parameter, `c`, which represents
    /// the node that was being contributed to the page when the decision to
    /// force an output was made.
    ///
    /// §1196
    pub fn fire_up(&mut self, mut c: i32) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut s: i32 = 0;
        let mut prev_p: i32 = 0;
        let mut n: i32 = 0;
        let mut wait: bool = false;
        let mut save_vbadness: i32 = 0;
        let mut save_vfuzz: i32 = 0;
        let mut save_split_top_skip: i32 = 0;
        if self.type_(self.best_page_break) == PENALTY_NODE {
            self.geq_word_define(629057, self.penalty(self.best_page_break));
            self.set_penalty(self.best_page_break, INF_PENALTY);
        } else {
            self.geq_word_define(629057, INF_PENALTY);
        };
        if self.sa_mark() != 0 {
            if self.do_marks(1, 0, self.sa_mark()) {
                self.set_sa_mark(0);
            }
        }
        if self.bot_mark() != 0 {
            if self.top_mark() != 0 {
                self.delete_token_ref(self.top_mark());
            }
            self.set_top_mark(self.bot_mark());
            self.set_token_ref_count(
                self.top_mark(),
                self.token_ref_count(self.top_mark()) + 1,
            );
            self.delete_token_ref(self.first_mark());
            self.set_first_mark(0);
        }
        if c == self.best_page_break {
            self.best_page_break = 0;
        }
        if self.box_(255) != 0 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(347);
            self.print_esc(424);
            self.print(1407);
            self.help_ptr = 2;
            self.help_line[1] = 1408;
            self.help_line[0] = 1397;
            self.box_error(255);
        }
        self.insert_penalties = 0;
        save_split_top_skip = self.split_top_skip();
        if self.holding_inserts() <= 0 {
            r = self.link(4999999);
            while r != 4999999 {
                if self.best_ins_ptr(r) != 0 {
                    n = self.subtype(r);
                    self.ensure_vbox(n);
                    if self.box_(n) == 0 {
                        let t0 = self.new_null_box();
                        self.set_box(n, t0);
                    }
                    p = self.box_(n) + LIST_OFFSET;
                    while self.link(p) != 0 {
                        p = self.link(p);
                    }
                    self.set_last_ins_ptr(r, p);
                }
                r = self.link(r);
            }
        }
        q = 4999995;
        self.set_link(q, 0);
        prev_p = 4999997;
        p = self.link(prev_p);
        while p != self.best_page_break {
            if self.type_(p) == INS_NODE {
                if self.holding_inserts() <= 0 {
                    r = self.link(4999999);
                    while self.subtype(r) != self.subtype(p) {
                        r = self.link(r);
                    }
                    if self.best_ins_ptr(r) == 0 {
                        wait = true;
                    } else {
                        wait = false;
                        s = self.last_ins_ptr(r);
                        self.set_link(s, self.ins_ptr(p));
                        if self.best_ins_ptr(r) == p {
                            if self.type_(r) == SPLIT_UP {
                                if self.broken_ins(r) == p && self.broken_ptr(r) != 0 {
                                    while self.link(s) != self.broken_ptr(r) {
                                        s = self.link(s);
                                    }
                                    self.set_link(s, 0);
                                    self.set_split_top_skip(self.split_top_ptr(p));
                                    let t1 = self.prune_page_top(self.broken_ptr(r), false);
                                    self.set_ins_ptr(p, t1);
                                    if self.ins_ptr(p) != 0 {
                                        self.temp_ptr = self
                                            .vpackage(self.ins_ptr(p), 0, ADDITIONAL, 1073741823);
                                        self.set_height(
                                            p,
                                            self.height(self.temp_ptr) + self.depth(self.temp_ptr),
                                        );
                                        self.free_node(self.temp_ptr, BOX_NODE_SIZE);
                                        wait = true;
                                    }
                                }
                            }
                            self.set_best_ins_ptr(r, 0);
                            n = self.subtype(r);
                            self.temp_ptr = self.list_ptr(self.box_(n));
                            self.free_node(self.box_(n), BOX_NODE_SIZE);
                            let t2 = self
                                .vpackage(self.temp_ptr, 0, ADDITIONAL, 1073741823);
                            self.set_box(n, t2);
                        } else {
                            while self.link(s) != 0 {
                                s = self.link(s);
                            }
                            self.set_last_ins_ptr(r, s);
                        };
                    };
                    self.set_link(prev_p, self.link(p));
                    self.set_link(p, 0);
                    if wait {
                        self.set_link(q, p);
                        q = p;
                        self.insert_penalties += 1;
                    } else {
                        self.delete_glue_ref(self.split_top_ptr(p));
                        self.free_node(p, INS_NODE_SIZE);
                    };
                    p = prev_p;
                }
            } else if self.type_(p) == MARK_NODE {
                if self.mark_class(p) != 0 {
                    self.find_sa_element(MARK_VAL, self.mark_class(p), true);
                    if self.sa_first_mark(self.cur_ptr) == 0 {
                        self.set_sa_first_mark(self.cur_ptr, self.mark_ptr(p));
                        self.set_token_ref_count(
                            self.mark_ptr(p),
                            self.token_ref_count(self.mark_ptr(p)) + 1,
                        );
                    }
                    if self.sa_bot_mark(self.cur_ptr) != 0 {
                        self.delete_token_ref(self.sa_bot_mark(self.cur_ptr));
                    }
                    self.set_sa_bot_mark(self.cur_ptr, self.mark_ptr(p));
                    self.set_token_ref_count(
                        self.mark_ptr(p),
                        self.token_ref_count(self.mark_ptr(p)) + 1,
                    );
                } else {
                    if self.first_mark() == 0 {
                        self.set_first_mark(self.mark_ptr(p));
                        self.set_token_ref_count(
                            self.first_mark(),
                            self.token_ref_count(self.first_mark()) + 1,
                        );
                    }
                    if self.bot_mark() != 0 {
                        self.delete_token_ref(self.bot_mark());
                    }
                    self.set_bot_mark(self.mark_ptr(p));
                    self.set_token_ref_count(
                        self.bot_mark(),
                        self.token_ref_count(self.bot_mark()) + 1,
                    );
                };
            }
            prev_p = p;
            p = self.link(prev_p);
        }
        self.set_split_top_skip(save_split_top_skip);
        if p != 0 {
            if self.link(4999998) == 0 {
                if self.nest_ptr == 0 {
                    self.set_tail(self.page_tail);
                } else {
                    self.set_contrib_tail(self.page_tail);
                };
            }
            self.set_link(self.page_tail, self.link(4999998));
            self.set_link(4999998, p);
            self.set_link(prev_p, 0);
        }
        save_vbadness = self.vbadness();
        self.set_vbadness(INF_BAD);
        save_vfuzz = self.vfuzz();
        self.set_vfuzz(1073741823);
        let t3 = self
            .vpackage(
                self.link(4999997),
                self.best_size,
                EXACTLY,
                self.page_max_depth,
            );
        self.set_box(255, t3);
        self.set_vbadness(save_vbadness);
        self.set_vfuzz(save_vfuzz);
        if self.last_glue != 268435455 {
            self.delete_glue_ref(self.last_glue);
        }
        self.page_contents = EMPTY;
        self.page_tail = 4999997;
        self.set_link(4999997, 0);
        self.last_glue = 268435455;
        self.last_penalty = 0;
        self.last_kern = 0;
        self.last_node_type = -1;
        self.set_page_depth(0);
        self.page_max_depth = 0;
        if q != 4999995 {
            self.set_link(4999997, self.link(4999995));
            self.page_tail = q;
        }
        r = self.link(4999999);
        while r != 4999999 {
            q = self.link(r);
            self.free_node(r, PAGE_INS_NODE_SIZE);
            r = q;
        }
        self.set_link(4999999, 4999999);
        if self.sa_mark() != 0 {
            if self.do_marks(2, 0, self.sa_mark()) {
                self.set_sa_mark(0);
            }
        }
        if self.top_mark() != 0 && self.first_mark() == 0 {
            self.set_first_mark(self.top_mark());
            self.set_token_ref_count(
                self.top_mark(),
                self.token_ref_count(self.top_mark()) + 1,
            );
        }
        if self.output_routine() != 0 {
            if self.dead_cycles >= self.max_dead_cycles() {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1409);
                self.print_int(self.dead_cycles);
                self.print(1410);
                self.help_ptr = 3;
                self.help_line[2] = 1411;
                self.help_line[1] = 1412;
                self.help_line[0] = 1413;
                self.error();
            } else {
                self.output_active = true;
                self.dead_cycles += 1;
                self.push_nest();
                self.set_mode(-1);
                self.set_prev_depth(self.pdf_ignored_dimen());
                self.set_mode_line(-self.line);
                self.begin_token_list(self.output_routine(), OUTPUT_TEXT);
                self.new_save_level(OUTPUT_GROUP);
                self.normal_paragraph();
                self.scan_left_brace();
                return;
            };
        }
        if self.link(4999997) != 0 {
            if self.link(4999998) == 0 {
                if self.nest_ptr == 0 {
                    self.set_tail(self.page_tail);
                } else {
                    self.set_contrib_tail(self.page_tail);
                };
            } else {
                self.set_link(self.page_tail, self.link(4999998));
            };
            self.set_link(4999998, self.link(4999997));
            self.set_link(4999997, 0);
            self.page_tail = 4999997;
        }
        self.flush_node_list(self.page_disc());
        self.set_page_disc(0);
        self.ship_out(self.box_(255));
        self.set_box(255, 0);
    }
    /// Append contributions to the current page.
    ///
    /// TeX is not always in vertical mode at the time `build_page`
    /// is called; the current mode reflects what TeX should return to, after
    /// the contribution list has been emptied. A call on `build_page` should
    /// be immediately followed by ‘`goto big_switch`’, which is TeX’s central
    /// control point.
    ///
    /// §1178
    pub fn build_page(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut b: i32 = 0;
        let mut c: i32 = 0;
        let mut pi: i32 = 0;
        let mut n: i32 = 0;
        let mut delta: i32 = 0;
        let mut h: i32 = 0;
        let mut w: i32 = 0;
        if self.link(4999998) == 0 || self.output_active {
            return;
        }
        loop {
            'l30: {
                'l31: {
                    'l80: {
                        'l90: {
                            'l22_loop: loop {
                                p = self.link(4999998);
                                if self.last_glue != 268435455 {
                                    self.delete_glue_ref(self.last_glue);
                                }
                                self.last_penalty = 0;
                                self.last_kern = 0;
                                self.last_node_type = self.type_(p) + 1;
                                if self.type_(p) == GLUE_NODE {
                                    self.last_glue = self.llink(p);
                                    self.set_glue_ref_count(
                                        self.last_glue,
                                        self.glue_ref_count(self.last_glue) + 1,
                                    );
                                } else {
                                    self.last_glue = 268435455;
                                    if self.type_(p) == PENALTY_NODE {
                                        self.last_penalty = self.penalty(p);
                                    } else if self.type_(p) == KERN_NODE {
                                        self.last_kern = self.width(p);
                                    }
                                };
                                match self.type_(p) {
                                    HLIST_NODE | VLIST_NODE | RULE_NODE => {
                                        if self.page_contents < BOX_THERE {
                                            if self.page_contents == EMPTY {
                                                self.freeze_page_specs(BOX_THERE);
                                            } else {
                                                self.page_contents = BOX_THERE;
                                            };
                                            q = self.new_skip_param(TOP_SKIP_CODE);
                                            if self.width(self.temp_ptr) > self.height(p) {
                                                self.set_width(
                                                    self.temp_ptr,
                                                    self.width(self.temp_ptr) - self.height(p),
                                                );
                                            } else {
                                                self.set_width(self.temp_ptr, 0);
                                            };
                                            self.set_link(q, p);
                                            self.set_link(4999998, q);
                                            continue 'l22_loop;
                                        } else {
                                            self.set_page_total(
                                                self.page_total() + self.page_depth() + self.height(p),
                                            );
                                            self.set_page_depth(self.depth(p));
                                            break 'l80;
                                        };
                                    }
                                    WHATSIT_NODE => {
                                        if self.page_contents < BOX_THERE
                                            && (self.subtype(p) == 37 || self.subtype(p) == 38)
                                        {
                                            self.print(1362);
                                            break 'l31;
                                        } else {
                                            if self.subtype(p) == 12 || self.subtype(p) == 14 {
                                                self.set_page_total(
                                                    self.page_total() + self.page_depth() + self.pdf_height(p),
                                                );
                                                self.set_page_depth(self.pdf_depth(p));
                                            }
                                            break 'l80;
                                        };
                                    }
                                    GLUE_NODE => {
                                        if self.page_contents < BOX_THERE {
                                            break 'l31;
                                        } else if self.precedes_break(self.page_tail) {
                                            pi = 0;
                                        } else {
                                            break 'l90;
                                        };
                                    }
                                    KERN_NODE => {
                                        if self.page_contents < BOX_THERE {
                                            break 'l31;
                                        } else if self.link(p) == 0 {
                                            return;
                                        } else if self.type_(self.link(p)) == GLUE_NODE {
                                            pi = 0;
                                        } else {
                                            break 'l90;
                                        };
                                    }
                                    PENALTY_NODE => {
                                        if self.page_contents < BOX_THERE {
                                            break 'l31;
                                        } else {
                                            pi = self.penalty(p);
                                        };
                                    }
                                    MARK_NODE => {
                                        break 'l80;
                                    }
                                    INS_NODE => {
                                        if self.page_contents == EMPTY {
                                            self.freeze_page_specs(INSERTS_ONLY);
                                        }
                                        n = self.subtype(p);
                                        r = 4999999;
                                        while n >= self.subtype(self.link(r)) {
                                            r = self.link(r);
                                        }
                                        n = n;
                                        if self.subtype(r) != n {
                                            q = self.get_node(PAGE_INS_NODE_SIZE);
                                            self.set_link(q, self.link(r));
                                            self.set_link(r, q);
                                            r = q;
                                            self.set_subtype(r, n);
                                            self.set_type(r, INSERTING);
                                            self.ensure_vbox(n);
                                            if self.box_(n) == 0 {
                                                self.set_height(r, 0);
                                            } else {
                                                self.set_height(
                                                    r,
                                                    self.height(self.box_(n)) + self.depth(self.box_(n)),
                                                );
                                            };
                                            self.set_best_ins_ptr(r, 0);
                                            q = self.skip(n);
                                            if self.count(n) == 1000 {
                                                h = self.height(r);
                                            } else {
                                                h = self.x_over_n(self.height(r), 1000) * self.count(n);
                                            };
                                            self.set_page_goal(self.page_goal() - h - self.width(q));
                                            self.page_so_far[(2 + self.type_(q)) as usize] = self
                                                .page_so_far[(2 + self.type_(q)) as usize]
                                                + self.stretch(q);
                                            self.set_page_shrink(self.page_shrink() + self.shrink(q));
                                            if self.subtype(q) != NORMAL && self.shrink(q) != 0 {
                                                if self.interaction == ERROR_STOP_MODE {}
                                                self.print_nl(264);
                                                self.print(1402);
                                                self.print_esc(407);
                                                self.print_int(n);
                                                self.help_ptr = 3;
                                                self.help_line[2] = 1403;
                                                self.help_line[1] = 1404;
                                                self.help_line[0] = 1321;
                                                self.error();
                                            }
                                        }
                                        if self.type_(r) == SPLIT_UP {
                                            self.insert_penalties += self.float_cost(p);
                                        } else {
                                            self.set_last_ins_ptr(r, p);
                                            delta = self.page_goal() - self.page_total()
                                                - self.page_depth() + self.page_shrink();
                                            if self.count(n) == 1000 {
                                                h = self.height(p);
                                            } else {
                                                h = self.x_over_n(self.height(p), 1000) * self.count(n);
                                            };
                                            if (h <= 0 || h <= delta)
                                                && self.height(p) + self.height(r) <= self.dimen(n)
                                            {
                                                self.set_page_goal(self.page_goal() - h);
                                                self.set_height(r, self.height(r) + self.height(p));
                                            } else {
                                                if self.count(n) <= 0 {
                                                    w = 1073741823;
                                                } else {
                                                    w = self.page_goal() - self.page_total()
                                                        - self.page_depth();
                                                    if self.count(n) != 1000 {
                                                        w = self.x_over_n(w, self.count(n)) * 1000;
                                                    }
                                                };
                                                if w > self.dimen(n) - self.height(r) {
                                                    w = self.dimen(n) - self.height(r);
                                                }
                                                q = self.vert_break(self.ins_ptr(p), w, self.depth(p));
                                                self.set_height(
                                                    r,
                                                    self.height(r) + self.best_height_plus_depth,
                                                );
                                                if self.tracing_pages() > 0 {
                                                    self.begin_diagnostic();
                                                    self.print_nl(1405);
                                                    self.print_int(n);
                                                    self.print(1406);
                                                    self.print_scaled(w);
                                                    self.print_char(44);
                                                    self.print_scaled(self.best_height_plus_depth);
                                                    self.print(1334);
                                                    if q == 0 {
                                                        self.print_int(EJECT_PENALTY);
                                                    } else if self.type_(q) == PENALTY_NODE {
                                                        self.print_int(self.penalty(q));
                                                    } else {
                                                        self.print_char(48);
                                                    };
                                                    self.end_diagnostic(false);
                                                }
                                                if self.count(n) != 1000 {
                                                    self.best_height_plus_depth = self
                                                        .x_over_n(self.best_height_plus_depth, 1000)
                                                        * self.count(n);
                                                }
                                                self.set_page_goal(
                                                    self.page_goal() - self.best_height_plus_depth,
                                                );
                                                self.set_type(r, SPLIT_UP);
                                                self.set_broken_ptr(r, q);
                                                self.set_broken_ins(r, p);
                                                if q == 0 {
                                                    self.insert_penalties -= 10000;
                                                } else if self.type_(q) == PENALTY_NODE {
                                                    self.insert_penalties += self.penalty(q);
                                                }
                                            };
                                        };
                                        break 'l80;
                                    }
                                    _ => {
                                        self.confusion(878);
                                    }
                                };
                                if pi < INF_PENALTY {
                                    if self.page_total() < self.page_goal() {
                                        if self.page_so_far[3] != 0 || self.page_so_far[4] != 0
                                            || self.page_so_far[5] != 0
                                        {
                                            b = 0;
                                        } else {
                                            b = self
                                                .badness(
                                                    self.page_goal() - self.page_total(),
                                                    self.page_so_far[2],
                                                );
                                        };
                                    } else if self.page_total() - self.page_goal()
                                        > self.page_shrink()
                                    {
                                        b = 1073741823;
                                    } else {
                                        b = self
                                            .badness(
                                                self.page_total() - self.page_goal(),
                                                self.page_shrink(),
                                            );
                                    };
                                    if b < 1073741823 {
                                        if pi <= EJECT_PENALTY {
                                            c = pi;
                                        } else if b < INF_BAD {
                                            c = b + pi + self.insert_penalties;
                                        } else {
                                            c = 100000;
                                        };
                                    } else {
                                        c = b;
                                    };
                                    if self.insert_penalties >= 10000 {
                                        c = 1073741823;
                                    }
                                    if self.tracing_pages() > 0 {
                                        self.begin_diagnostic();
                                        self.print_nl(37);
                                        self.print(1330);
                                        self.print_totals();
                                        self.print(1400);
                                        self.print_scaled(self.page_goal());
                                        self.print(1333);
                                        if b == 1073741823 {
                                            self.print_char(42);
                                        } else {
                                            self.print_int(b);
                                        };
                                        self.print(1334);
                                        self.print_int(pi);
                                        self.print(1401);
                                        if c == 1073741823 {
                                            self.print_char(42);
                                        } else {
                                            self.print_int(c);
                                        };
                                        if c <= self.least_page_cost {
                                            self.print_char(35);
                                        }
                                        self.end_diagnostic(false);
                                    }
                                    if c <= self.least_page_cost {
                                        self.best_page_break = p;
                                        self.best_size = self.page_goal();
                                        self.least_page_cost = c;
                                        r = self.link(4999999);
                                        while r != 4999999 {
                                            self.set_best_ins_ptr(r, self.last_ins_ptr(r));
                                            r = self.link(r);
                                        }
                                    }
                                    if c == 1073741823 || pi <= EJECT_PENALTY {
                                        self.fire_up(p);
                                        if self.output_active {
                                            return;
                                        }
                                        break 'l30;
                                    }
                                }
                                if self.type_(p) < GLUE_NODE || self.type_(p) > KERN_NODE {
                                    break 'l80;
                                }
                                break 'l22_loop;
                            };
                        };
                        if self.type_(p) == KERN_NODE {
                            q = p;
                        } else {
                            q = self.llink(p);
                            self.page_so_far[(2 + self.type_(q)) as usize] = self
                                .page_so_far[(2 + self.type_(q)) as usize]
                                + self.stretch(q);
                            self.set_page_shrink(self.page_shrink() + self.shrink(q));
                            if self.subtype(q) != NORMAL && self.shrink(q) != 0 {
                                if self.interaction == ERROR_STOP_MODE {}
                                self.print_nl(264);
                                self.print(1398);
                                self.help_ptr = 4;
                                self.help_line[3] = 1399;
                                self.help_line[2] = 1368;
                                self.help_line[1] = 1369;
                                self.help_line[0] = 1321;
                                self.error();
                                r = self.new_spec(q);
                                self.set_subtype(r, NORMAL);
                                self.delete_glue_ref(q);
                                self.set_llink(p, r);
                                q = r;
                            }
                        };
                        self.set_page_total(
                            self.page_total() + self.page_depth() + self.width(q),
                        );
                        self.set_page_depth(0);
                    };
                    if self.page_depth() > self.page_max_depth {
                        self.set_page_total(
                            self.page_total() + self.page_depth() - self.page_max_depth,
                        );
                        self.set_page_depth(self.page_max_depth);
                    }
                    self.set_link(self.page_tail, p);
                    self.page_tail = p;
                    self.set_link(4999998, self.link(p));
                    self.set_link(p, 0);
                    break 'l30;
                };
                self.set_link(4999998, self.link(p));
                self.set_link(p, 0);
                if self.saving_vdiscards() > 0 {
                    if self.page_disc() == 0 {
                        self.set_page_disc(p);
                    } else {
                        self.set_link(self.tail_page_disc(), p);
                    };
                    self.set_tail_page_disc(p);
                } else {
                    self.flush_node_list(p);
                };
            };
            if self.link(4999998) == 0 {
                break;
            }
        };
        if self.nest_ptr == 0 {
            self.set_tail(4999998);
        } else {
            self.set_contrib_tail(4999998);
        };
    }
}
