//! Building boxes and lists.
//!
//! Methods of [`Tex`]:
//!
//! - [`append_glue`](crate::Tex::append_glue): All the work relating to glue creation has been relegated to the following subroutine.
//! - [`append_kern`](crate::Tex::append_kern)
//! - [`off_save`](crate::Tex::off_save): We have to deal with errors in which braces and such things are not properly nested.
//! - [`extra_right_brace`](crate::Tex::extra_right_brace)
//! - [`normal_paragraph`](crate::Tex::normal_paragraph): Here is where we clear the parameters that are supposed to revert to their default values after every paragraph and when internal vertical mode is entered.
//! - [`box_end`](crate::Tex::box_end): The `box_end` procedure does the right thing with `cur_box`, if `box_context` represents the context as explained above.
//! - [`begin_box`](crate::Tex::begin_box): Now that we can see what eventually happens to boxes, we can consider the first steps in their creation.
//! - [`scan_box`](crate::Tex::scan_box): The next input should specify a box or perhaps a rule.
//! - [`package`](crate::Tex::package)
//! - [`new_graf`](crate::Tex::new_graf)
//! - [`indent_in_hmode`](crate::Tex::indent_in_hmode)
//! - [`head_for_vmode`](crate::Tex::head_for_vmode)
//! - [`end_graf`](crate::Tex::end_graf)
//! - [`begin_insert_or_adjust`](crate::Tex::begin_insert_or_adjust)
//! - [`make_mark`](crate::Tex::make_mark)
//! - [`append_penalty`](crate::Tex::append_penalty)
//! - [`delete_last`](crate::Tex::delete_last): When `delete_last` is called, `cur_chr` is the `type` of node that will be deleted, if present.
//! - [`unpackage`](crate::Tex::unpackage)
//! - [`append_italic_correction`](crate::Tex::append_italic_correction)
//! - [`append_discretionary`](crate::Tex::append_discretionary): The space factor does not change when we append a discretionary node, but it starts out as 1000 in the subsidiary lists.
//! - [`build_discretionary`](crate::Tex::build_discretionary)
//! - [`make_accent`](crate::Tex::make_accent): The positioning of accents is straightforward but tedious.
//! - [`align_error`](crate::Tex::align_error)
//! - [`no_align_error`](crate::Tex::no_align_error): The help messages here contain a little white lie, since `\noalign` and `\omit` are allowed also after ‘`\noalign{...}`’.
//! - [`omit_error`](crate::Tex::omit_error)
//! - [`do_endv`](crate::Tex::do_endv): An `align_group` code is supposed to remain on the `save_stack` during an entire alignment, until `fin_align` removes it.
//! - [`cs_error`](crate::Tex::cs_error)
//! - [`handle_right_brace`](crate::Tex::handle_right_brace)
//!
//! # Building boxes and lists
//!
//! Part 47 of the book, §1240 to §1320.
//!
//! ## §1240
//!
//! The most important parts of [`main_control`] are concerned with TeX’s
//! chief mission of box-making. We need to control the activities that put
//! entries on vlists and hlists, as well as the activities that convert
//! those lists into boxes. All of the necessary machinery has already been
//! developed; it remains for us to “push the buttons” at the right times.
//!
//! ## §1241
//!
//! As an introduction to these routines, let’s consider one of the simplest
//! cases: What happens when ‘`\hrule`’ occurs in vertical mode, or
//! ‘`\vrule`’ in horizontal mode or math mode? The code in [`main_control`]
//! is short, since the [`scan_rule_spec`] routine already does most of what is
//! required; thus, there is no need for a special action procedure.
//!
//! Note that baselineskip calculations are disabled after a rule in vertical
//! mode, by setting `prev_depth:=pdf_ignored_dimen`.
//!
//! ## §1242
//!
//! The processing of things like `\hskip` and `\vskip` is slightly
//! more complicated. But the code in [`main_control`] is very short, since
//! it simply calls on the action routine [`append_glue`]. Similarly, `\kern`
//! activates [`append_kern`].
//!
//! ## §1243
//!
//! The [`hskip`] and [`vskip`] command codes are used for control sequences
//! like `\hss` and `\vfil` as well as for `\hskip` and `\vskip`.
//! The difference is in the value of [`cur_chr`].
//!
//! ## §1247
//!
//! ~~~text
//! Many of the actions related to box-making are triggered by the appearance
//! of braces in the input. For example, when the user says `\.{\\hbox}
//! \.{to} \.{100pt\{$\langle\,\hbox{\rm hlist}\,\rangle$\}}' in vertical mode,
//! the information about the box size (100pt, |exactly|) is put onto |save_stack|
//! with a level boundary word just above it, and |cur_group:=adjusted_hbox_group|;
//! \TeX\ enters restricted horizontal mode to process the hlist. The right
//! brace eventually causes |save_stack| to be restored to its former state,
//! at which time the information about the box size (100pt, |exactly|) is
//! available once again; a box is packaged and we leave restricted horizontal
//! mode, appending the new box to the current list of the enclosing mode
//! (in this case to the current list of vertical mode), followed by any
//! vertical adjustments that were removed from the box by |hpack|.
//! ~~~
//!
//! The next few sections of the program are therefore concerned with the
//! treatment of left and right curly braces.
//!
//! ## §1248
//!
//! If a left brace occurs in the middle of a page or paragraph, it simply
//! introduces a new level of grouping, and the matching right brace will not have
//! such a drastic effect. Such grouping affects neither the mode nor the
//! current list.
//!
//! ## §1250
//!
//! At this point, `link(temp_head)=p`, a pointer to an empty one-word node.
//!
//! ## §1252
//!
//! The routine for a [`right_brace`] character branches into many subcases,
//! since a variety of things may happen, depending on [`cur_group`]. Some
//! types of groups are not supposed to be ended by a right brace; error
//! messages are given in hopes of pinpointing the problem. Most branches
//! of this routine will be filled in later, when we are ready to understand
//! them; meanwhile, we must prepare ourselves to deal with such errors.
//!
//! ## §1256
//!
//! Now let’s turn to the question of how `\hbox` is treated. We actually
//! need to consider also a slightly larger context, since constructions like
//! ‘`\setbox3=``\hbox...`’ and
//! ‘`\leaders``\hbox...`’ and
//! ‘`\lower3.8pt\hbox...`’
//! are supposed to invoke quite
//! different actions after the box has been packaged. Conversely,
//! constructions like ‘`\setbox3=`’ can be followed by a variety of
//! different kinds of boxes, and we would like to encode such things in an
//! efficient way.
//!
//! In other words, there are two problems: to represent the context of a box,
//! and to represent its type.
//!
//! The first problem is solved by putting a “context code” on the [`save_stack`],
//! just below the two entries that give the dimensions produced by [`scan_spec`].
//! The context code is either a (signed) shift amount, or it is a large
//! integer `>=box_flag`, where `box_flag=`. Codes `box_flag` through
//! `global_box_flag-1` represent ‘`\setbox0`’ through ‘`\setbox32767`’;
//! codes `global_box_flag` through `ship_out_flag-1` represent
//! ‘`\global\setbox0`’ through ‘`\global\setbox32767`’;
//! code `ship_out_flag` represents ‘`\shipout`’; and codes `leader_flag`
//! through `leader_flag+2` represent ‘`\leaders`’, ‘`\cleaders`’,
//! and ‘`\xleaders`’.
//!
//! The second problem is solved by giving the command code [`make_box`] to all
//! control sequences that produce a box, and by using the following `chr_code`
//! values to distinguish between them: [`box_code`], [`copy_code`], [`last_box_code`],
//! [`vsplit_code`], [`vtop_code`], `vtop_code+vmode`, and `vtop_code+hmode`, where
//! the latter two are used to denote `\vbox` and `\hbox`, respectively.
//!
//! ## §1258
//!
//! Constructions that require a box are started by calling [`scan_box`] with
//! a specified context code. The [`scan_box`] routine verifies
//! that a [`make_box`] command comes next and then it calls [`begin_box`].
//!
//! ## §1259
//!
//! The global variable [`cur_box`] will point to a newly made box. If the box
//! is void, we will have `cur_box=null`. Otherwise we will have
//! `type(cur_box)=hlist_node` or [`vlist_node`] or [`rule_node`]; the [`rule_node`]
//! case can occur only with leaders.
//!
//! ## §1261
//!
//! The global variable [`adjust_tail`] will be non-null if and only if the
//! current box might include adjustments that should be appended to the
//! current vertical list.
//!
//! ## §1265
//!
//! Note that the condition `not is_char_node(tail)` implies that `head<>tail`,
//! since [`head`] is a one-word node.
//!
//! ## §1267
//!
//! Here we deal with things like ‘`\vsplit 13 to 100pt`’.
//!
//! ## §1268
//!
//! Here is where we enter restricted horizontal mode or internal vertical
//! mode, in order to make a box.
//!
//! ## §1270
//!
//! When the right brace occurs at the end of an `\hbox` or `\vbox` or
//! `\vtop` construction, the [`package`] routine comes into action. We might
//! also have to finish a paragraph that hasn’t ended.
//!
//! ## §1272
//!
//! The height of a ‘`\vtop`’ box is inherited from the first item on its list,
//! if that item is an [`hlist_node`], [`vlist_node`], or [`rule_node`]; otherwise
//! the `\vtop` height is zero.
//!
//! ## §1273
//!
//! Here is a really small patch to add a new primitive called
//! `\quitvmode`. In vertical modes, it is identical to `\indent`,
//! but in horizontal and math modes it is really a no-op (as opposed to
//! `\indent`, which executes the [`indent_in_hmode`] procedure).
//!
//! A paragraph begins when horizontal-mode material occurs in vertical mode,
//! or when the paragraph is explicitly started by ‘`\quitvmode`’,
//! ‘`\indent`’ or ‘`\noindent`’.
//!
//! ## §1279
//!
//! A paragraph ends when a [`par_end`] command is sensed, or when we are in
//! horizontal mode when reaching the right brace of vertical-mode routines
//! like `\vbox`, `\insert`, or `\output`.
//!
//! ## §1282
//!
//! Insertion and adjustment and mark nodes are constructed by the following
//! pieces of the program.
//!
//! ## §1287
//!
//! Penalty nodes get into a list via the [`break_penalty`] command.
//!
//! ## §1289
//!
//! The [`remove_item`] command removes a penalty, kern, or glue node if it
//! appears at the tail of the current list, using a brute-force linear scan.
//! Like `\lastbox`, this command is not allowed in vertical mode (except
//! internal vertical mode), since the current list in vertical mode is sent
//! to the page builder.  But if we happen to be able to implement it in
//! vertical mode, we do.
//!
//! ## §1294
//!
//! The [`un_hbox`] and [`un_vbox`] commands unwrap one of the 256 current boxes.
//!
//! ## §1297
//!
//! Italic corrections are converted to kern nodes when the [`ital_corr`] command
//! follows a character. In math mode the same effect is achieved by appending
//! a kern of zero here, since italic corrections are supplied later.
//!
//! ## §1299
//!
//! Discretionary nodes are easy in the common case ‘`\-`’, but in the
//! general case we must process three braces full of items.
//!
//! ## §1303
//!
//! The three discretionary lists are constructed somewhat as if they were
//! hboxes. A subroutine called [`build_discretionary`] handles the transitions.
//! (This is sort of fun.)
//!
//! ## §1306
//!
//! During this loop, `p=link(q)` and there are `n` items preceding `p`.
//!
//! ## §1307
//!
//! We need only one more thing to complete the horizontal mode routines, namely
//! the `\accent` primitive.
//!
//! ## §1310
//!
//! The kern nodes appended here must be distinguished from other kerns, lest
//! they be wiped away by the hyphenation algorithm or by a previous line break.
//!
//! The two kerns are computed with (machine-dependent) `real` arithmetic, but
//! their sum is machine-independent; the net effect is machine-independent,
//! because the user cannot remove these nodes nor access them via `\lastkern`.
//!
//! ## §1311
//!
//! When ‘`\cr`’ or ‘`\span`’ or a tab mark comes through the scanner
//! into [`main_control`], it might be that the user has foolishly inserted
//! one of them into something that has nothing to do with alignment. But it is
//! far more likely that a left brace or right brace has been omitted, since
//! [`get_next`] takes actions appropriate to alignment only when ‘`\cr`’
//! or ‘`\span`’ or tab marks occur with `align_state=0`. The following
//! program attempts to make an appropriate recovery.
//!
//! ## §1315
//!
//! We’ve now covered most of the abuses of `\halign` and `\valign`.
//! Let’s take a look at what happens when they are used correctly.
//!
//! ## §1319
//!
//! Finally, `\endcsname` is not supposed to get through to [`main_control`].
//!
//! [`adjust_tail`]: field@crate::build::pack::Packing::adjust_tail
//! [`append_glue`]: crate::Tex::append_glue
//! [`append_kern`]: crate::Tex::append_kern
//! [`begin_box`]: crate::Tex::begin_box
//! [`box_code`]: crate::build::BOX_CODE
//! [`break_penalty`]: crate::commands::BREAK_PENALTY
//! [`build_discretionary`]: crate::Tex::build_discretionary
//! [`copy_code`]: crate::build::COPY_CODE
//! [`cur_box`]: field@crate::build::control::MainControl::cur_box
//! [`cur_chr`]: field@crate::input::Input::cur_chr
//! [`cur_group`]: field@crate::equivalents::groups::Groups::cur_group
//! [`get_next`]: crate::Tex::get_next
//! [`head`]: crate::modes::SemanticNest::head
//! [`hlist_node`]: crate::memory::nodes::HLIST_NODE
//! [`hskip`]: crate::commands::HSKIP
//! [`indent_in_hmode`]: crate::Tex::indent_in_hmode
//! [`ital_corr`]: crate::commands::ITAL_CORR
//! [`last_box_code`]: crate::build::LAST_BOX_CODE
//! [`main_control`]: crate::Tex::main_control
//! [`make_box`]: crate::commands::MAKE_BOX
//! [`package`]: crate::Tex::package
//! [`par_end`]: crate::commands::PAR_END
//! [`remove_item`]: crate::commands::REMOVE_ITEM
//! [`right_brace`]: crate::commands::RIGHT_BRACE
//! [`rule_node`]: crate::memory::nodes::RULE_NODE
//! [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
//! [`scan_box`]: crate::Tex::scan_box
//! [`scan_rule_spec`]: crate::Tex::scan_rule_spec
//! [`scan_spec`]: crate::Tex::scan_spec
//! [`un_hbox`]: crate::commands::UN_HBOX
//! [`un_vbox`]: crate::commands::UN_VBOX
//! [`vlist_node`]: crate::memory::nodes::VLIST_NODE
//! [`vskip`]: crate::commands::VSKIP
//! [`vsplit_code`]: crate::build::VSPLIT_CODE
//! [`vtop_code`]: crate::build::VTOP_CODE

