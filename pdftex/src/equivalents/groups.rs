//! Groups, and what is restored when one ends.
//!
//! Methods of [`Tex`]:
//!
//! - [`restore_trace`](crate::Tex::restore_trace): `eqtb[p]` has just been restored or retained.
//! - [`new_save_level`](crate::Tex::new_save_level): Begin a new level of grouping.
//! - [`eq_define`](crate::Tex::eq_define): New data for `eqtb`.
//! - [`eq_word_define`](crate::Tex::eq_word_define): The counterpart of `eq_define` for the remaining (fullword) positions in `eqtb` is called `eq_word_define`.
//! - [`geq_define`](crate::Tex::geq_define): Global `eq_define`.
//! - [`geq_word_define`](crate::Tex::geq_word_define): Global `eq_word_define`.
//! - [`unsave`](crate::Tex::unsave): Pops the top level off the save stack.
//! - [`prepare_mag`](crate::Tex::prepare_mag): The `prepare_mag` subroutine is called whenever TeX wants to use `mag` for magnification.
//!
//! # Saving and restoring equivalents
//!
//! Part 19 of the book, §296 to §316.
//!
//! ## §296
//!
//! The nested structure provided by ‘`{…}`’ groups
//! in TeX means that [`eqtb`] entries valid in outer groups should be saved
//! and restored later if they are overridden inside the braces. When a new [`eqtb`]
//! value is being assigned, the program therefore checks to see if the previous
//! entry belongs to an outer level. In such a case, the old value is placed
//! on the [`save_stack`] just before the new value enters [`eqtb`]. At the
//! end of a grouping level, i.e., when the right brace is sensed, the
//! [`save_stack`] is used to restore the outer values, and the inner ones are
//! destroyed.
//!
//! Entries on the [`save_stack`] are of type `memory_word`. The top item on
//! this stack is `save_stack[p]`, where `p=save_ptr-1`; it contains three
//! fields called [`save_type`], [`save_level`], and [`save_index`], and it is
//! interpreted in one of five ways:
//!
//! - 1\) If `save_type(p)=restore_old_value`, then
//! [`save_index(p)`] is a location in [`eqtb`] whose current value should
//! be destroyed at the end of the current group and replaced by `save_stack[p-1]`.
//! Furthermore if `save_index(p)>=int_base`, then [`save_level(p)`]
//! should replace the corresponding entry in [`xeq_level`].
//!
//! - 2\) If `save_type(p)=restore_zero`, then [`save_index(p)`]
//! is a location in [`eqtb`] whose current value should be destroyed at the end
//! of the current group, when it should be
//! replaced by the value of `eqtb[undefined_control_sequence]`.
//!
//! - 3\) If `save_type(p)=insert_token`, then [`save_index(p)`]
//! is a token that should be inserted into TeX’s input when the current
//! group ends.
//!
//! - 4\) If `save_type(p)=level_boundary`, then [`save_level(p)`]
//! is a code explaining what kind of group we were previously in, and
//! [`save_index(p)`] points to the level boundary word at the bottom of
//! the entries for that group.
//! Furthermore, in extended e-TeX mode, `save_stack[p-1]` contains the
//! source line number at which the current level of grouping was entered.
//!
//! - 5\) If `save_type(p)=restore_sa`, then [`sa_chain`] points to a
//! chain of sparse array entries to be restored at the end of the current
//! group. Furthermore [`save_index(p)`] and [`save_level(p)`] should replace
//! the values of [`sa_chain`] and [`sa_level`] respectively.
//!
//! ## §297
//!
//! ~~~text
//! Here are the group codes that are used to discriminate between different
//! kinds of groups. They allow \TeX\ to decide what special actions, if any,
//! should be performed when a group ends.
//! \def\grp{\.{\char'173...\char'175}}
//! ~~~
//!
//! Some groups are not supposed to be ended by right braces. For example,
//! the ‘`$`’ that begins a math formula causes a [`math_shift_group`] to
//! be started, and this should be terminated by a matching ‘`$`’. Similarly,
//! a group that starts with `\left` should end with `\right`, and
//! one that starts with `\begingroup` should end with `\endgroup`.
//!
//! ## §298
//!
//! The global variable [`cur_group`] keeps track of what sort of group we are
//! currently in. Another global variable, [`cur_boundary`], points to the
//! topmost [`level_boundary`] word.  And [`cur_level`] is the current depth of
//! nesting. The routines are designed to preserve the condition that no entry
//! in the [`save_stack`] or in [`eqtb`] ever has a level greater than [`cur_level`].
//!
//! ## §300
//!
//! At this time it might be a good idea for the reader to review the introduction
//! to [`eqtb`] that was given above just before the long lists of parameter names.
//! Recall that the “outer level” of the program is [`level_one`], since
//! undefined control sequences are assumed to be “defined” at [`level_zero`].
//!
//! ## §301
//!
//! The following macro is used to test if there is room for up to seven more
//! entries on [`save_stack`]. By making a conservative test like this, we can
//! get by with testing for overflow in only a few places.
//!
//! ## §311
//!
//! A global definition, which sets the level to [`level_one`],
//! will not be undone by [`unsave`]. If at least one global definition of
//! `eqtb[p]` has been carried out within the group that just ended, the
//! last such definition will therefore survive.
//!
//! ## §313
//!
//! When looking for possible pointers to a memory location, it is helpful
//! to look for references from [`eqtb`] that might be waiting on the
//! save stack. Of course, we might find spurious pointers too; but this
//! routine is merely an aid when debugging, and at such times we are
//! grateful for any scraps of information, even if they prove to be irrelevant.
//!
//! ## §314
//!
//! Most of the parameters kept in [`eqtb`] can be changed freely, but there’s
//! an exception:  The magnification should not be used with two different
//! values during any TeX job, since a single magnification is applied to an
//! entire run. The global variable [`mag_set`] is set to the current magnification
//! whenever it becomes necessary to “freeze” it at a particular value.
//!
//! [`cur_boundary`]: field@crate::equivalents::groups::Groups::cur_boundary
//! [`cur_group`]: field@crate::equivalents::groups::Groups::cur_group
//! [`cur_level`]: field@crate::equivalents::groups::Groups::cur_level
//! [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
//! [`level_boundary`]: crate::equivalents::groups::LEVEL_BOUNDARY
//! [`level_one`]: crate::equivalents::LEVEL_ONE
//! [`level_zero`]: crate::equivalents::LEVEL_ZERO
//! [`mag_set`]: field@crate::equivalents::Equivalents::mag_set
//! [`math_shift_group`]: crate::equivalents::groups::MATH_SHIFT_GROUP
//! [`sa_chain`]: field@crate::etex::Etex::sa_chain
//! [`sa_level`]: field@crate::etex::Etex::sa_level
//! [`save_index`]: crate::equivalents::groups::Groups::save_index
//! [`save_index(p)`]: crate::equivalents::groups::Groups::save_index
//! [`save_level`]: crate::equivalents::groups::Groups::save_level
//! [`save_level(p)`]: crate::equivalents::groups::Groups::save_level
//! [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
//! [`save_type`]: crate::equivalents::groups::Groups::save_type
//! [`unsave`]: crate::Tex::unsave
//! [`xeq_level`]: field@crate::equivalents::Equivalents::xeq_level

