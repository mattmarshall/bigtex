//! Part 19: Saving and restoring equivalents
//!
//! # §296
//!
//! The nested structure provided by ‘`{…}`’ groups
//! in TeX means that `eqtb` entries valid in outer groups should be saved
//! and restored later if they are overridden inside the braces. When a new `eqtb`
//! value is being assigned, the program therefore checks to see if the previous
//! entry belongs to an outer level. In such a case, the old value is placed
//! on the `save_stack` just before the new value enters `eqtb`. At the
//! end of a grouping level, i.e., when the right brace is sensed, the
//! `save_stack` is used to restore the outer values, and the inner ones are
//! destroyed.
//!
//! Entries on the `save_stack` are of type `memory_word`. The top item on
//! this stack is `save_stack[p]`, where `p=save_ptr-1`; it contains three
//! fields called `save_type`, `save_level`, and `save_index`, and it is
//! interpreted in one of five ways:
//!
//! - 1\) If `save_type(p)=restore_old_value`, then
//! `save_index(p)` is a location in `eqtb` whose current value should
//! be destroyed at the end of the current group and replaced by `save_stack[p-1]`.
//! Furthermore if `save_index(p)>=int_base`, then `save_level(p)`
//! should replace the corresponding entry in `xeq_level`.
//!
//! - 2\) If `save_type(p)=restore_zero`, then `save_index(p)`
//! is a location in `eqtb` whose current value should be destroyed at the end
//! of the current group, when it should be
//! replaced by the value of `eqtb[undefined_control_sequence]`.
//!
//! - 3\) If `save_type(p)=insert_token`, then `save_index(p)`
//! is a token that should be inserted into TeX’s input when the current
//! group ends.
//!
//! - 4\) If `save_type(p)=level_boundary`, then `save_level(p)`
//! is a code explaining what kind of group we were previously in, and
//! `save_index(p)` points to the level boundary word at the bottom of
//! the entries for that group.
//! Furthermore, in extended e-TeX mode, `save_stack[p-1]` contains the
//! source line number at which the current level of grouping was entered.
//!
//! - 5\) If `save_type(p)=restore_sa`, then `sa_chain` points to a
//! chain of sparse array entries to be restored at the end of the current
//! group. Furthermore `save_index(p)` and `save_level(p)` should replace
//! the values of `sa_chain` and `sa_level` respectively.
//!
//! # §297
//!
//! ~~~text
//! Here are the group codes that are used to discriminate between different
//! kinds of groups. They allow \TeX\ to decide what special actions, if any,
//! should be performed when a group ends.
//! \def\grp{\.{\char'173...\char'175}}
//! ~~~
//!
//! Some groups are not supposed to be ended by right braces. For example,
//! the ‘`$`’ that begins a math formula causes a `math_shift_group` to
//! be started, and this should be terminated by a matching ‘`$`’. Similarly,
//! a group that starts with `\left` should end with `\right`, and
//! one that starts with `\begingroup` should end with `\endgroup`.
//!
//! # §298
//!
//! The global variable `cur_group` keeps track of what sort of group we are
//! currently in. Another global variable, `cur_boundary`, points to the
//! topmost `level_boundary` word.  And `cur_level` is the current depth of
//! nesting. The routines are designed to preserve the condition that no entry
//! in the `save_stack` or in `eqtb` ever has a level greater than `cur_level`.
//!
//! # §300
//!
//! At this time it might be a good idea for the reader to review the introduction
//! to `eqtb` that was given above just before the long lists of parameter names.
//! Recall that the “outer level” of the program is `level_one`, since
//! undefined control sequences are assumed to be “defined” at `level_zero`.
//!
//! # §301
//!
//! The following macro is used to test if there is room for up to seven more
//! entries on `save_stack`. By making a conservative test like this, we can
//! get by with testing for overflow in only a few places.
//!
//! # §311
//!
//! A global definition, which sets the level to `level_one`,
//! will not be undone by `unsave`. If at least one global definition of
//! `eqtb[p]` has been carried out within the group that just ended, the
//! last such definition will therefore survive.
//!
//! # §313
//!
//! When looking for possible pointers to a memory location, it is helpful
//! to look for references from `eqtb` that might be waiting on the
//! save stack. Of course, we might find spurious pointers too; but this
//! routine is merely an aid when debugging, and at such times we are
//! grateful for any scraps of information, even if they prove to be irrelevant.
//!
//! # §314
//!
//! Most of the parameters kept in `eqtb` can be changed freely, but there’s
//! an exception:  The magnification should not be used with two different
//! values during any TeX job, since a single magnification is applied to an
//! entire run. The global variable `mag_set` is set to the current magnification
//! whenever it becomes necessary to “freeze” it at a particular value.
use super::*;
/// Code for ‘`\hbox` `{...}`’ in vertical mode.
///
/// §297
pub const ADJUSTED_HBOX_GROUP: i32 = 3;
/// Code for ‘`\halign` `{...}`’, ‘`\valign` `{...}`’.
///
/// §297
pub const ALIGN_GROUP: i32 = 6;
/// Group code for the outside world.
///
/// §297
pub const BOTTOM_LEVEL: i32 = 0;
/// Code for ‘`\discretionary` `{...}` `{...}` `{...}`’.
///
/// §297
pub const DISC_GROUP: i32 = 10;
/// Code for ‘`\hbox` `{...}`’.
///
/// §297
pub const HBOX_GROUP: i32 = 2;
/// Code for ‘`\insert` `{...}`’, ‘`\vadjust` `{...}`’.
///
/// §297
pub const INSERT_GROUP: i32 = 11;
/// `save_type` when a token is being saved for later use.
///
/// §296
pub const INSERT_TOKEN: i32 = 2;
/// `save_type` corresponding to beginning of group.
///
/// §296
pub const LEVEL_BOUNDARY: i32 = 3;
/// Code for ‘`\mathchoice` `{...}` `{...}` `{...}` `{...}`’.
///
/// §297
pub const MATH_CHOICE_GROUP: i32 = 13;
/// Code for, e.g., ‘`^` `{...}`’.
///
/// §297
pub const MATH_GROUP: i32 = 9;
/// Code for ‘`\left...\right`’.
///
/// §297
pub const MATH_LEFT_GROUP: i32 = 16;
/// Code for ‘`$...$`’.
///
/// §297
pub const MATH_SHIFT_GROUP: i32 = 15;
/// Code for ‘`\noalign` `{...}`’.
///
/// §297
pub const NO_ALIGN_GROUP: i32 = 7;
/// Code for output routine.
///
/// §297
pub const OUTPUT_GROUP: i32 = 8;
/// `save_type` when a value should be restored later.
///
/// §296
pub const RESTORE_OLD_VALUE: i32 = 0;
/// `save_type` when sparse array entries should be restored.
///
/// §296
pub const RESTORE_SA: i32 = 4;
/// `save_type` when an undefined entry should be restored.
///
/// §296
pub const RESTORE_ZERO: i32 = 1;
/// Code for ‘`\begingroup...\endgroup`’.
///
/// §297
pub const SEMI_SIMPLE_GROUP: i32 = 14;
/// Group code for local structure only.
///
/// §297
pub const SIMPLE_GROUP: i32 = 1;
/// Code for ‘`\vbox` `{...}`’.
///
/// §297
pub const VBOX_GROUP: i32 = 4;
/// Code for ‘`\vcenter` `{...}`’.
///
/// §297
pub const VCENTER_GROUP: i32 = 12;
/// Code for ‘`\vtop` `{...}`’.
///
/// §297
pub const VTOP_GROUP: i32 = 5;
impl Tex {
    /// Classifies a `save_stack` entry.
    ///
    /// §296
    pub fn save_type(&self, p: i32) -> i32 {
        self.save_stack[p as usize].hh_b0()
    }
    /// Classifies a `save_stack` entry.
    ///
    /// §296
    pub fn set_save_type(&mut self, p: i32, v: i32) {
        self.save_stack[p as usize].set_hh_b0(v);
    }
    /// Saved level for regions 5 and 6, or group code.
    ///
    /// §296
    pub fn save_level(&self, p: i32) -> i32 {
        self.save_stack[p as usize].hh_b1()
    }
    /// Saved level for regions 5 and 6, or group code.
    ///
    /// §296
    pub fn set_save_level(&mut self, p: i32, v: i32) {
        self.save_stack[p as usize].set_hh_b1(v);
    }
    /// `eqtb` location or token or `save_stack` location.
    ///
    /// §296
    pub fn save_index(&self, p: i32) -> i32 {
        self.save_stack[p as usize].hh_rh()
    }
    /// `eqtb` location or token or `save_stack` location.
    ///
    /// §296
    pub fn set_save_index(&mut self, p: i32, v: i32) {
        self.save_stack[p as usize].set_hh_rh(v);
    }
    /// §302
    pub fn saved(&self, p: i32) -> i32 {
        self.save_stack[(self.save_ptr + p) as usize].int()
    }
    /// §302
    pub fn set_saved(&mut self, p: i32, v: i32) {
        self.save_stack[(self.save_ptr + p) as usize].set_int(v);
    }
    /// `eqtb[p]` has just been restored or retained.
    ///
    /// §312
    pub fn restore_trace(&mut self, mut p: i32, mut s: i32) {
        self.begin_diagnostic();
        self.print_char(123);
        self.print(s);
        self.print_char(32);
        self.show_eqtb(p);
        self.print_char(125);
        self.end_diagnostic(false);
    }
    /// Begin a new level of grouping.
    ///
    /// Procedure `new_save_level` is called when a group begins. The
    /// argument is a group identification code like ‘`hbox_group`’. After
    /// calling this routine, it is safe to put five more entries on `save_stack`.
    ///
    /// In some cases integer-valued items are placed onto the
    /// `save_stack` just below a `level_boundary` word, because this is a
    /// convenient place to keep information that is supposed to “pop up” just
    /// when the group has finished.
    /// For example, when ‘`\hbox to 100pt` `{...}`’ is being treated, the 100pt
    /// dimension is stored on `save_stack` just before `new_save_level` is
    /// called.
    ///
    /// We use the notation `saved(k)` to stand for an integer item that
    /// appears in location `save_ptr+k` of the save stack.
    ///
    /// §302
    pub fn new_save_level(&mut self, mut c: i32) {
        if self.save_ptr > self.max_save_stack {
            self.max_save_stack = self.save_ptr;
            if self.max_save_stack > SAVE_SIZE - 7 {
                self.overflow(612, SAVE_SIZE);
            }
        }
        if self.etex_ex() {
            self.set_saved(0, self.line);
            self.save_ptr += 1;
        }
        self.set_save_type(self.save_ptr, LEVEL_BOUNDARY);
        self.set_save_level(self.save_ptr, self.cur_group);
        self.set_save_index(self.save_ptr, self.cur_boundary);
        if self.cur_level == MAX_QUARTERWORD {
            self.overflow(613, 255);
        }
        self.cur_boundary = self.save_ptr;
        self.cur_group = c;
        if self.tracing_groups() > 0 {
            self.group_trace(false);
        }
        self.cur_level += 1;
        self.save_ptr += 1;
    }
    /// Gets ready to forget `w`.
    ///
    /// Just before an entry of `eqtb` is changed, the following procedure should
    /// be called to update the other data structures properly. It is important
    /// to keep in mind that reference counts in `mem` include references from
    /// within `save_stack`, so these counts must be handled carefully.
    ///
    /// §303
    pub fn eq_destroy(&mut self, mut w: MemoryWord) {
        let mut q: i32 = 0;
        match w.hh_b0() {
            CALL | LONG_CALL | OUTER_CALL | LONG_OUTER_CALL => {
                self.delete_token_ref(w.hh_rh());
            }
            GLUE_REF => {
                self.delete_glue_ref(w.hh_rh());
            }
            SHAPE_REF => {
                q = w.hh_rh();
                if q != 0 {
                    self.free_node(q, self.info(q) + self.info(q) + 1);
                }
            }
            BOX_REF => {
                self.flush_node_list(w.hh_rh());
            }
            TOKS_REGISTER | REGISTER => {
                if w.hh_rh() < MEM_BOT || w.hh_rh() > 19 {
                    self.delete_sa_ref(w.hh_rh());
                }
            }
            _ => {}
        };
    }
    /// Saves `eqtb[p]`.
    ///
    /// To save a value of `eqtb[p]` that was established at level `l`, we
    /// can use the following subroutine.
    ///
    /// §304
    pub fn eq_save(&mut self, mut p: i32, mut l: i32) {
        if self.save_ptr > self.max_save_stack {
            self.max_save_stack = self.save_ptr;
            if self.max_save_stack > SAVE_SIZE - 7 {
                self.overflow(612, SAVE_SIZE);
            }
        }
        if l == LEVEL_ZERO {
            self.set_save_type(self.save_ptr, RESTORE_ZERO);
        } else {
            self.save_stack[self.save_ptr as usize] = self.eqtb[(p - 1) as usize];
            self.save_ptr += 1;
            self.set_save_type(self.save_ptr, RESTORE_OLD_VALUE);
        };
        self.set_save_level(self.save_ptr, l);
        self.set_save_index(self.save_ptr, p);
        self.save_ptr += 1;
    }
    /// New data for `eqtb`.
    ///
    /// The procedure `eq_define` defines an `eqtb` entry having specified
    /// `eq_type` and `equiv` fields, and saves the former value if appropriate.
    /// This procedure is used only for entries in the first four regions of `eqtb`,
    /// i.e., only for entries that have `eq_type` and `equiv` fields.
    /// After calling this routine, it is safe to put four more entries on
    /// `save_stack`, provided that there was room for four more entries before
    /// the call, since `eq_save` makes the necessary test.
    ///
    /// §305
    pub fn eq_define(&mut self, mut p: i32, mut t: i32, mut e: i32) {
        if self.etex_ex() && self.eq_type(p) == t && self.equiv(p) == e {
            if self.tracing_assigns() > 0 {
                self.restore_trace(p, 614);
            }
            self.eq_destroy(self.eqtb[(p - 1) as usize]);
            return;
        }
        if self.tracing_assigns() > 0 {
            self.restore_trace(p, 615);
        }
        if self.eq_level(p) == self.cur_level {
            self.eq_destroy(self.eqtb[(p - 1) as usize]);
        } else if self.cur_level > LEVEL_ONE {
            self.eq_save(p, self.eq_level(p));
        }
        self.set_eq_level(p, self.cur_level);
        self.set_eq_type(p, t);
        self.set_equiv(p, e);
        if self.tracing_assigns() > 0 {
            self.restore_trace(p, 616);
        }
    }
    /// The counterpart of `eq_define` for the remaining (fullword) positions in
    /// `eqtb` is called `eq_word_define`. Since `xeq_level[p]>=level_one` for all
    /// `p`, a ‘`restore_zero`’ will never be used in this case.
    ///
    /// §306
    pub fn eq_word_define(&mut self, mut p: i32, mut w: i32) {
        if self.etex_ex() && self.eqtb[(p - 1) as usize].int() == w {
            if self.tracing_assigns() > 0 {
                self.restore_trace(p, 614);
            }
            return;
        }
        if self.tracing_assigns() > 0 {
            self.restore_trace(p, 615);
        }
        if self.xeq_level[(p - 629018) as usize] as i32 != self.cur_level {
            self.eq_save(p, self.xeq_level[(p - 629018) as usize] as i32);
            self.xeq_level[(p - 629018) as usize] = self.cur_level as u16;
        }
        self.eqtb[(p - 1) as usize].set_int(w);
        if self.tracing_assigns() > 0 {
            self.restore_trace(p, 616);
        }
    }
    /// Global `eq_define`.
    ///
    /// The `eq_define` and `eq_word_define` routines take care of local definitions.
    /// Global definitions are done in almost the same way, but there is no need
    /// to save old values, and the new value is associated with `level_one`.
    ///
    /// §307
    pub fn geq_define(&mut self, mut p: i32, mut t: i32, mut e: i32) {
        if self.tracing_assigns() > 0 {
            self.restore_trace(p, 617);
        }
        self.eq_destroy(self.eqtb[(p - 1) as usize]);
        self.set_eq_level(p, LEVEL_ONE);
        self.set_eq_type(p, t);
        self.set_equiv(p, e);
        if self.tracing_assigns() > 0 {
            self.restore_trace(p, 616);
        }
    }
    /// Global `eq_word_define`.
    ///
    /// §307
    pub fn geq_word_define(&mut self, mut p: i32, mut w: i32) {
        if self.tracing_assigns() > 0 {
            self.restore_trace(p, 617);
        }
        self.eqtb[(p - 1) as usize].set_int(w);
        self.xeq_level[(p - 629018) as usize] = LEVEL_ONE as u16;
        if self.tracing_assigns() > 0 {
            self.restore_trace(p, 616);
        }
    }
    /// Subroutine `save_for_after` puts a token on the stack for save-keeping.
    ///
    /// §308
    pub fn save_for_after(&mut self, mut t: i32) {
        if self.cur_level > LEVEL_ONE {
            if self.save_ptr > self.max_save_stack {
                self.max_save_stack = self.save_ptr;
                if self.max_save_stack > SAVE_SIZE - 7 {
                    self.overflow(612, SAVE_SIZE);
                }
            }
            self.set_save_type(self.save_ptr, INSERT_TOKEN);
            self.set_save_level(self.save_ptr, LEVEL_ZERO);
            self.set_save_index(self.save_ptr, t);
            self.save_ptr += 1;
        }
    }
    /// Pops the top level off the save stack.
    ///
    /// The `unsave` routine goes the other way, taking items off of `save_stack`.
    /// This routine takes care of restoration when a level ends; everything
    /// belonging to the topmost group is cleared off of the save stack.
    ///
    /// §309
    pub fn unsave(&mut self) {
        let mut p: i32 = 0;
        let mut l: i32 = 0;
        let mut t: i32 = 0;
        let mut a: bool = false;
        a = false;
        if self.cur_level > LEVEL_ONE {
            self.cur_level -= 1;
            'l30: loop {
                self.save_ptr -= 1;
                if self.save_type(self.save_ptr) == LEVEL_BOUNDARY {
                    break 'l30;
                }
                p = self.save_index(self.save_ptr);
                if self.save_type(self.save_ptr) == INSERT_TOKEN {
                    t = self.cur_tok;
                    self.cur_tok = p;
                    if a {
                        p = self.get_avail();
                        self.set_info(p, self.cur_tok);
                        self.set_link(p, self.loc());
                        self.set_loc(p);
                        self.set_start(p);
                        if self.cur_tok < RIGHT_BRACE_LIMIT {
                            if self.cur_tok < LEFT_BRACE_LIMIT {
                                self.align_state -= 1;
                            } else {
                                self.align_state += 1;
                            };
                        }
                    } else {
                        self.back_input();
                        a = self.etex_ex();
                    };
                    self.cur_tok = t;
                } else if self.save_type(self.save_ptr) == RESTORE_SA {
                    self.sa_restore();
                    self.sa_chain = p;
                    self.sa_level = self.save_level(self.save_ptr);
                } else {
                    if self.save_type(self.save_ptr) == RESTORE_OLD_VALUE {
                        l = self.save_level(self.save_ptr);
                        self.save_ptr -= 1;
                    } else {
                        self.save_stack[self.save_ptr as usize] = self.eqtb[626626];
                    };
                    if p < INT_BASE {
                        if self.eq_level(p) == LEVEL_ONE {
                            self.eq_destroy(self.save_stack[self.save_ptr as usize]);
                            if self.tracing_restores() > 0 {
                                self.restore_trace(p, 619);
                            }
                        } else {
                            self.eq_destroy(self.eqtb[(p - 1) as usize]);
                            self.eqtb[(p - 1) as usize] = self
                                .save_stack[self.save_ptr as usize];
                            if self.tracing_restores() > 0 {
                                self.restore_trace(p, 620);
                            }
                        };
                    } else if self.xeq_level[(p - 629018) as usize] as i32
                        != LEVEL_ONE
                    {
                        self.eqtb[(p - 1) as usize] = self
                            .save_stack[self.save_ptr as usize];
                        self.xeq_level[(p - 629018) as usize] = l as u16;
                        if self.tracing_restores() > 0 {
                            self.restore_trace(p, 620);
                        }
                    } else if self.tracing_restores() > 0 {
                        self.restore_trace(p, 619);
                    }
                };
            };
            if self.tracing_groups() > 0 {
                self.group_trace(true);
            }
            if self.grp_stack[self.in_open as usize] == self.cur_boundary {
                self.group_warning();
            }
            self.cur_group = self.save_level(self.save_ptr);
            self.cur_boundary = self.save_index(self.save_ptr);
            if self.etex_ex() {
                self.save_ptr -= 1;
            }
        } else {
            self.confusion(618);
        };
    }
    /// The `prepare_mag` subroutine is called whenever TeX wants to use `mag`
    /// for magnification.
    ///
    /// §316
    pub fn prepare_mag(&mut self) {
        if self.mag_set > 0 && self.mag() != self.mag_set {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(622);
            self.print_int(self.mag());
            self.print(623);
            self.print_nl(624);
            self.help_ptr = 2;
            self.help_line[1] = 625;
            self.help_line[0] = 626;
            self.int_error(self.mag_set);
            self.geq_word_define(629035, self.mag_set);
        }
        if self.mag() <= 0 || self.mag() > 32768 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(627);
            self.help_ptr = 1;
            self.help_line[0] = 628;
            self.int_error(self.mag());
            self.geq_word_define(629035, 1000);
        }
        self.mag_set = self.mag();
    }
}