use crate::Tex;
use crate::config::EMPTY;
use crate::strings::StrNumber;
use crate::arith::Scaled;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::word::{FourQuarters, MAX_QUARTERWORD};
use crate::memory::nodes::*;
use crate::commands::*;
use crate::modes::{HMODE, MMODE, VMODE};
use crate::equivalents::{BOX_BASE, INTER_LINE_PENALTIES_LOC, PAR_SHAPE_LOC, PAR_SKIP_CODE};
use crate::equivalents::groups::*;
use crate::input::{
    BACKED_UP, EVERY_HBOX_TEXT, EVERY_PAR_TEXT, EVERY_VBOX_TEXT, INSERTED, OUTPUT_TEXT, TOKEN_LIST,
    V_TEMPLATE,
};
use crate::input::scan::{CurValLevel, GLUE_VAL, MU_VAL};
use crate::fonts::{InternalFontNumber, SLANT_CODE, X_HEIGHT_CODE};
use crate::build::pack::ADDITIONAL;
use crate::math::{ACCENT_NOAD, NOAD_SIZE, ORD_NOAD, SUB_BOX, SUB_MLIST, VCENTER_NOAD};
use pascal_rt::{round, zero};

pub mod control;
pub mod pack;
pub mod align;

/// `chr_code` for ‘`\box`’.
///
/// §1256
pub const BOX_CODE: i32 = 0;

/// `chr_code` for ‘`\copy`’.
///
/// §1256
pub const COPY_CODE: i32 = 1;

/// Identifies `\hfill` and `\vfill`.
///
/// §1243
pub const FILL_CODE: i32 = 1;

/// Identifies `\hfil` and `\vfil`.
///
/// §1243
pub const FIL_CODE: i32 = 0;

/// Identifies `\hfilneg` and `\vfilneg`.
///
/// §1243
pub const FIL_NEG_CODE: i32 = 3;

/// `chr_code` for ‘`\lastbox`’.
///
/// §1256
pub const LAST_BOX_CODE: i32 = 2;

/// Identifies `\mskip`.
///
/// §1243
pub const MSKIP_CODE: i32 = 5;

/// Identifies `\hskip` and `\vskip`.
///
/// §1243
pub const SKIP_CODE: i32 = 4;

/// Identifies `\hss` and `\vss`.
///
/// §1243
pub const SS_CODE: i32 = 2;

/// `chr_code` for ‘`\vsplit`’.
///
/// §1256
pub const VSPLIT_CODE: i32 = 3;

/// `chr_code` for ‘`\vtop`’.
///
/// §1256
pub const VTOP_CODE: i32 = 4;