use crate::Tex;
use crate::config::{MEM_BOT, SAVE_SIZE};
use crate::strings::StrNumber;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::word::{MAX_QUARTERWORD, MemoryWord};
use crate::memory::tokens::{LEFT_BRACE_LIMIT, RIGHT_BRACE_LIMIT};
use crate::commands::{
    BOX_REF, CALL, CurCmd, GLUE_REF, LONG_CALL, LONG_OUTER_CALL, OUTER_CALL, REGISTER, SHAPE_REF,
    TOKS_REGISTER,
};
use crate::equivalents::{Equivalents, INT_BASE, LEVEL_ONE, LEVEL_ZERO};
use crate::etex::Etex;
use pascal_rt::{boxed, code};

/// Code for ‘`\hbox` `{...}`’ in vertical mode.
///
/// §297
pub const ADJUSTED_HBOX_GROUP: GroupCode = GroupCode(3);

/// Code for ‘`\halign` `{...}`’, ‘`\valign` `{...}`’.
///
/// §297
pub const ALIGN_GROUP: GroupCode = GroupCode(6);

/// Group code for the outside world.
///
/// §297
pub const BOTTOM_LEVEL: GroupCode = GroupCode(0);

/// Code for ‘`\discretionary` `{...}` `{...}` `{...}`’.
///
/// §297
pub const DISC_GROUP: GroupCode = GroupCode(10);

/// Code for ‘`\hbox` `{...}`’.
///
/// §297
pub const HBOX_GROUP: GroupCode = GroupCode(2);

/// Code for ‘`\insert` `{...}`’, ‘`\vadjust` `{...}`’.
///
/// §297
pub const INSERT_GROUP: GroupCode = GroupCode(11);

/// [`save_type`] when a token is being saved for later use.
///
/// §296
///
/// [`save_type`]: crate::equivalents::groups::Groups::save_type
pub const INSERT_TOKEN: SaveType = SaveType(2);

/// [`save_type`] corresponding to beginning of group.
///
/// §296
///
/// [`save_type`]: crate::equivalents::groups::Groups::save_type
pub const LEVEL_BOUNDARY: SaveType = SaveType(3);

/// Code for ‘`\mathchoice` `{...}` `{...}` `{...}` `{...}`’.
///
/// §297
pub const MATH_CHOICE_GROUP: GroupCode = GroupCode(13);

/// Code for, e.g., ‘`^` `{...}`’.
///
/// §297
pub const MATH_GROUP: GroupCode = GroupCode(9);

/// Code for ‘`\left...\right`’.
///
/// §297
pub const MATH_LEFT_GROUP: GroupCode = GroupCode(16);

/// Code for ‘`$...$`’.
///
/// §297
pub const MATH_SHIFT_GROUP: GroupCode = GroupCode(15);

/// Code for ‘`\noalign` `{...}`’.
///
/// §297
pub const NO_ALIGN_GROUP: GroupCode = GroupCode(7);

/// Code for output routine.
///
/// §297
pub const OUTPUT_GROUP: GroupCode = GroupCode(8);

/// [`save_type`] when a value should be restored later.
///
/// §296
///
/// [`save_type`]: crate::equivalents::groups::Groups::save_type
pub const RESTORE_OLD_VALUE: SaveType = SaveType(0);

/// [`save_type`] when sparse array entries should be restored.
///
/// §296
///
/// [`save_type`]: crate::equivalents::groups::Groups::save_type
pub const RESTORE_SA: SaveType = SaveType(4);

/// [`save_type`] when an undefined entry should be restored.
///
/// §296
///
/// [`save_type`]: crate::equivalents::groups::Groups::save_type
pub const RESTORE_ZERO: SaveType = SaveType(1);

/// Code for ‘`\begingroup...\endgroup`’.
///
/// §297
pub const SEMI_SIMPLE_GROUP: GroupCode = GroupCode(14);

/// Group code for local structure only.
///
/// §297
pub const SIMPLE_GROUP: GroupCode = GroupCode(1);

/// Code for ‘`\vbox` `{...}`’.
///
/// §297
pub const VBOX_GROUP: GroupCode = GroupCode(4);

/// Code for ‘`\vcenter` `{...}`’.
///
/// §297
pub const VCENTER_GROUP: GroupCode = GroupCode(12);

/// Code for ‘`\vtop` `{...}`’.
///
/// §297
pub const VTOP_GROUP: GroupCode = GroupCode(5);