/// §1276
pub fn norm_min(mut h: i32) -> i32 {
    let mut ret: i32 = 0;
    if h <= 0 {
        ret = 1;
    } else if h >= 63 {
        ret = 63;
    } else {
        ret = h;
    };
    ret
}

/// # Building boxes and lists
///
/// See [`build`](crate::build).
impl Tex {
    /// All the work relating to glue creation has been relegated to the
    /// following subroutine. It does not call [`build_page`], because it is
    /// used in at least one place where that would be a mistake.
    ///
    /// §1245
    ///
    /// [`build_page`]: crate::Tex::build_page
    pub fn append_glue(&mut self) -> Result<(), Exit> {
        let mut s: i32 = 0;
        s = self.input.cur_chr;
        match s {
            FIL_CODE => {
                self.scanner.cur_val = 4;
            }
            FILL_CODE => {
                self.scanner.cur_val = 8;
            }
            SS_CODE => {
                self.scanner.cur_val = 12;
            }
            FIL_NEG_CODE => {
                self.scanner.cur_val = 16;
            }
            SKIP_CODE => {
                self.scan_glue(GLUE_VAL)?;
            }
            MSKIP_CODE => {
                self.scan_glue(MU_VAL)?;
            }
            _ => {}
        };
        self.modes.prev_tail = self.modes.tail();
        let t0 = self.new_glue(Pointer(self.scanner.cur_val))?;
        self.memory.set_link(self.modes.tail(), t0);
        self.modes.set_tail(self.memory.link(self.modes.tail()));
        if s >= SKIP_CODE {
            self.memory
                .set_glue_ref_count(
                    Pointer(self.scanner.cur_val),
                    self.memory.glue_ref_count(Pointer(self.scanner.cur_val)) - 1,
                );
            if s > SKIP_CODE {
                self.memory.set_subtype(self.modes.tail(), MU_GLUE);
            }
        }
        Ok(())
    }

    /// §1246
    pub fn append_kern(&mut self) -> Result<(), Exit> {
        let mut s: i32 = 0;
        s = self.input.cur_chr;
        self.scan_dimen(s == MU_GLUE, false, false)?;
        self.modes.prev_tail = self.modes.tail();
        let t0 = self.new_kern(Scaled(self.scanner.cur_val))?;
        self.memory.set_link(self.modes.tail(), t0);
        self.modes.set_tail(self.memory.link(self.modes.tail()));
        self.memory.set_subtype(self.modes.tail(), s);
        Ok(())
    }