/// `save_level` for a level boundary.
///
/// §297
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GroupCode(pub i32);

code!(GroupCode);

/// Classifies a `save_stack` entry.
///
/// §296
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SaveType(pub i32);

code!(SaveType);

/// Groups, and what is restored when one ends.
pub struct Groups {
    /// §299
    pub save_stack: Box<[MemoryWord]>,
    /// First unused entry on [`save_stack`].
    ///
    /// §299
    ///
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    pub save_ptr: i32,
    /// Maximum usage of save stack.
    ///
    /// §299
    pub max_save_stack: i32,
    /// Current nesting level for groups.
    ///
    /// §299
    pub cur_level: i32,
    /// Current group type.
    ///
    /// §299
    pub cur_group: GroupCode,
    /// Where the current level begins.
    ///
    /// §299
    pub cur_boundary: i32,
}

impl Default for Groups {
    fn default() -> Self {
        Groups {
            save_stack: boxed(200001),
            save_ptr: 0,
            max_save_stack: 0,
            cur_level: 0,
            cur_group: GroupCode(0),
            cur_boundary: 0,
        }
    }
}

impl Etex {
    /// Gets ready to forget `w`.
    ///
    /// Just before an entry of [`eqtb`] is changed, the following procedure should
    /// be called to update the other data structures properly. It is important
    /// to keep in mind that reference counts in [`mem`] include references from
    /// within [`save_stack`], so these counts must be handled carefully.
    ///
    /// §303
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`mem`]: field@crate::memory::Memory::mem
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    pub fn eq_destroy(
        &mut self,
        mut w: MemoryWord,
        memory: &mut Memory,
    ) -> Result<(), Exit> {
        let mut q: Pointer = Pointer(0);
        match CurCmd(w.hh_b0()) {
            CALL | LONG_CALL | OUTER_CALL | LONG_OUTER_CALL => {
                memory.delete_token_ref(Pointer(w.hh_rh()));
            }
            GLUE_REF => {
                memory.delete_glue_ref(Pointer(w.hh_rh()));
            }
            SHAPE_REF => {
                q = Pointer(w.hh_rh());
                if q != 0 {
                    memory.free_node(q, memory.info(q) + memory.info(q) + 1);
                }
            }
            BOX_REF => {
                memory.flush_node_list(Pointer(w.hh_rh()))?;
            }
            TOKS_REGISTER | REGISTER => {
                if w.hh_rh() < MEM_BOT || w.hh_rh() > 19 {
                    self.delete_sa_ref(Pointer(w.hh_rh()), memory);
                }
            }
            _ => {}
        };
        Ok(())
    }
}

impl Groups {
    /// Classifies a [`save_stack`] entry.
    ///
    /// §296
    ///
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    pub fn save_type(&self, p: i32) -> SaveType {
        SaveType(self.save_stack[p as usize].hh_b0())
    }

    /// Classifies a [`save_stack`] entry.
    ///
    /// §296
    ///
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    pub fn set_save_type(&mut self, p: i32, v: SaveType) {
        self.save_stack[p as usize].set_hh_b0(v.0);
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

    /// [`eqtb`] location or token or [`save_stack`] location.
    ///
    /// §296
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    pub fn save_index(&self, p: i32) -> i32 {
        self.save_stack[p as usize].hh_rh()
    }

    /// [`eqtb`] location or token or [`save_stack`] location.
    ///
    /// §296
    ///
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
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

    /// Saves `eqtb[p]`.
    ///
    /// To save a value of `eqtb[p]` that was established at level `l`, we
    /// can use the following subroutine.
    ///
    /// §304
    pub fn eq_save(
        &mut self,
        mut p: Pointer,
        mut l: i32,
        equivalents: &mut Equivalents,
    ) -> Result<(), Exit> {
        if self.save_ptr > self.max_save_stack {
            self.max_save_stack = self.save_ptr;
            if self.max_save_stack > SAVE_SIZE - 7 {
                return Err(Exit::Overflow(StrNumber(612), SAVE_SIZE));
            }
        }
        if l == LEVEL_ZERO {
            self.set_save_type(self.save_ptr, RESTORE_ZERO);
        } else {
            self.save_stack[self.save_ptr as usize] = equivalents
                .eqtb[(p.0 - 1) as usize];
            self.save_ptr += 1;
            self.set_save_type(self.save_ptr, RESTORE_OLD_VALUE);
        };
        self.set_save_level(self.save_ptr, l);
        self.set_save_index(self.save_ptr, p.0);
        self.save_ptr += 1;
        Ok(())
    }

    /// Subroutine `save_for_after` puts a token on the stack for save-keeping.
    ///
    /// §308
    pub fn save_for_after(&mut self, mut t: i32) -> Result<(), Exit> {
        if self.cur_level > LEVEL_ONE {
            if self.save_ptr > self.max_save_stack {
                self.max_save_stack = self.save_ptr;
                if self.max_save_stack > SAVE_SIZE - 7 {
                    return Err(Exit::Overflow(StrNumber(612), SAVE_SIZE));
                }
            }
            self.set_save_type(self.save_ptr, INSERT_TOKEN);
            self.set_save_level(self.save_ptr, LEVEL_ZERO);
            self.set_save_index(self.save_ptr, t);
            self.save_ptr += 1;
        }
        Ok(())
    }
}

/// # Groups, and what is restored when one ends
///
/// See [`equivalents::groups`](crate::equivalents::groups).
impl Tex {
    /// `eqtb[p]` has just been restored or retained.
    ///
    /// §312
    pub fn restore_trace(
        &mut self,
        mut p: Pointer,
        mut s: StrNumber,
    ) -> Result<(), Exit> {
        self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
        self.printer.print_char(123, &mut self.equivalents, &mut self.strings);
        self.printer.print(s.0, &mut self.equivalents, &mut self.strings);
        self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
        self.show_eqtb(p)?;
        self.printer.print_char(125, &mut self.equivalents, &mut self.strings);
        self.equivalents.end_diagnostic(false, &mut self.printer, &mut self.strings);
        Ok(())
    }

    /// Begin a new level of grouping.
    ///
    /// Procedure `new_save_level` is called when a group begins. The
    /// argument is a group identification code like ‘[`hbox_group`]’. After
    /// calling this routine, it is safe to put five more entries on [`save_stack`].
    ///
    /// In some cases integer-valued items are placed onto the
    /// [`save_stack`] just below a [`level_boundary`] word, because this is a
    /// convenient place to keep information that is supposed to “pop up” just
    /// when the group has finished.
    /// For example, when ‘`\hbox to 100pt` `{...}`’ is being treated, the 100pt
    /// dimension is stored on [`save_stack`] just before `new_save_level` is
    /// called.
    ///
    /// We use the notation [`saved(k)`] to stand for an integer item that
    /// appears in location `save_ptr+k` of the save stack.
    ///
    /// §302
    ///
    /// [`hbox_group`]: crate::equivalents::groups::HBOX_GROUP
    /// [`level_boundary`]: crate::equivalents::groups::LEVEL_BOUNDARY
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    /// [`saved(k)`]: crate::equivalents::groups::Groups::saved
    pub fn new_save_level(&mut self, mut c: GroupCode) -> Result<(), Exit> {
        if self.groups.save_ptr > self.groups.max_save_stack {
            self.groups.max_save_stack = self.groups.save_ptr;
            if self.groups.max_save_stack > SAVE_SIZE - 7 {
                return Err(Exit::Overflow(StrNumber(612), SAVE_SIZE));
            }
        }
        if self.etex.etex_ex() {
            self.groups.set_saved(0, self.input.line);
            self.groups.save_ptr += 1;
        }
        self.groups.set_save_type(self.groups.save_ptr, LEVEL_BOUNDARY);
        self.groups.set_save_level(self.groups.save_ptr, self.groups.cur_group.0);
        self.groups.set_save_index(self.groups.save_ptr, self.groups.cur_boundary);
        if self.groups.cur_level == MAX_QUARTERWORD {
            return Err(Exit::Overflow(StrNumber(613), 255));
        }
        self.groups.cur_boundary = self.groups.save_ptr;
        self.groups.cur_group = c;
        if self.equivalents.tracing_groups() > 0 {
            self.group_trace(false);
        }
        self.groups.cur_level += 1;
        self.groups.save_ptr += 1;
        Ok(())
    }