    /// We have to deal with errors in which braces and such things are not
    /// properly nested. Sometimes the user makes an error of commission by
    /// inserting an extra symbol, but sometimes the user makes an error of omission.
    /// TeX can’t always tell one from the other, so it makes a guess and tries
    /// to avoid getting into a loop.
    ///
    /// The `off_save` routine is called when the current group code is wrong. It tries
    /// to insert something into the user’s input that will help clean off
    /// the top level.
    ///
    /// §1249
    pub fn off_save(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        if self.groups.cur_group == BOTTOM_LEVEL {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(922, &mut self.equivalents, &mut self.strings);
            self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
            self.errors.help_ptr = 1;
            self.errors.help_line[0] = StrNumber(1446);
            self.error()?;
        } else {
            self.back_input()?;
            p = self.get_avail()?;
            self.memory.set_link(Pointer(4999996), p);
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(701, &mut self.equivalents, &mut self.strings);
            match self.groups.cur_group {
                SEMI_SIMPLE_GROUP => {
                    self.memory.set_info(p, 619611);
                    self.printer
                        .print_esc(
                            StrNumber(584),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                }
                MATH_SHIFT_GROUP => {
                    self.memory.set_info(p, 804);
                    self.printer
                        .print_char(36, &mut self.equivalents, &mut self.strings);
                }
                MATH_LEFT_GROUP => {
                    self.memory.set_info(p, 619612);
                    let t0 = self.get_avail()?;
                    self.memory.set_link(p, t0);
                    p = self.memory.link(p);
                    self.memory.set_info(p, 3118);
                    self.printer
                        .print_esc(
                            StrNumber(1445),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                }
                _ => {
                    self.memory.set_info(p, 637);
                    self.printer
                        .print_char(125, &mut self.equivalents, &mut self.strings);
                }
            };
            self.printer.print(702, &mut self.equivalents, &mut self.strings);
            self.begin_token_list(self.memory.link(Pointer(4999996)), INSERTED)?;
            self.errors.help_ptr = 5;
            self.errors.help_line[4] = StrNumber(1440);
            self.errors.help_line[3] = StrNumber(1441);
            self.errors.help_line[2] = StrNumber(1442);
            self.errors.help_line[1] = StrNumber(1443);
            self.errors.help_line[0] = StrNumber(1444);
            self.error()?;
        };
        Ok(())
    }

    /// §1254
    pub fn extra_right_brace(&mut self) -> Result<(), Exit> {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
        self.printer.print(1451, &mut self.equivalents, &mut self.strings);
        match self.groups.cur_group {
            SEMI_SIMPLE_GROUP => {
                self.printer
                    .print_esc(StrNumber(584), &mut self.equivalents, &mut self.strings);
            }
            MATH_SHIFT_GROUP => {
                self.printer.print_char(36, &mut self.equivalents, &mut self.strings);
            }
            MATH_LEFT_GROUP => {
                self.printer
                    .print_esc(
                        StrNumber(1275),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            }
            _ => {}
        };
        self.errors.help_ptr = 5;
        self.errors.help_line[4] = StrNumber(1452);
        self.errors.help_line[3] = StrNumber(1453);
        self.errors.help_line[2] = StrNumber(1454);
        self.errors.help_line[1] = StrNumber(1455);
        self.errors.help_line[0] = StrNumber(1456);
        self.error()?;
        self.input.align_state += 1;
        Ok(())
    }

    /// Here is where we clear the parameters that are supposed to revert to their
    /// default values after every paragraph and when internal vertical mode is entered.
    ///
    /// §1255
    pub fn normal_paragraph(&mut self) -> Result<(), Exit> {
        if self.equivalents.looseness() != 0 {
            self.eq_word_define(Pointer(629037), 0)?;
        }
        if self.equivalents.hang_indent() != 0 {
            self.eq_word_define(Pointer(629650), 0)?;
        }
        if self.equivalents.hang_after() != 1 {
            self.eq_word_define(Pointer(629059), 1)?;
        }
        if self.equivalents.par_shape_ptr() != 0 {
            self.eq_define(Pointer(PAR_SHAPE_LOC), SHAPE_REF, 0)?;
        }
        if self.equivalents.inter_line_penalties_ptr() != 0 {
            self.eq_define(Pointer(INTER_LINE_PENALTIES_LOC), SHAPE_REF, 0)?;
        }
        Ok(())
    }

    /// The `box_end` procedure does the right thing with [`cur_box`], if
    /// `box_context` represents the context as explained above.
    ///
    /// §1260
    ///
    /// [`cur_box`]: field@crate::build::control::MainControl::cur_box
    pub fn box_end(&mut self, mut box_context: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut a: i32 = 0;
        if box_context < 1073741824 {
            if self.control.cur_box != 0 {
                self.memory.set_shift_amount(self.control.cur_box, Scaled(box_context));
                if (self.modes.mode()).abs() == VMODE {
                    if self.packing.pre_adjust_tail != 0 {
                        if 4999985 != self.packing.pre_adjust_tail {
                            self.memory
                                .set_link(
                                    self.modes.tail(),
                                    self.memory.link(Pointer(4999985)),
                                );
                            self.modes.set_tail(self.packing.pre_adjust_tail);
                        }
                        self.packing.pre_adjust_tail = Pointer(0);
                    }
                    self.append_to_vlist(self.control.cur_box)?;
                    if self.packing.adjust_tail != 0 {
                        if 4999994 != self.packing.adjust_tail {
                            self.memory
                                .set_link(
                                    self.modes.tail(),
                                    self.memory.link(Pointer(4999994)),
                                );
                            self.modes.set_tail(self.packing.adjust_tail);
                        }
                        self.packing.adjust_tail = Pointer(0);
                    }
                    if self.modes.mode() > 0 {
                        self.build_page()?;
                    }
                } else {
                    if (self.modes.mode()).abs() == HMODE {
                        self.modes.set_space_factor(1000);
                    } else {
                        p = self.new_noad()?;
                        self.memory.set_link(p + 1, Pointer(SUB_BOX));
                        self.memory.set_info(p + 1, self.control.cur_box.0);
                        self.control.cur_box = p;
                    };
                    self.memory.set_link(self.modes.tail(), self.control.cur_box);
                    self.modes.set_tail(self.control.cur_box);
                };
            }
        } else if box_context < 1073807360 {
            if box_context < 1073774592 {
                self.scanner.cur_val = box_context - 1073741824;
                a = 0;
            } else {
                self.scanner.cur_val = box_context - 1073774592;
                a = 4;
            };
            if self.scanner.cur_val < 256 {
                if a >= 4 {
                    self.geq_define(
                        Pointer(BOX_BASE + self.scanner.cur_val),
                        BOX_REF,
                        self.control.cur_box.0,
                    )?;
                } else {
                    self.eq_define(
                        Pointer(BOX_BASE + self.scanner.cur_val),
                        BOX_REF,
                        self.control.cur_box.0,
                    )?;
                };
            } else {
                self.find_sa_element(CurValLevel(4), self.scanner.cur_val, true)?;
                if a >= 4 {
                    self.gsa_def(self.etex.cur_ptr, self.control.cur_box)?;
                } else {
                    self.sa_def(self.etex.cur_ptr, self.control.cur_box)?;
                };
            };
        } else if self.control.cur_box != 0 {
            if box_context > 1073807360 {
                loop {
                    self.get_x_token()?;
                    if self.input.cur_cmd != SPACER && self.input.cur_cmd != RELAX {
                        break;
                    }
                };
                if self.input.cur_cmd == HSKIP && (self.modes.mode()).abs() != VMODE
                    || self.input.cur_cmd == VSKIP && (self.modes.mode()).abs() == VMODE
                {
                    self.append_glue()?;
                    self.memory.set_subtype(self.modes.tail(), box_context - 1073807261);
                    self.memory.set_rlink(self.modes.tail(), self.control.cur_box);
                } else {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1469, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 3;
                    self.errors.help_line[2] = StrNumber(1470);
                    self.errors.help_line[1] = StrNumber(1471);
                    self.errors.help_line[0] = StrNumber(1472);
                    self.back_error()?;
                    self.memory.flush_node_list(self.control.cur_box)?;
                };
            } else {
                self.ship_out(self.control.cur_box)?;
            };
        }
        Ok(())
    }

    /// Now that we can see what eventually happens to boxes, we can consider
    /// the first steps in their creation. The `begin_box` routine is called when
    /// `box_context` is a context specification, [`cur_chr`] specifies the type of
    /// box desired, and `cur_cmd=make_box`.
    ///
    /// §1264
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    pub fn begin_box(&mut self, mut box_context: i32) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut fm: bool = false;
        let mut tx: Pointer = Pointer(0);
        let mut m: i32 = 0;
        let mut k: i32 = 0;
        let mut n: i32 = 0;
        match self.input.cur_chr {
            BOX_CODE => {
                self.scan_register_num()?;
                if self.scanner.cur_val < 256 {
                    self.control.cur_box = self.equivalents.box_(self.scanner.cur_val);
                } else {
                    self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
                    if self.etex.cur_ptr == 0 {
                        self.control.cur_box = Pointer(0);
                    } else {
                        self.control.cur_box = self.memory.sa_ptr(self.etex.cur_ptr);
                    };
                };
                if self.scanner.cur_val < 256 {
                    self.equivalents.set_box(self.scanner.cur_val, Pointer(0));
                } else {
                    self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
                    if self.etex.cur_ptr != 0 {
                        self.memory.set_sa_ptr(self.etex.cur_ptr, Pointer(0));
                        self.memory
                            .set_sa_ref(
                                self.etex.cur_ptr,
                                self.memory.sa_ref(self.etex.cur_ptr) + 1,
                            );
                        self.etex.delete_sa_ref(self.etex.cur_ptr, &mut self.memory);
                    }
                };
            }
            COPY_CODE => {
                self.scan_register_num()?;
                if self.scanner.cur_val < 256 {
                    q = self.equivalents.box_(self.scanner.cur_val);
                } else {
                    self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
                    if self.etex.cur_ptr == 0 {
                        q = Pointer(0);
                    } else {
                        q = self.memory.sa_ptr(self.etex.cur_ptr);
                    };
                };
                self.control.cur_box = self.copy_node_list(q)?;
            }
            LAST_BOX_CODE => {
                self.control.cur_box = Pointer(0);
                if (self.modes.mode()).abs() == MMODE {
                    self.you_cant();
                    self.errors.help_ptr = 1;
                    self.errors.help_line[0] = StrNumber(1474);
                    self.error()?;
                } else if self.modes.mode() == VMODE
                    && self.modes.head() == self.modes.tail()
                {
                    self.you_cant();
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1475);
                    self.errors.help_line[0] = StrNumber(1476);
                    self.error()?;
                } else {
                    'l30: {
                        tx = self.modes.tail();
                        if !self.memory.is_char_node(tx) {
                            if self.memory.type_(tx) == MATH_NODE
                                && self.memory.subtype(tx) == END_M_CODE
                            {
                                r = self.modes.head();
                                loop {
                                    q = r;
                                    r = self.memory.link(q);
                                    if r == tx {
                                        break;
                                    }
                                };
                                tx = q;
                            }
                        }
                        if !self.memory.is_char_node(tx) {
                            if self.memory.type_(tx) == HLIST_NODE
                                || self.memory.type_(tx) == VLIST_NODE
                            {
                                q = self.modes.head();
                                p = Pointer(0);
                                loop {
                                    r = p;
                                    p = q;
                                    fm = false;
                                    if !self.memory.is_char_node(q) {
                                        if self.memory.type_(q) == DISC_NODE {
                                            for i0 in 1..=self.memory.subtype(q) {
                                                m = i0;
                                                p = self.memory.link(p);
                                            }
                                            if p == tx {
                                                break 'l30;
                                            }
                                        } else if self.memory.type_(q) == MATH_NODE
                                            && self.memory.subtype(q) == BEGIN_M_CODE
                                        {
                                            fm = true;
                                        }
                                    }
                                    q = self.memory.link(p);
                                    if q == tx {
                                        break;
                                    }
                                };
                                q = self.memory.link(tx);
                                self.memory.set_link(p, q);
                                self.memory.set_link(tx, Pointer(0));
                                if q == 0 {
                                    if fm {
                                        return Err(Exit::Confusion(StrNumber(1473)));
                                    } else {
                                        self.modes.set_tail(p);
                                    };
                                } else if fm {
                                    self.modes.set_tail(r);
                                    self.memory.set_link(r, Pointer(0));
                                    self.memory.flush_node_list(p)?;
                                }
                                self.control.cur_box = tx;
                                self.memory
                                    .set_shift_amount(self.control.cur_box, Scaled(0));
                            }
                        }
                    };
                };
            }
            VSPLIT_CODE => {
                self.scan_register_num()?;
                n = self.scanner.cur_val;
                if !self.scan_keyword(StrNumber(1234))? {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1477, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1478);
                    self.errors.help_line[0] = StrNumber(1479);
                    self.error()?;
                }
                self.scan_dimen(false, false, false)?;
                self.control.cur_box = self.vsplit(n, Scaled(self.scanner.cur_val))?;
            }
            _ => {
                k = self.input.cur_chr - VTOP_CODE;
                self.groups.set_saved(0, box_context);
                if k == HMODE {
                    if box_context < 1073741824 && (self.modes.mode()).abs() == VMODE {
                        self.scan_spec(ADJUSTED_HBOX_GROUP, true)?;
                    } else {
                        self.scan_spec(HBOX_GROUP, true)?;
                    };
                } else {
                    if k == VMODE {
                        self.scan_spec(VBOX_GROUP, true)?;
                    } else {
                        self.scan_spec(VTOP_GROUP, true)?;
                        k = VMODE;
                    };
                    self.normal_paragraph()?;
                };
                self.push_nest()?;
                self.modes.set_mode(-k);
                if k == VMODE {
                    self.modes.set_prev_depth(self.equivalents.pdf_ignored_dimen());
                    if self.equivalents.every_vbox() != 0 {
                        self.begin_token_list(
                            self.equivalents.every_vbox(),
                            EVERY_VBOX_TEXT,
                        )?;
                    }
                } else {
                    self.modes.set_space_factor(1000);
                    if self.equivalents.every_hbox() != 0 {
                        self.begin_token_list(
                            Pointer(self.equivalents.every_hbox()),
                            EVERY_HBOX_TEXT,
                        )?;
                    }
                };
                return Ok(());
            }
        };
        self.box_end(box_context)?;
        Ok(())
    }

    /// The next input should specify a box or perhaps a rule.
    ///
    /// §1269
    pub fn scan_box(&mut self, mut box_context: i32) -> Result<(), Exit> {
        loop {
            self.get_x_token()?;
            if self.input.cur_cmd != SPACER && self.input.cur_cmd != RELAX {
                break;
            }
        };
        if self.input.cur_cmd == MAKE_BOX {
            self.begin_box(box_context)?;
        } else if box_context >= 1073807361
            && (self.input.cur_cmd == HRULE || self.input.cur_cmd == VRULE)
        {
            self.control.cur_box = self.scan_rule_spec()?;
            self.box_end(box_context)?;
        } else {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1480, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = StrNumber(1481);
            self.errors.help_line[1] = StrNumber(1482);
            self.errors.help_line[0] = StrNumber(1483);
            self.back_error()?;
        };
        Ok(())
    }

    /// §1271
    pub fn package(&mut self, mut c: i32) -> Result<(), Exit> {
        let mut h: Scaled = Scaled(0);
        let mut p: Pointer = Pointer(0);
        let mut d: Scaled = Scaled(0);
        d = self.equivalents.box_max_depth();
        self.unsave()?;
        self.groups.save_ptr -= 3;
        if self.modes.mode() == -104 {
            self.control.cur_box = self
                .hpack(
                    self.memory.link(self.modes.head()),
                    Scaled(self.groups.saved(2)),
                    self.groups.saved(1),
                )?;
        } else {
            self.control.cur_box = self
                .vpackage(
                    self.memory.link(self.modes.head()),
                    Scaled(self.groups.saved(2)),
                    self.groups.saved(1),
                    d,
                )?;
            if c == VTOP_CODE {
                h = Scaled(0);
                p = self.memory.list_ptr(self.control.cur_box);
                if p != 0 {
                    if self.memory.type_(p) <= RULE_NODE {
                        h = self.memory.height(p);
                    }
                }
                self.memory
                    .set_depth(
                        self.control.cur_box,
                        self.memory.depth(self.control.cur_box) - h
                            + self.memory.height(self.control.cur_box),
                    );
                self.memory.set_height(self.control.cur_box, h);
            }
        };
        self.modes.pop_nest(&mut self.memory);
        self.box_end(self.groups.saved(0))?;
        Ok(())
    }

    /// §1276
    pub fn new_graf(&mut self, mut indented: bool) -> Result<(), Exit> {
        self.modes.set_prev_graf(0);
        if self.modes.mode() == VMODE || self.modes.head() != self.modes.tail() {
            self.modes.prev_tail = self.modes.tail();
            let t0 = self.new_param_glue(PAR_SKIP_CODE)?;
            self.memory.set_link(self.modes.tail(), t0);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
        }
        self.push_nest()?;
        self.modes.set_mode(HMODE);
        self.modes.set_space_factor(1000);
        if self.equivalents.language() <= 0 {
            self.hyphenator.cur_lang = 0;
        } else if self.equivalents.language() > 255 {
            self.hyphenator.cur_lang = 0;
        } else {
            self.hyphenator.cur_lang = self.equivalents.language();
        };
        self.modes.set_clang(self.hyphenator.cur_lang);
        let t1 = (norm_min(self.equivalents.left_hyphen_min()) * 64
            + norm_min(self.equivalents.right_hyphen_min())) * 65536
            + self.hyphenator.cur_lang;
        self.modes.set_prev_graf(t1);
        if indented {
            let t2 = self.new_null_box()?;
            self.modes.set_tail(t2);
            self.memory.set_link(self.modes.head(), self.modes.tail());
            self.memory.set_width(self.modes.tail(), self.equivalents.par_indent());
        }
        if self.equivalents.every_par() != 0 {
            self.begin_token_list(
                Pointer(self.equivalents.every_par()),
                EVERY_PAR_TEXT,
            )?;
        }
        if self.modes.nest_ptr == 1 {
            self.build_page()?;
        }
        Ok(())
    }

    /// §1278
    pub fn indent_in_hmode(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        if self.input.cur_chr > 0 {
            p = self.new_null_box()?;
            self.memory.set_width(p, self.equivalents.par_indent());
            if (self.modes.mode()).abs() == HMODE {
                self.modes.set_space_factor(1000);
            } else {
                q = self.new_noad()?;
                self.memory.set_link(q + 1, Pointer(SUB_BOX));
                self.memory.set_info(q + 1, p.0);
                p = q;
            };
            self.modes.prev_tail = self.modes.tail();
            self.memory.set_link(self.modes.tail(), p);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
        }
        Ok(())
    }

    /// §1280
    pub fn head_for_vmode(&mut self) -> Result<(), Exit> {
        if self.modes.mode() < 0 {
            if self.input.cur_cmd != HRULE {
                self.off_save()?;
            } else {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(775, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(StrNumber(591), &mut self.equivalents, &mut self.strings);
                self.printer.print(1487, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1488);
                self.errors.help_line[0] = StrNumber(1489);
                self.error()?;
            };
        } else {
            self.back_input()?;
            self.input.cur_tok = self.input.par_token;
            self.back_input()?;
            self.input.set_token_type(INSERTED);
        };
        Ok(())
    }

    /// §1281
    pub fn end_graf(&mut self) -> Result<(), Exit> {
        if self.modes.mode() == HMODE {
            if self.modes.head() == self.modes.tail() {
                self.modes.pop_nest(&mut self.memory);
            } else {
                self.line_break(false)?;
            };
            if self.modes.lr_save() != 0 {
                self.memory.flush_list(self.modes.lr_save());
                self.modes.set_lr_save(Pointer(0));
            }
            self.normal_paragraph()?;
            self.errors.error_count = 0;
        }
        Ok(())
    }

    /// §1284
    pub fn begin_insert_or_adjust(&mut self) -> Result<(), Exit> {
        if self.input.cur_cmd == VADJUST {
            self.scanner.cur_val = 255;
        } else {
            self.scan_eight_bit_int()?;
            if self.scanner.cur_val == 255 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1490, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(StrNumber(339), &mut self.equivalents, &mut self.strings);
                self.printer.print_int(255, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = StrNumber(1491);
                self.error()?;
                self.scanner.cur_val = 0;
            }
        };
        self.groups.set_saved(0, self.scanner.cur_val);
        if self.input.cur_cmd == VADJUST && self.scan_keyword(StrNumber(1492))? {
            self.groups.set_saved(1, 1);
        } else {
            self.groups.set_saved(1, 0);
        };
        self.groups.save_ptr += 2;
        self.new_save_level(INSERT_GROUP)?;
        self.scan_left_brace()?;
        self.normal_paragraph()?;
        self.push_nest()?;
        self.modes.set_mode(-1);
        self.modes.set_prev_depth(self.equivalents.pdf_ignored_dimen());
        Ok(())
    }

    /// §1286
    pub fn make_mark(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut c: i32 = 0;
        if self.input.cur_chr == 0 {
            c = 0;
        } else {
            self.scan_register_num()?;
            c = self.scanner.cur_val;
        };
        p = self.scan_toks(false, true)?;
        p = self.get_node(SMALL_NODE_SIZE)?;
        self.memory.set_mark_class(p, c);
        self.memory.set_type(p, MARK_NODE);
        self.memory.set_subtype(p, 0);
        self.memory.set_mark_ptr(p, self.input.def_ref.0);
        self.memory.set_link(self.modes.tail(), p);
        self.modes.set_tail(p);
        Ok(())
    }

    /// §1288
    pub fn append_penalty(&mut self) -> Result<(), Exit> {
        self.scan_int()?;
        self.modes.prev_tail = self.modes.tail();
        let t0 = self.new_penalty(self.scanner.cur_val)?;
        self.memory.set_link(self.modes.tail(), t0);
        self.modes.set_tail(self.memory.link(self.modes.tail()));
        if self.modes.mode() == VMODE {
            self.build_page()?;
        }
        Ok(())
    }

    /// When `delete_last` is called, [`cur_chr`] is the [`type`] of node that
    /// will be deleted, if present.
    ///
    /// §1290
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`type`]: crate::memory::Memory::type_
    pub fn delete_last(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut fm: bool = false;
        let mut tx: Pointer = Pointer(0);
        let mut m: i32 = 0;
        if self.modes.mode() == VMODE && self.modes.tail() == self.modes.head() {
            if self.input.cur_chr != GLUE_NODE.0 || self.page.last_glue != 268435455 {
                self.you_cant();
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1475);
                self.errors.help_line[0] = StrNumber(1493);
                if self.input.cur_chr == KERN_NODE.0 {
                    self.errors.help_line[0] = StrNumber(1494);
                } else if self.input.cur_chr != GLUE_NODE.0 {
                    self.errors.help_line[0] = StrNumber(1495);
                }
                self.error()?;
            }
        } else {
            tx = self.modes.tail();
            if !self.memory.is_char_node(tx) {
                if self.memory.type_(tx) == MATH_NODE
                    && self.memory.subtype(tx) == END_M_CODE
                {
                    r = self.modes.head();
                    loop {
                        q = r;
                        r = self.memory.link(q);
                        if r == tx {
                            break;
                        }
                    };
                    tx = q;
                }
            }
            if !self.memory.is_char_node(tx) {
                if self.memory.type_(tx).0 == self.input.cur_chr {
                    q = self.modes.head();
                    p = Pointer(0);
                    loop {
                        r = p;
                        p = q;
                        fm = false;
                        if !self.memory.is_char_node(q) {
                            if self.memory.type_(q) == DISC_NODE {
                                for i0 in 1..=self.memory.subtype(q) {
                                    m = i0;
                                    p = self.memory.link(p);
                                }
                                if p == tx {
                                    return Ok(());
                                }
                            } else if self.memory.type_(q) == MATH_NODE
                                && self.memory.subtype(q) == BEGIN_M_CODE
                            {
                                fm = true;
                            }
                        }
                        q = self.memory.link(p);
                        if q == tx {
                            break;
                        }
                    };
                    q = self.memory.link(tx);
                    self.memory.set_link(p, q);
                    self.memory.set_link(tx, Pointer(0));
                    if q == 0 {
                        if fm {
                            return Err(Exit::Confusion(StrNumber(1473)));
                        } else {
                            self.modes.set_tail(p);
                        };
                    } else if fm {
                        self.modes.set_tail(r);
                        self.memory.set_link(r, Pointer(0));
                        self.memory.flush_node_list(p)?;
                    }
                    self.memory.flush_node_list(tx)?;
                }
            }
        };
        Ok(())
    }

    /// §1295
    pub fn unpackage(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut c: i32 = 0;
        'l30: {
            if self.input.cur_chr > COPY_CODE {
                self.memory
                    .set_link(
                        self.modes.tail(),
                        self.etex.disc_ptr[(self.input.cur_chr - 1) as usize],
                    );
                self.etex.disc_ptr[(self.input.cur_chr - 1) as usize] = Pointer(0);
                break 'l30;
            }
            c = self.input.cur_chr;
            self.scan_register_num()?;
            if self.scanner.cur_val < 256 {
                p = self.equivalents.box_(self.scanner.cur_val);
            } else {
                self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
                if self.etex.cur_ptr == 0 {
                    p = Pointer(0);
                } else {
                    p = self.memory.sa_ptr(self.etex.cur_ptr);
                };
            };
            if p == 0 {
                return Ok(());
            }
            if (self.modes.mode()).abs() == MMODE
                || (self.modes.mode()).abs() == VMODE
                    && self.memory.type_(p) != VLIST_NODE
                || (self.modes.mode()).abs() == HMODE
                    && self.memory.type_(p) != HLIST_NODE
            {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1503, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = StrNumber(1504);
                self.errors.help_line[1] = StrNumber(1505);
                self.errors.help_line[0] = StrNumber(1506);
                self.error()?;
                return Ok(());
            }
            if c == COPY_CODE {
                let t0 = self.copy_node_list(self.memory.list_ptr(p))?;
                self.memory.set_link(self.modes.tail(), t0);
            } else {
                self.memory.set_link(self.modes.tail(), self.memory.list_ptr(p));
                if self.scanner.cur_val < 256 {
                    self.equivalents.set_box(self.scanner.cur_val, Pointer(0));
                } else {
                    self.find_sa_element(CurValLevel(4), self.scanner.cur_val, false)?;
                    if self.etex.cur_ptr != 0 {
                        self.memory.set_sa_ptr(self.etex.cur_ptr, Pointer(0));
                        self.memory
                            .set_sa_ref(
                                self.etex.cur_ptr,
                                self.memory.sa_ref(self.etex.cur_ptr) + 1,
                            );
                        self.etex.delete_sa_ref(self.etex.cur_ptr, &mut self.memory);
                    }
                };
                self.memory.free_node(p, BOX_NODE_SIZE);
            };
        };
        while self.memory.link(self.modes.tail()) != 0 {
            r = self.memory.link(self.modes.tail());
            if !self.memory.is_char_node(r) && self.memory.type_(r) == MARGIN_KERN_NODE {
                self.memory.set_link(self.modes.tail(), self.memory.link(r));
                self.memory.set_link(self.memory.margin_char(r), self.memory.avail);
                self.memory.avail = self.memory.margin_char(r);
                self.memory.dyn_used -= 1;
                self.memory.free_node(r, MARGIN_KERN_NODE_SIZE);
            }
            self.modes.set_tail(self.memory.link(self.modes.tail()));
        }
        Ok(())
    }

    /// §1298
    pub fn append_italic_correction(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        if self.modes.tail() != self.modes.head() {
            if self.memory.is_char_node(self.modes.tail()) {
                p = self.modes.tail();
            } else if self.memory.type_(self.modes.tail()) == LIGATURE_NODE {
                p = self.modes.tail() + 1;
            } else {
                return Ok(());
            };
            f = InternalFontNumber(self.memory.type_(p).0);
            self.modes.prev_tail = self.modes.tail();
            let t0 = self
                .new_kern(
                    Scaled(
                        self
                            .fonts
                            .font_info[(self.fonts.italic_base[f.index()]
                                + self
                                    .fonts
                                    .font_info[(self.fonts.char_base[f.index()]
                                        + self.memory.subtype(p)) as usize]
                                    .qqqq_b2() / 4) as usize]
                            .int(),
                    ),
                )?;
            self.memory.set_link(self.modes.tail(), t0);
            self.modes.set_tail(self.memory.link(self.modes.tail()));
            self.memory.set_subtype(self.modes.tail(), EXPLICIT);
        }
        Ok(())
    }

    /// The space factor does not change when we append a discretionary node,
    /// but it starts out as 1000 in the subsidiary lists.
    ///
    /// §1302
    pub fn append_discretionary(&mut self) -> Result<(), Exit> {
        let mut c: i32 = 0;
        let mut app_kern: Pointer = Pointer(0);
        let mut pre_kern: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        let mut c_node: Pointer = Pointer(0);
        self.modes.prev_tail = self.modes.tail();
        let t0 = self.new_disc()?;
        self.memory.set_link(self.modes.tail(), t0);
        self.modes.set_tail(self.memory.link(self.modes.tail()));
        if self.input.cur_chr == 1 {
            c = self.fonts.hyphen_char[self.equivalents.cur_font().index()];
            if c >= 0 {
                if c < 256 {
                    pre_kern = self.get_auto_kern(self.equivalents.cur_font(), 256, c)?;
                    app_kern = self.get_auto_kern(self.equivalents.cur_font(), c, 256)?;
                    c_node = self.new_character(self.equivalents.cur_font(), c)?;
                    if app_kern == 0 && pre_kern == 0 {
                        self.memory.set_llink(self.modes.tail(), c_node);
                    } else {
                        if pre_kern == 0 {
                            self.memory.set_llink(self.modes.tail(), c_node);
                        } else {
                            self.memory.set_llink(self.modes.tail(), pre_kern);
                            self.memory.set_link(pre_kern, c_node);
                        };
                        if app_kern != 0 {
                            self.memory.set_link(c_node, app_kern);
                        }
                    };
                }
            }
        } else {
            self.groups.save_ptr += 1;
            self.groups.set_saved(-1, 0);
            self.new_save_level(DISC_GROUP)?;
            self.scan_left_brace()?;
            self.push_nest()?;
            self.modes.set_mode(-104);
            self.modes.set_space_factor(1000);
        };
        Ok(())
    }

    /// §1304
    pub fn build_discretionary(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut n: i32 = 0;
        self.unsave()?;
        q = self.modes.head();
        p = self.memory.link(q);
        n = 0;
        'l30: while p != 0 {
            if !self.memory.is_char_node(p) {
                if self.memory.type_(p) > RULE_NODE {
                    if self.memory.type_(p) != KERN_NODE {
                        if self.memory.type_(p) != LIGATURE_NODE {
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.printer
                                .print_nl(
                                    StrNumber(264),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(1513, &mut self.equivalents, &mut self.strings);
                            self.errors.help_ptr = 1;
                            self.errors.help_line[0] = StrNumber(1514);
                            self.error()?;
                            self.equivalents
                                .begin_diagnostic(&mut self.errors, &mut self.printer);
                            self.printer
                                .print_nl(
                                    StrNumber(1515),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.show_box(p)?;
                            self.equivalents
                                .end_diagnostic(true, &mut self.printer, &mut self.strings);
                            self.memory.flush_node_list(p)?;
                            self.memory.set_link(q, Pointer(0));
                            break 'l30;
                        }
                    }
                }
            }
            q = p;
            p = self.memory.link(q);
            n += 1;
        }
        p = self.memory.link(self.modes.head());
        self.modes.pop_nest(&mut self.memory);
        match self.groups.saved(-1) {
            0 => {
                self.memory.set_llink(self.modes.tail(), p);
            }
            1 => {
                self.memory.set_rlink(self.modes.tail(), p);
            }
            2 => {
                if n > 0 && (self.modes.mode()).abs() == MMODE {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1507, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_esc(
                            StrNumber(360),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1508);
                    self.errors.help_line[0] = StrNumber(1509);
                    self.memory.flush_node_list(p)?;
                    n = 0;
                    self.error()?;
                } else {
                    self.memory.set_link(self.modes.tail(), p);
                };
                if n <= MAX_QUARTERWORD {
                    self.memory.set_subtype(self.modes.tail(), n);
                } else {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1510, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1511);
                    self.errors.help_line[0] = StrNumber(1512);
                    self.error()?;
                };
                if n > 0 {
                    self.modes.set_tail(q);
                }
                self.groups.save_ptr -= 1;
                return Ok(());
            }
            _ => {}
        };
        self.groups.set_saved(-1, self.groups.saved(-1) + 1);
        self.new_save_level(DISC_GROUP)?;
        self.scan_left_brace()?;
        self.push_nest()?;
        self.modes.set_mode(-104);
        self.modes.set_space_factor(1000);
        Ok(())
    }

    /// The positioning of accents is straightforward but tedious. Given an accent
    /// of width `a`, designed for characters of height `x` and slant `s`;
    /// and given a character of width `w`, height `h`, and slant `t`: We will shift
    /// the accent down by `x-h`, and we will insert kern nodes that have the effect of
    /// centering the accent over the character and shifting the accent to the
    /// right by `δ=1/2(w-a)+h·t-x·s`.  If either character is
    /// absent from the font, we will simply use the other, without shifting.
    ///
    /// §1308
    pub fn make_accent(&mut self) -> Result<(), Exit> {
        let mut s: f64 = 0.0;
        let mut t: f64 = 0.0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut a: Scaled = Scaled(0);
        let mut h: Scaled = Scaled(0);
        let mut x: Scaled = Scaled(0);
        let mut w: Scaled = Scaled(0);
        let mut delta: Scaled = Scaled(0);
        let mut i: FourQuarters = zero();
        self.scan_char_num()?;
        f = self.equivalents.cur_font();
        p = self.new_character(f, self.scanner.cur_val)?;
        if p != 0 {
            x = Scaled(
                self
                    .fonts
                    .font_info[(X_HEIGHT_CODE + self.fonts.param_base[f.index()])
                        as usize]
                    .int(),
            );
            s = self
                .fonts
                .font_info[(SLANT_CODE + self.fonts.param_base[f.index()]) as usize]
                .int() as f64 / 65536.0;
            a = Scaled(
                self
                    .fonts
                    .font_info[(self.fonts.width_base[f.index()]
                        + self
                            .fonts
                            .font_info[(self.fonts.char_base[f.index()]
                                + self.memory.subtype(p)) as usize]
                            .qqqq_b0()) as usize]
                    .int(),
            );
            self.do_assignments()?;
            q = Pointer(0);
            f = self.equivalents.cur_font();
            if self.input.cur_cmd == LETTER || self.input.cur_cmd == OTHER_CHAR
                || self.input.cur_cmd == CHAR_GIVEN
            {
                q = self.new_character(f, self.input.cur_chr)?;
            } else if self.input.cur_cmd == CHAR_NUM {
                self.scan_char_num()?;
                q = self.new_character(f, self.scanner.cur_val)?;
            } else {
                self.back_input()?;
            };
            if q != 0 {
                t = self
                    .fonts
                    .font_info[(SLANT_CODE + self.fonts.param_base[f.index()]) as usize]
                    .int() as f64 / 65536.0;
                i = self
                    .fonts
                    .font_info[(self.fonts.char_base[f.index()] + self.memory.subtype(q))
                        as usize]
                    .qqqq();
                w = Scaled(
                    self
                        .fonts
                        .font_info[(self.fonts.width_base[f.index()] + i.b0 as i32)
                            as usize]
                        .int(),
                );
                h = Scaled(
                    self
                        .fonts
                        .font_info[(self.fonts.height_base[f.index()] + i.b1 as i32 / 16)
                            as usize]
                        .int(),
                );
                if h != x {
                    p = self.hpack(p, Scaled(0), ADDITIONAL)?;
                    self.memory.set_shift_amount(p, x - h);
                }
                delta = Scaled(
                    round((w - a).0 as f64 / 2.0 + h.0 as f64 * t - x.0 as f64 * s),
                );
                r = self.new_kern(delta)?;
                self.memory.set_subtype(r, ACC_KERN);
                self.memory.set_link(self.modes.tail(), r);
                self.memory.set_link(r, p);
                let t0 = self.new_kern(-a - delta)?;
                self.modes.set_tail(t0);
                self.memory.set_subtype(self.modes.tail(), ACC_KERN);
                self.memory.set_link(p, self.modes.tail());
                p = q;
            }
            self.memory.set_link(self.modes.tail(), p);
            self.modes.set_tail(p);
            self.modes.set_space_factor(1000);
        }
        Ok(())
    }

    /// §1312
    pub fn align_error(&mut self) -> Result<(), Exit> {
        if (self.input.align_state).abs() > 2 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(1520, &mut self.equivalents, &mut self.strings);
            self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
            if self.input.cur_tok == 1062 {
                self.errors.help_ptr = 6;
                self.errors.help_line[5] = StrNumber(1521);
                self.errors.help_line[4] = StrNumber(1522);
                self.errors.help_line[3] = StrNumber(1523);
                self.errors.help_line[2] = StrNumber(1524);
                self.errors.help_line[1] = StrNumber(1525);
                self.errors.help_line[0] = StrNumber(1526);
            } else {
                self.errors.help_ptr = 5;
                self.errors.help_line[4] = StrNumber(1521);
                self.errors.help_line[3] = StrNumber(1527);
                self.errors.help_line[2] = StrNumber(1524);
                self.errors.help_line[1] = StrNumber(1525);
                self.errors.help_line[0] = StrNumber(1526);
            };
            self.error()?;
        } else {
            self.back_input()?;
            if self.input.align_state < 0 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(733, &mut self.equivalents, &mut self.strings);
                self.input.align_state += 1;
                self.input.cur_tok = 379;
            } else {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1516, &mut self.equivalents, &mut self.strings);
                self.input.align_state -= 1;
                self.input.cur_tok = 637;
            };
            self.errors.help_ptr = 3;
            self.errors.help_line[2] = StrNumber(1517);
            self.errors.help_line[1] = StrNumber(1518);
            self.errors.help_line[0] = StrNumber(1519);
            self.ins_error()?;
        };
        Ok(())
    }

    /// The help messages here contain a little white lie, since `\noalign`
    /// and `\omit` are allowed also after ‘`\noalign{...}`’.
    ///
    /// §1314
    pub fn no_align_error(&mut self) -> Result<(), Exit> {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
        self.printer.print(1520, &mut self.equivalents, &mut self.strings);
        self.printer.print_esc(StrNumber(597), &mut self.equivalents, &mut self.strings);
        self.errors.help_ptr = 2;
        self.errors.help_line[1] = StrNumber(1528);
        self.errors.help_line[0] = StrNumber(1529);
        self.error()?;
        Ok(())
    }

    /// §1314
    pub fn omit_error(&mut self) -> Result<(), Exit> {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
        self.printer.print(1520, &mut self.equivalents, &mut self.strings);
        self.printer.print_esc(StrNumber(600), &mut self.equivalents, &mut self.strings);
        self.errors.help_ptr = 2;
        self.errors.help_line[1] = StrNumber(1530);
        self.errors.help_line[0] = StrNumber(1529);
        self.error()?;
        Ok(())
    }

    /// An [`align_group`] code is supposed to remain on the [`save_stack`]
    /// during an entire alignment, until [`fin_align`] removes it.
    ///
    /// A devious user might force an [`endv`] command to occur just about anywhere;
    /// we must defeat such hacks.
    ///
    /// §1316
    ///
    /// [`align_group`]: crate::equivalents::groups::ALIGN_GROUP
    /// [`endv`]: crate::commands::ENDV
    /// [`fin_align`]: crate::Tex::fin_align
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    pub fn do_endv(&mut self) -> Result<(), Exit> {
        self.input.base_ptr = self.input.input_ptr;
        self.input.input_stack[self.input.base_ptr as usize] = self.input.cur_input;
        while self.input.input_stack[self.input.base_ptr as usize].index_field
            != V_TEMPLATE.0
            && self.input.input_stack[self.input.base_ptr as usize].loc_field == 0
            && self.input.input_stack[self.input.base_ptr as usize].state_field
                == TOKEN_LIST
        {
            self.input.base_ptr -= 1;
        }
        if self.input.input_stack[self.input.base_ptr as usize].index_field
            != V_TEMPLATE.0
            || self.input.input_stack[self.input.base_ptr as usize].loc_field != 0
            || self.input.input_stack[self.input.base_ptr as usize].state_field
                != TOKEN_LIST
        {
            return Err(Exit::FatalError(StrNumber(671)));
        }
        if self.groups.cur_group == ALIGN_GROUP {
            self.end_graf()?;
            if self.fin_col()? {
                self.fin_row()?;
            }
        } else {
            self.off_save()?;
        };
        Ok(())
    }

    /// §1320
    pub fn cs_error(&mut self) -> Result<(), Exit> {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
        self.printer.print(922, &mut self.equivalents, &mut self.strings);
        self.printer.print_esc(StrNumber(573), &mut self.equivalents, &mut self.strings);
        self.errors.help_ptr = 1;
        self.errors.help_line[0] = StrNumber(1532);
        self.error()?;
        Ok(())
    }

    /// §1253
    pub fn handle_right_brace(&mut self) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut d: Scaled = Scaled(0);
        let mut f: i32 = 0;
        match self.groups.cur_group {
            SIMPLE_GROUP => {
                self.unsave()?;
            }
            BOTTOM_LEVEL => {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(1447, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(1448);
                self.errors.help_line[0] = StrNumber(1449);
                self.error()?;
            }
            SEMI_SIMPLE_GROUP | MATH_SHIFT_GROUP | MATH_LEFT_GROUP => {
                self.extra_right_brace()?;
            }
            HBOX_GROUP => {
                self.package(0)?;
            }
            ADJUSTED_HBOX_GROUP => {
                self.packing.adjust_tail = Pointer(4999994);
                self.packing.pre_adjust_tail = Pointer(4999985);
                self.package(0)?;
            }
            VBOX_GROUP => {
                self.end_graf()?;
                self.package(0)?;
            }
            VTOP_GROUP => {
                self.end_graf()?;
                self.package(VTOP_CODE)?;
            }
            INSERT_GROUP => {
                self.end_graf()?;
                q = self.equivalents.split_top_skip();
                self.memory.set_glue_ref_count(q, self.memory.glue_ref_count(q) + 1);
                d = self.equivalents.split_max_depth();
                f = self.equivalents.floating_penalty();
                self.unsave()?;
                self.groups.save_ptr -= 2;
                p = self
                    .vpackage(
                        self.memory.link(self.modes.head()),
                        Scaled(0),
                        ADDITIONAL,
                        Scaled(1073741823),
                    )?;
                self.modes.pop_nest(&mut self.memory);
                if self.groups.saved(0) < 255 {
                    self.modes.prev_tail = self.modes.tail();
                    let t0 = self.get_node(INS_NODE_SIZE)?;
                    self.memory.set_link(self.modes.tail(), t0);
                    self.modes.set_tail(self.memory.link(self.modes.tail()));
                    self.memory.set_type(self.modes.tail(), INS_NODE);
                    self.memory.set_subtype(self.modes.tail(), self.groups.saved(0));
                    self.memory
                        .set_height(
                            self.modes.tail(),
                            self.memory.height(p) + self.memory.depth(p),
                        );
                    self.memory.set_ins_ptr(self.modes.tail(), self.memory.list_ptr(p));
                    self.memory.set_split_top_ptr(self.modes.tail(), q);
                    self.memory.set_depth(self.modes.tail(), d);
                    self.memory.set_float_cost(self.modes.tail(), f);
                } else {
                    self.modes.prev_tail = self.modes.tail();
                    let t1 = self.get_node(SMALL_NODE_SIZE)?;
                    self.memory.set_link(self.modes.tail(), t1);
                    self.modes.set_tail(self.memory.link(self.modes.tail()));
                    self.memory.set_type(self.modes.tail(), ADJUST_NODE);
                    self.memory.set_subtype(self.modes.tail(), self.groups.saved(1));
                    self.memory
                        .set_adjust_ptr(self.modes.tail(), self.memory.list_ptr(p));
                    self.memory.delete_glue_ref(q);
                };
                self.memory.free_node(p, BOX_NODE_SIZE);
                if self.modes.nest_ptr == 0 {
                    self.build_page()?;
                }
            }
            OUTPUT_GROUP => {
                if self.input.loc() != 0
                    || self.input.token_type() != OUTPUT_TEXT
                        && self.input.token_type() != BACKED_UP
                {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1414, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 2;
                    self.errors.help_line[1] = StrNumber(1415);
                    self.errors.help_line[0] = StrNumber(1416);
                    self.error()?;
                    loop {
                        self.get_token()?;
                        if self.input.loc() == 0 {
                            break;
                        }
                    };
                }
                self.end_token_list()?;
                self.end_graf()?;
                self.unsave()?;
                self.page.output_active = false;
                self.page.insert_penalties = 0;
                if self.equivalents.box_(255) != 0 {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(264),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1417, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_esc(
                            StrNumber(424),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(255, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 3;
                    self.errors.help_line[2] = StrNumber(1418);
                    self.errors.help_line[1] = StrNumber(1419);
                    self.errors.help_line[0] = StrNumber(1420);
                    self.box_error(255)?;
                }
                if self.modes.tail() != self.modes.head() {
                    self.memory
                        .set_link(
                            self.page.page_tail,
                            self.memory.link(self.modes.head()),
                        );
                    self.page.page_tail = self.modes.tail();
                }
                if self.memory.link(Pointer(4999997)) != 0 {
                    if self.memory.link(Pointer(4999998)) == 0 {
                        self.modes.set_contrib_tail(self.page.page_tail);
                    }
                    self.memory
                        .set_link(
                            self.page.page_tail,
                            self.memory.link(Pointer(4999998)),
                        );
                    self.memory
                        .set_link(Pointer(4999998), self.memory.link(Pointer(4999997)));
                    self.memory.set_link(Pointer(4999997), Pointer(0));
                    self.page.page_tail = Pointer(4999997);
                }
                self.memory.flush_node_list(self.etex.page_disc())?;
                self.etex.set_page_disc(Pointer(0));
                self.modes.pop_nest(&mut self.memory);
                self.build_page()?;
            }
            DISC_GROUP => {
                self.build_discretionary()?;
            }
            ALIGN_GROUP => {
                self.back_input()?;
                self.input.cur_tok = 619610;
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
                self.printer.print(701, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(
                        StrNumber(1298),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print(702, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = StrNumber(1531);
                self.ins_error()?;
            }
            NO_ALIGN_GROUP => {
                self.end_graf()?;
                self.unsave()?;
                self.align_peek()?;
            }
            VCENTER_GROUP => {
                self.end_graf()?;
                self.unsave()?;
                self.groups.save_ptr -= 2;
                p = self
                    .vpackage(
                        self.memory.link(self.modes.head()),
                        Scaled(self.groups.saved(1)),
                        self.groups.saved(0),
                        Scaled(1073741823),
                    )?;
                self.modes.pop_nest(&mut self.memory);
                self.modes.prev_tail = self.modes.tail();
                let t2 = self.new_noad()?;
                self.memory.set_link(self.modes.tail(), t2);
                self.modes.set_tail(self.memory.link(self.modes.tail()));
                self.memory.set_type(self.modes.tail(), VCENTER_NOAD);
                self.memory.set_link(self.modes.tail() + 1, Pointer(SUB_BOX));
                self.memory.set_info(self.modes.tail() + 1, p.0);
            }
            MATH_CHOICE_GROUP => {
                self.build_choices()?;
            }
            MATH_GROUP => {
                self.unsave()?;
                self.groups.save_ptr -= 1;
                self.memory.set_link(Pointer(self.groups.saved(0)), Pointer(SUB_MLIST));
                p = self.memory.fin_mlist(Pointer(0), &mut self.modes)?;
                self.memory.set_info(Pointer(self.groups.saved(0)), p.0);
                if p != 0 {
                    if self.memory.link(p) == 0 {
                        if self.memory.type_(p) == ORD_NOAD {
                            if self.memory.link(p + 3) == EMPTY {
                                if self.memory.link(p + 2) == EMPTY {
                                    self.memory.mem[self.groups.saved(0) as usize].hh = self
                                        .memory
                                        .mem[(p + 1).index()]
                                        .hh;
                                    self.memory.free_node(p, NOAD_SIZE);
                                }
                            }
                        } else if self.memory.type_(p) == ACCENT_NOAD {
                            if self.groups.saved(0) == (self.modes.tail() + 1).0 {
                                if self.memory.type_(self.modes.tail()) == ORD_NOAD {
                                    q = self.modes.head();
                                    while self.memory.link(q) != self.modes.tail() {
                                        q = self.memory.link(q);
                                    }
                                    self.memory.set_link(q, p);
                                    self.memory.free_node(self.modes.tail(), NOAD_SIZE);
                                    self.modes.set_tail(p);
                                }
                            }
                        }
                    }
                }
            }
            _ => {
                return Err(Exit::Confusion(StrNumber(1450)));
            }
        };
        Ok(())
    }
}