    /// New data for [`eqtb`].
    ///
    /// The procedure `eq_define` defines an [`eqtb`] entry having specified
    /// [`eq_type`] and [`equiv`] fields, and saves the former value if appropriate.
    /// This procedure is used only for entries in the first four regions of [`eqtb`],
    /// i.e., only for entries that have [`eq_type`] and [`equiv`] fields.
    /// After calling this routine, it is safe to put four more entries on
    /// [`save_stack`], provided that there was room for four more entries before
    /// the call, since [`eq_save`] makes the necessary test.
    ///
    /// §305
    ///
    /// [`eq_save`]: crate::equivalents::groups::Groups::eq_save
    /// [`eq_type`]: crate::equivalents::Equivalents::eq_type
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`equiv`]: crate::equivalents::Equivalents::equiv
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    pub fn eq_define(
        &mut self,
        mut p: Pointer,
        mut t: CurCmd,
        mut e: i32,
    ) -> Result<(), Exit> {
        if self.etex.etex_ex() && self.equivalents.eq_type(p.0) == t
            && self.equivalents.equiv(p.0) == e
        {
            if self.equivalents.tracing_assigns() > 0 {
                self.restore_trace(p, StrNumber(614))?;
            }
            self.etex
                .eq_destroy(
                    self.equivalents.eqtb[(p.0 - 1) as usize],
                    &mut self.memory,
                )?;
            return Ok(());
        }
        if self.equivalents.tracing_assigns() > 0 {
            self.restore_trace(p, StrNumber(615))?;
        }
        if self.equivalents.eq_level(p.0) == self.groups.cur_level {
            self.etex
                .eq_destroy(
                    self.equivalents.eqtb[(p.0 - 1) as usize],
                    &mut self.memory,
                )?;
        } else if self.groups.cur_level > LEVEL_ONE {
            self.groups
                .eq_save(p, self.equivalents.eq_level(p.0), &mut self.equivalents)?;
        }
        self.equivalents.set_eq_level(p.0, self.groups.cur_level);
        self.equivalents.set_eq_type(p.0, t);
        self.equivalents.set_equiv(p.0, e);
        if self.equivalents.tracing_assigns() > 0 {
            self.restore_trace(p, StrNumber(616))?;
        }
        Ok(())
    }

    /// The counterpart of [`eq_define`] for the remaining (fullword) positions in
    /// [`eqtb`] is called `eq_word_define`. Since `xeq_level[p]>=level_one` for all
    /// `p`, a ‘[`restore_zero`]’ will never be used in this case.
    ///
    /// §306
    ///
    /// [`eq_define`]: crate::Tex::eq_define
    /// [`eqtb`]: field@crate::equivalents::Equivalents::eqtb
    /// [`restore_zero`]: crate::equivalents::groups::RESTORE_ZERO
    pub fn eq_word_define(&mut self, mut p: Pointer, mut w: i32) -> Result<(), Exit> {
        if self.etex.etex_ex() && self.equivalents.eqtb[(p.0 - 1) as usize].int() == w {
            if self.equivalents.tracing_assigns() > 0 {
                self.restore_trace(p, StrNumber(614))?;
            }
            return Ok(());
        }
        if self.equivalents.tracing_assigns() > 0 {
            self.restore_trace(p, StrNumber(615))?;
        }
        if self.equivalents.xeq_level[(p.0 - 629018) as usize] as i32
            != self.groups.cur_level
        {
            self.groups
                .eq_save(
                    p,
                    self.equivalents.xeq_level[(p.0 - 629018) as usize] as i32,
                    &mut self.equivalents,
                )?;
            self.equivalents.xeq_level[(p.0 - 629018) as usize] = self.groups.cur_level
                as u16;
        }
        self.equivalents.eqtb[(p.0 - 1) as usize].set_int(w);
        if self.equivalents.tracing_assigns() > 0 {
            self.restore_trace(p, StrNumber(616))?;
        }
        Ok(())
    }

    /// Global [`eq_define`].
    ///
    /// The [`eq_define`] and [`eq_word_define`] routines take care of local definitions.
    /// Global definitions are done in almost the same way, but there is no need
    /// to save old values, and the new value is associated with [`level_one`].
    ///
    /// §307
    ///
    /// [`eq_define`]: crate::Tex::eq_define
    /// [`eq_word_define`]: crate::Tex::eq_word_define
    /// [`level_one`]: crate::equivalents::LEVEL_ONE
    pub fn geq_define(
        &mut self,
        mut p: Pointer,
        mut t: CurCmd,
        mut e: i32,
    ) -> Result<(), Exit> {
        if self.equivalents.tracing_assigns() > 0 {
            self.restore_trace(p, StrNumber(617))?;
        }
        self.etex
            .eq_destroy(self.equivalents.eqtb[(p.0 - 1) as usize], &mut self.memory)?;
        self.equivalents.set_eq_level(p.0, LEVEL_ONE);
        self.equivalents.set_eq_type(p.0, t);
        self.equivalents.set_equiv(p.0, e);
        if self.equivalents.tracing_assigns() > 0 {
            self.restore_trace(p, StrNumber(616))?;
        }
        Ok(())
    }

    /// Global [`eq_word_define`].
    ///
    /// §307
    ///
    /// [`eq_word_define`]: crate::Tex::eq_word_define
    pub fn geq_word_define(&mut self, mut p: Pointer, mut w: i32) -> Result<(), Exit> {
        if self.equivalents.tracing_assigns() > 0 {
            self.restore_trace(p, StrNumber(617))?;
        }
        self.equivalents.eqtb[(p.0 - 1) as usize].set_int(w);
        self.equivalents.xeq_level[(p.0 - 629018) as usize] = LEVEL_ONE as u16;
        if self.equivalents.tracing_assigns() > 0 {
            self.restore_trace(p, StrNumber(616))?;
        }
        Ok(())
    }

    /// Pops the top level off the save stack.
    ///
    /// The `unsave` routine goes the other way, taking items off of [`save_stack`].
    /// This routine takes care of restoration when a level ends; everything
    /// belonging to the topmost group is cleared off of the save stack.
    ///
    /// §309
    ///
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    pub fn unsave(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut l: i32 = 0;
        let mut t: i32 = 0;
        let mut a: bool = false;
        a = false;
        if self.groups.cur_level > LEVEL_ONE {
            self.groups.cur_level -= 1;
            'l30: loop {
                self.groups.save_ptr -= 1;
                if self.groups.save_type(self.groups.save_ptr) == LEVEL_BOUNDARY {
                    break 'l30;
                }
                p = Pointer(self.groups.save_index(self.groups.save_ptr));
                if self.groups.save_type(self.groups.save_ptr) == INSERT_TOKEN {
                    t = self.input.cur_tok;
                    self.input.cur_tok = p.0;
                    if a {
                        p = self.get_avail()?;
                        self.memory.set_info(p, self.input.cur_tok);
                        self.memory.set_link(p, Pointer(self.input.loc()));
                        self.input.set_loc(p.0);
                        self.input.set_start(p.0);
                        if self.input.cur_tok < RIGHT_BRACE_LIMIT {
                            if self.input.cur_tok < LEFT_BRACE_LIMIT {
                                self.input.align_state -= 1;
                            } else {
                                self.input.align_state += 1;
                            };
                        }
                    } else {
                        self.back_input()?;
                        a = self.etex.etex_ex();
                    };
                    self.input.cur_tok = t;
                } else if self.groups.save_type(self.groups.save_ptr) == RESTORE_SA {
                    self.sa_restore()?;
                    self.etex.sa_chain = p;
                    self.etex.sa_level = self.groups.save_level(self.groups.save_ptr);
                } else {
                    if self.groups.save_type(self.groups.save_ptr) == RESTORE_OLD_VALUE {
                        l = self.groups.save_level(self.groups.save_ptr);
                        self.groups.save_ptr -= 1;
                    } else {
                        self.groups.save_stack[self.groups.save_ptr as usize] = self
                            .equivalents
                            .eqtb[626626];
                    };
                    if p < INT_BASE {
                        if self.equivalents.eq_level(p.0) == LEVEL_ONE {
                            self.etex
                                .eq_destroy(
                                    self.groups.save_stack[self.groups.save_ptr as usize],
                                    &mut self.memory,
                                )?;
                            if self.equivalents.tracing_restores() > 0 {
                                self.restore_trace(p, StrNumber(619))?;
                            }
                        } else {
                            self.etex
                                .eq_destroy(
                                    self.equivalents.eqtb[(p.0 - 1) as usize],
                                    &mut self.memory,
                                )?;
                            self.equivalents.eqtb[(p.0 - 1) as usize] = self
                                .groups
                                .save_stack[self.groups.save_ptr as usize];
                            if self.equivalents.tracing_restores() > 0 {
                                self.restore_trace(p, StrNumber(620))?;
                            }
                        };
                    } else if self.equivalents.xeq_level[(p.0 - 629018) as usize] as i32
                        != LEVEL_ONE
                    {
                        self.equivalents.eqtb[(p.0 - 1) as usize] = self
                            .groups
                            .save_stack[self.groups.save_ptr as usize];
                        self.equivalents.xeq_level[(p.0 - 629018) as usize] = l as u16;
                        if self.equivalents.tracing_restores() > 0 {
                            self.restore_trace(p, StrNumber(620))?;
                        }
                    } else if self.equivalents.tracing_restores() > 0 {
                        self.restore_trace(p, StrNumber(619))?;
                    }
                };
            };
            if self.equivalents.tracing_groups() > 0 {
                self.group_trace(true);
            }
            if self.etex.grp_stack[self.input.in_open as usize]
                == self.groups.cur_boundary
            {
                self.group_warning();
            }
            self.groups.cur_group = GroupCode(
                self.groups.save_level(self.groups.save_ptr),
            );
            self.groups.cur_boundary = self.groups.save_index(self.groups.save_ptr);
            if self.etex.etex_ex() {
                self.groups.save_ptr -= 1;
            }
        } else {
            return Err(Exit::Confusion(StrNumber(618)));
        };
        Ok(())
    }

    /// The `prepare_mag` subroutine is called whenever TeX wants to use [`mag`]
    /// for magnification.
    ///
    /// §316
    ///
    /// [`mag`]: crate::equivalents::Equivalents::mag
    pub fn prepare_mag(&mut self) -> Result<(), Exit> {
        if self.equivalents.mag_set > 0
            && self.equivalents.mag() != self.equivalents.mag_set
        {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(622, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.equivalents.mag(),
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(623, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_nl(StrNumber(624), &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(625);
            self.errors.help_line[0] = StrNumber(626);
            self.int_error(self.equivalents.mag_set)?;
            self.geq_word_define(Pointer(629035), self.equivalents.mag_set)?;
        }
        if self.equivalents.mag() <= 0 || self.equivalents.mag() > 32768 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(627, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = StrNumber(628);
            self.int_error(self.equivalents.mag())?;
            self.geq_word_define(Pointer(629035), 1000)?;
        }
        self.equivalents.mag_set = self.equivalents.mag();
        Ok(())
    }
}
