//! Part 47: Building boxes and lists
//!
//! # §1240
//!
//! The most important parts of `main_control` are concerned with TeX’s
//! chief mission of box-making. We need to control the activities that put
//! entries on vlists and hlists, as well as the activities that convert
//! those lists into boxes. All of the necessary machinery has already been
//! developed; it remains for us to “push the buttons” at the right times.
//!
//! # §1241
//!
//! As an introduction to these routines, let’s consider one of the simplest
//! cases: What happens when ‘`\hrule`’ occurs in vertical mode, or
//! ‘`\vrule`’ in horizontal mode or math mode? The code in `main_control`
//! is short, since the `scan_rule_spec` routine already does most of what is
//! required; thus, there is no need for a special action procedure.
//!
//! Note that baselineskip calculations are disabled after a rule in vertical
//! mode, by setting `prev_depth:=pdf_ignored_dimen`.
//!
//! # §1242
//!
//! The processing of things like `\hskip` and `\vskip` is slightly
//! more complicated. But the code in `main_control` is very short, since
//! it simply calls on the action routine `append_glue`. Similarly, `\kern`
//! activates `append_kern`.
//!
//! # §1243
//!
//! The `hskip` and `vskip` command codes are used for control sequences
//! like `\hss` and `\vfil` as well as for `\hskip` and `\vskip`.
//! The difference is in the value of `cur_chr`.
//!
//! # §1247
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
//! # §1248
//!
//! If a left brace occurs in the middle of a page or paragraph, it simply
//! introduces a new level of grouping, and the matching right brace will not have
//! such a drastic effect. Such grouping affects neither the mode nor the
//! current list.
//!
//! # §1250
//!
//! At this point, `link(temp_head)=p`, a pointer to an empty one-word node.
//!
//! # §1252
//!
//! The routine for a `right_brace` character branches into many subcases,
//! since a variety of things may happen, depending on `cur_group`. Some
//! types of groups are not supposed to be ended by a right brace; error
//! messages are given in hopes of pinpointing the problem. Most branches
//! of this routine will be filled in later, when we are ready to understand
//! them; meanwhile, we must prepare ourselves to deal with such errors.
//!
//! # §1256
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
//! The first problem is solved by putting a “context code” on the `save_stack`,
//! just below the two entries that give the dimensions produced by `scan_spec`.
//! The context code is either a (signed) shift amount, or it is a large
//! integer `>=box_flag`, where `box_flag=`. Codes `box_flag` through
//! `global_box_flag-1` represent ‘`\setbox0`’ through ‘`\setbox32767`’;
//! codes `global_box_flag` through `ship_out_flag-1` represent
//! ‘`\global\setbox0`’ through ‘`\global\setbox32767`’;
//! code `ship_out_flag` represents ‘`\shipout`’; and codes `leader_flag`
//! through `leader_flag+2` represent ‘`\leaders`’, ‘`\cleaders`’,
//! and ‘`\xleaders`’.
//!
//! The second problem is solved by giving the command code `make_box` to all
//! control sequences that produce a box, and by using the following `chr_code`
//! values to distinguish between them: `box_code`, `copy_code`, `last_box_code`,
//! `vsplit_code`, `vtop_code`, `vtop_code+vmode`, and `vtop_code+hmode`, where
//! the latter two are used to denote `\vbox` and `\hbox`, respectively.
//!
//! # §1258
//!
//! Constructions that require a box are started by calling `scan_box` with
//! a specified context code. The `scan_box` routine verifies
//! that a `make_box` command comes next and then it calls `begin_box`.
//!
//! # §1259
//!
//! The global variable `cur_box` will point to a newly made box. If the box
//! is void, we will have `cur_box=null`. Otherwise we will have
//! `type(cur_box)=hlist_node` or `vlist_node` or `rule_node`; the `rule_node`
//! case can occur only with leaders.
//!
//! # §1261
//!
//! The global variable `adjust_tail` will be non-null if and only if the
//! current box might include adjustments that should be appended to the
//! current vertical list.
//!
//! # §1265
//!
//! Note that the condition `not is_char_node(tail)` implies that `head<>tail`,
//! since `head` is a one-word node.
//!
//! # §1267
//!
//! Here we deal with things like ‘`\vsplit 13 to 100pt`’.
//!
//! # §1268
//!
//! Here is where we enter restricted horizontal mode or internal vertical
//! mode, in order to make a box.
//!
//! # §1270
//!
//! When the right brace occurs at the end of an `\hbox` or `\vbox` or
//! `\vtop` construction, the `package` routine comes into action. We might
//! also have to finish a paragraph that hasn’t ended.
//!
//! # §1272
//!
//! The height of a ‘`\vtop`’ box is inherited from the first item on its list,
//! if that item is an `hlist_node`, `vlist_node`, or `rule_node`; otherwise
//! the `\vtop` height is zero.
//!
//! # §1273
//!
//! Here is a really small patch to add a new primitive called
//! `\quitvmode`. In vertical modes, it is identical to `\indent`,
//! but in horizontal and math modes it is really a no-op (as opposed to
//! `\indent`, which executes the `indent_in_hmode` procedure).
//!
//! A paragraph begins when horizontal-mode material occurs in vertical mode,
//! or when the paragraph is explicitly started by ‘`\quitvmode`’,
//! ‘`\indent`’ or ‘`\noindent`’.
//!
//! # §1279
//!
//! A paragraph ends when a `par_end` command is sensed, or when we are in
//! horizontal mode when reaching the right brace of vertical-mode routines
//! like `\vbox`, `\insert`, or `\output`.
//!
//! # §1282
//!
//! Insertion and adjustment and mark nodes are constructed by the following
//! pieces of the program.
//!
//! # §1287
//!
//! Penalty nodes get into a list via the `break_penalty` command.
//!
//! # §1289
//!
//! The `remove_item` command removes a penalty, kern, or glue node if it
//! appears at the tail of the current list, using a brute-force linear scan.
//! Like `\lastbox`, this command is not allowed in vertical mode (except
//! internal vertical mode), since the current list in vertical mode is sent
//! to the page builder.  But if we happen to be able to implement it in
//! vertical mode, we do.
//!
//! # §1294
//!
//! The `un_hbox` and `un_vbox` commands unwrap one of the 256 current boxes.
//!
//! # §1297
//!
//! Italic corrections are converted to kern nodes when the `ital_corr` command
//! follows a character. In math mode the same effect is achieved by appending
//! a kern of zero here, since italic corrections are supplied later.
//!
//! # §1299
//!
//! Discretionary nodes are easy in the common case ‘`\-`’, but in the
//! general case we must process three braces full of items.
//!
//! # §1303
//!
//! The three discretionary lists are constructed somewhat as if they were
//! hboxes. A subroutine called `build_discretionary` handles the transitions.
//! (This is sort of fun.)
//!
//! # §1306
//!
//! During this loop, `p=link(q)` and there are `n` items preceding `p`.
//!
//! # §1307
//!
//! We need only one more thing to complete the horizontal mode routines, namely
//! the `\accent` primitive.
//!
//! # §1310
//!
//! The kern nodes appended here must be distinguished from other kerns, lest
//! they be wiped away by the hyphenation algorithm or by a previous line break.
//!
//! The two kerns are computed with (machine-dependent) `real` arithmetic, but
//! their sum is machine-independent; the net effect is machine-independent,
//! because the user cannot remove these nodes nor access them via `\lastkern`.
//!
//! # §1311
//!
//! When ‘`\cr`’ or ‘`\span`’ or a tab mark comes through the scanner
//! into `main_control`, it might be that the user has foolishly inserted
//! one of them into something that has nothing to do with alignment. But it is
//! far more likely that a left brace or right brace has been omitted, since
//! `get_next` takes actions appropriate to alignment only when ‘`\cr`’
//! or ‘`\span`’ or tab marks occur with `align_state=0`. The following
//! program attempts to make an appropriate recovery.
//!
//! # §1315
//!
//! We’ve now covered most of the abuses of `\halign` and `\valign`.
//! Let’s take a look at what happens when they are used correctly.
//!
//! # §1319
//!
//! Finally, `\endcsname` is not supposed to get through to `main_control`.
use super::*;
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
impl Tex {
    /// All the work relating to glue creation has been relegated to the
    /// following subroutine. It does not call `build_page`, because it is
    /// used in at least one place where that would be a mistake.
    ///
    /// §1245
    pub fn append_glue(&mut self) {
        let mut s: i32 = 0;
        s = self.cur_chr;
        match s {
            FIL_CODE => {
                self.cur_val = 4;
            }
            FILL_CODE => {
                self.cur_val = 8;
            }
            SS_CODE => {
                self.cur_val = 12;
            }
            FIL_NEG_CODE => {
                self.cur_val = 16;
            }
            SKIP_CODE => {
                self.scan_glue(GLUE_VAL);
            }
            MSKIP_CODE => {
                self.scan_glue(MU_VAL);
            }
            _ => {}
        };
        self.prev_tail = self.tail();
        let t0 = self.new_glue(self.cur_val);
        self.set_link(self.tail(), t0);
        self.set_tail(self.link(self.tail()));
        if s >= SKIP_CODE {
            self.set_glue_ref_count(
                self.cur_val,
                self.glue_ref_count(self.cur_val) - 1,
            );
            if s > SKIP_CODE {
                self.set_subtype(self.tail(), MU_GLUE);
            }
        }
    }
    /// §1246
    pub fn append_kern(&mut self) {
        let mut s: i32 = 0;
        s = self.cur_chr;
        self.scan_dimen(s == MU_GLUE, false, false);
        self.prev_tail = self.tail();
        let t0 = self.new_kern(self.cur_val);
        self.set_link(self.tail(), t0);
        self.set_tail(self.link(self.tail()));
        self.set_subtype(self.tail(), s);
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
    pub fn off_save(&mut self) {
        let mut p: i32 = 0;
        if self.cur_group == BOTTOM_LEVEL {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(922);
            self.print_cmd_chr(self.cur_cmd, self.cur_chr);
            self.help_ptr = 1;
            self.help_line[0] = 1446;
            self.error();
        } else {
            self.back_input();
            p = self.get_avail();
            self.set_link(4999996, p);
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(701);
            match self.cur_group {
                SEMI_SIMPLE_GROUP => {
                    self.set_info(p, 619611);
                    self.print_esc(584);
                }
                MATH_SHIFT_GROUP => {
                    self.set_info(p, 804);
                    self.print_char(36);
                }
                MATH_LEFT_GROUP => {
                    self.set_info(p, 619612);
                    let t0 = self.get_avail();
                    self.set_link(p, t0);
                    p = self.link(p);
                    self.set_info(p, 3118);
                    self.print_esc(1445);
                }
                _ => {
                    self.set_info(p, 637);
                    self.print_char(125);
                }
            };
            self.print(702);
            self.begin_token_list(self.link(4999996), INSERTED);
            self.help_ptr = 5;
            self.help_line[4] = 1440;
            self.help_line[3] = 1441;
            self.help_line[2] = 1442;
            self.help_line[1] = 1443;
            self.help_line[0] = 1444;
            self.error();
        };
    }
    /// §1254
    pub fn extra_right_brace(&mut self) {
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(264);
        self.print(1451);
        match self.cur_group {
            SEMI_SIMPLE_GROUP => {
                self.print_esc(584);
            }
            MATH_SHIFT_GROUP => {
                self.print_char(36);
            }
            MATH_LEFT_GROUP => {
                self.print_esc(1275);
            }
            _ => {}
        };
        self.help_ptr = 5;
        self.help_line[4] = 1452;
        self.help_line[3] = 1453;
        self.help_line[2] = 1454;
        self.help_line[1] = 1455;
        self.help_line[0] = 1456;
        self.error();
        self.align_state += 1;
    }
    /// Here is where we clear the parameters that are supposed to revert to their
    /// default values after every paragraph and when internal vertical mode is entered.
    ///
    /// §1255
    pub fn normal_paragraph(&mut self) {
        if self.looseness() != 0 {
            self.eq_word_define(629037, 0);
        }
        if self.hang_indent() != 0 {
            self.eq_word_define(629650, 0);
        }
        if self.hang_after() != 1 {
            self.eq_word_define(629059, 1);
        }
        if self.par_shape_ptr() != 0 {
            self.eq_define(PAR_SHAPE_LOC, SHAPE_REF, 0);
        }
        if self.inter_line_penalties_ptr() != 0 {
            self.eq_define(INTER_LINE_PENALTIES_LOC, SHAPE_REF, 0);
        }
    }
    /// The `box_end` procedure does the right thing with `cur_box`, if
    /// `box_context` represents the context as explained above.
    ///
    /// §1260
    pub fn box_end(&mut self, mut box_context: i32) {
        let mut p: i32 = 0;
        let mut a: i32 = 0;
        if box_context < 1073741824 {
            if self.cur_box != 0 {
                self.set_shift_amount(self.cur_box, box_context);
                if (self.mode()).abs() == VMODE {
                    if self.pre_adjust_tail != 0 {
                        if 4999985 != self.pre_adjust_tail {
                            self.set_link(self.tail(), self.link(4999985));
                            self.set_tail(self.pre_adjust_tail);
                        }
                        self.pre_adjust_tail = 0;
                    }
                    self.append_to_vlist(self.cur_box);
                    if self.adjust_tail != 0 {
                        if 4999994 != self.adjust_tail {
                            self.set_link(self.tail(), self.link(4999994));
                            self.set_tail(self.adjust_tail);
                        }
                        self.adjust_tail = 0;
                    }
                    if self.mode() > 0 {
                        self.build_page();
                    }
                } else {
                    if (self.mode()).abs() == HMODE {
                        self.set_space_factor(1000);
                    } else {
                        p = self.new_noad();
                        self.set_link(p + 1, SUB_BOX);
                        self.set_info(p + 1, self.cur_box);
                        self.cur_box = p;
                    };
                    self.set_link(self.tail(), self.cur_box);
                    self.set_tail(self.cur_box);
                };
            }
        } else if box_context < 1073807360 {
            if box_context < 1073774592 {
                self.cur_val = box_context - 1073741824;
                a = 0;
            } else {
                self.cur_val = box_context - 1073774592;
                a = 4;
            };
            if self.cur_val < 256 {
                if a >= 4 {
                    self.geq_define(BOX_BASE + self.cur_val, BOX_REF, self.cur_box);
                } else {
                    self.eq_define(BOX_BASE + self.cur_val, BOX_REF, self.cur_box);
                };
            } else {
                self.find_sa_element(4, self.cur_val, true);
                if a >= 4 {
                    self.gsa_def(self.cur_ptr, self.cur_box);
                } else {
                    self.sa_def(self.cur_ptr, self.cur_box);
                };
            };
        } else if self.cur_box != 0 {
            if box_context > 1073807360 {
                loop {
                    self.get_x_token();
                    if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                        break;
                    }
                };
                if self.cur_cmd == HSKIP && (self.mode()).abs() != VMODE
                    || self.cur_cmd == VSKIP && (self.mode()).abs() == VMODE
                {
                    self.append_glue();
                    self.set_subtype(self.tail(), box_context - 1073807261);
                    self.set_rlink(self.tail(), self.cur_box);
                } else {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1469);
                    self.help_ptr = 3;
                    self.help_line[2] = 1470;
                    self.help_line[1] = 1471;
                    self.help_line[0] = 1472;
                    self.back_error();
                    self.flush_node_list(self.cur_box);
                };
            } else {
                self.ship_out(self.cur_box);
            };
        }
    }
    /// Now that we can see what eventually happens to boxes, we can consider
    /// the first steps in their creation. The `begin_box` routine is called when
    /// `box_context` is a context specification, `cur_chr` specifies the type of
    /// box desired, and `cur_cmd=make_box`.
    ///
    /// §1264
    pub fn begin_box(&mut self, mut box_context: i32) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut fm: bool = false;
        let mut tx: i32 = 0;
        let mut m: i32 = 0;
        let mut k: i32 = 0;
        let mut n: i32 = 0;
        match self.cur_chr {
            BOX_CODE => {
                self.scan_register_num();
                if self.cur_val < 256 {
                    self.cur_box = self.box_(self.cur_val);
                } else {
                    self.find_sa_element(4, self.cur_val, false);
                    if self.cur_ptr == 0 {
                        self.cur_box = 0;
                    } else {
                        self.cur_box = self.sa_ptr(self.cur_ptr);
                    };
                };
                if self.cur_val < 256 {
                    self.set_box(self.cur_val, 0);
                } else {
                    self.find_sa_element(4, self.cur_val, false);
                    if self.cur_ptr != 0 {
                        self.set_sa_ptr(self.cur_ptr, 0);
                        self.set_sa_ref(self.cur_ptr, self.sa_ref(self.cur_ptr) + 1);
                        self.delete_sa_ref(self.cur_ptr);
                    }
                };
            }
            COPY_CODE => {
                self.scan_register_num();
                if self.cur_val < 256 {
                    q = self.box_(self.cur_val);
                } else {
                    self.find_sa_element(4, self.cur_val, false);
                    if self.cur_ptr == 0 {
                        q = 0;
                    } else {
                        q = self.sa_ptr(self.cur_ptr);
                    };
                };
                self.cur_box = self.copy_node_list(q);
            }
            LAST_BOX_CODE => {
                self.cur_box = 0;
                if (self.mode()).abs() == MMODE {
                    self.you_cant();
                    self.help_ptr = 1;
                    self.help_line[0] = 1474;
                    self.error();
                } else if self.mode() == VMODE && self.head() == self.tail() {
                    self.you_cant();
                    self.help_ptr = 2;
                    self.help_line[1] = 1475;
                    self.help_line[0] = 1476;
                    self.error();
                } else {
                    'l30: {
                        tx = self.tail();
                        if !self.is_char_node(tx) {
                            if self.type_(tx) == MATH_NODE
                                && self.subtype(tx) == END_M_CODE
                            {
                                r = self.head();
                                loop {
                                    q = r;
                                    r = self.link(q);
                                    if r == tx {
                                        break;
                                    }
                                };
                                tx = q;
                            }
                        }
                        if !self.is_char_node(tx) {
                            if self.type_(tx) == HLIST_NODE
                                || self.type_(tx) == VLIST_NODE
                            {
                                q = self.head();
                                p = 0;
                                loop {
                                    r = p;
                                    p = q;
                                    fm = false;
                                    if !self.is_char_node(q) {
                                        if self.type_(q) == DISC_NODE {
                                            for i0 in 1..=self.subtype(q) {
                                                m = i0;
                                                p = self.link(p);
                                            }
                                            if p == tx {
                                                break 'l30;
                                            }
                                        } else if self.type_(q) == MATH_NODE
                                            && self.subtype(q) == BEGIN_M_CODE
                                        {
                                            fm = true;
                                        }
                                    }
                                    q = self.link(p);
                                    if q == tx {
                                        break;
                                    }
                                };
                                q = self.link(tx);
                                self.set_link(p, q);
                                self.set_link(tx, 0);
                                if q == 0 {
                                    if fm {
                                        self.confusion(1473);
                                    } else {
                                        self.set_tail(p);
                                    };
                                } else if fm {
                                    self.set_tail(r);
                                    self.set_link(r, 0);
                                    self.flush_node_list(p);
                                }
                                self.cur_box = tx;
                                self.set_shift_amount(self.cur_box, 0);
                            }
                        }
                    };
                };
            }
            VSPLIT_CODE => {
                self.scan_register_num();
                n = self.cur_val;
                if !self.scan_keyword(1234) {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1477);
                    self.help_ptr = 2;
                    self.help_line[1] = 1478;
                    self.help_line[0] = 1479;
                    self.error();
                }
                self.scan_dimen(false, false, false);
                self.cur_box = self.vsplit(n, self.cur_val);
            }
            _ => {
                k = self.cur_chr - VTOP_CODE;
                self.set_saved(0, box_context);
                if k == HMODE {
                    if box_context < 1073741824 && (self.mode()).abs() == VMODE {
                        self.scan_spec(ADJUSTED_HBOX_GROUP, true);
                    } else {
                        self.scan_spec(HBOX_GROUP, true);
                    };
                } else {
                    if k == VMODE {
                        self.scan_spec(VBOX_GROUP, true);
                    } else {
                        self.scan_spec(VTOP_GROUP, true);
                        k = VMODE;
                    };
                    self.normal_paragraph();
                };
                self.push_nest();
                self.set_mode(-k);
                if k == VMODE {
                    self.set_prev_depth(self.pdf_ignored_dimen());
                    if self.every_vbox() != 0 {
                        self.begin_token_list(self.every_vbox(), EVERY_VBOX_TEXT);
                    }
                } else {
                    self.set_space_factor(1000);
                    if self.every_hbox() != 0 {
                        self.begin_token_list(self.every_hbox(), EVERY_HBOX_TEXT);
                    }
                };
                return;
            }
        };
        self.box_end(box_context);
    }
    /// The next input should specify a box or perhaps a rule.
    ///
    /// §1269
    pub fn scan_box(&mut self, mut box_context: i32) {
        loop {
            self.get_x_token();
            if self.cur_cmd != SPACER && self.cur_cmd != RELAX {
                break;
            }
        };
        if self.cur_cmd == MAKE_BOX {
            self.begin_box(box_context);
        } else if box_context >= 1073807361
            && (self.cur_cmd == HRULE || self.cur_cmd == VRULE)
        {
            self.cur_box = self.scan_rule_spec();
            self.box_end(box_context);
        } else {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1480);
            self.help_ptr = 3;
            self.help_line[2] = 1481;
            self.help_line[1] = 1482;
            self.help_line[0] = 1483;
            self.back_error();
        };
    }
    /// §1271
    pub fn package(&mut self, mut c: i32) {
        let mut h: i32 = 0;
        let mut p: i32 = 0;
        let mut d: i32 = 0;
        d = self.box_max_depth();
        self.unsave();
        self.save_ptr -= 3;
        if self.mode() == -104 {
            self.cur_box = self
                .hpack(self.link(self.head()), self.saved(2), self.saved(1));
        } else {
            self.cur_box = self
                .vpackage(self.link(self.head()), self.saved(2), self.saved(1), d);
            if c == VTOP_CODE {
                h = 0;
                p = self.list_ptr(self.cur_box);
                if p != 0 {
                    if self.type_(p) <= RULE_NODE {
                        h = self.height(p);
                    }
                }
                self.set_depth(
                    self.cur_box,
                    self.depth(self.cur_box) - h + self.height(self.cur_box),
                );
                self.set_height(self.cur_box, h);
            }
        };
        self.pop_nest();
        self.box_end(self.saved(0));
    }
    /// §1276
    pub fn norm_min(&mut self, mut h: i32) -> i32 {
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
    /// §1276
    pub fn new_graf(&mut self, mut indented: bool) {
        self.set_prev_graf(0);
        if self.mode() == VMODE || self.head() != self.tail() {
            self.prev_tail = self.tail();
            let t0 = self.new_param_glue(PAR_SKIP_CODE);
            self.set_link(self.tail(), t0);
            self.set_tail(self.link(self.tail()));
        }
        self.push_nest();
        self.set_mode(HMODE);
        self.set_space_factor(1000);
        if self.language() <= 0 {
            self.cur_lang = 0;
        } else if self.language() > 255 {
            self.cur_lang = 0;
        } else {
            self.cur_lang = self.language();
        };
        self.set_clang(self.cur_lang);
        let t1 = (self.norm_min(self.left_hyphen_min()) * 64
            + self.norm_min(self.right_hyphen_min())) * 65536 + self.cur_lang;
        self.set_prev_graf(t1);
        if indented {
            let t2 = self.new_null_box();
            self.set_tail(t2);
            self.set_link(self.head(), self.tail());
            self.set_width(self.tail(), self.par_indent());
        }
        if self.every_par() != 0 {
            self.begin_token_list(self.every_par(), EVERY_PAR_TEXT);
        }
        if self.nest_ptr == 1 {
            self.build_page();
        }
    }
    /// §1278
    pub fn indent_in_hmode(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        if self.cur_chr > 0 {
            p = self.new_null_box();
            self.set_width(p, self.par_indent());
            if (self.mode()).abs() == HMODE {
                self.set_space_factor(1000);
            } else {
                q = self.new_noad();
                self.set_link(q + 1, SUB_BOX);
                self.set_info(q + 1, p);
                p = q;
            };
            self.prev_tail = self.tail();
            self.set_link(self.tail(), p);
            self.set_tail(self.link(self.tail()));
        }
    }
    /// §1280
    pub fn head_for_vmode(&mut self) {
        if self.mode() < 0 {
            if self.cur_cmd != HRULE {
                self.off_save();
            } else {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(775);
                self.print_esc(591);
                self.print(1487);
                self.help_ptr = 2;
                self.help_line[1] = 1488;
                self.help_line[0] = 1489;
                self.error();
            };
        } else {
            self.back_input();
            self.cur_tok = self.par_token;
            self.back_input();
            self.set_token_type(INSERTED);
        };
    }
    /// §1281
    pub fn end_graf(&mut self) {
        if self.mode() == HMODE {
            if self.head() == self.tail() {
                self.pop_nest();
            } else {
                self.line_break(false);
            };
            if self.lr_save() != 0 {
                self.flush_list(self.lr_save());
                self.set_lr_save(0);
            }
            self.normal_paragraph();
            self.error_count = 0;
        }
    }
    /// §1284
    pub fn begin_insert_or_adjust(&mut self) {
        if self.cur_cmd == VADJUST {
            self.cur_val = 255;
        } else {
            self.scan_eight_bit_int();
            if self.cur_val == 255 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1490);
                self.print_esc(339);
                self.print_int(255);
                self.help_ptr = 1;
                self.help_line[0] = 1491;
                self.error();
                self.cur_val = 0;
            }
        };
        self.set_saved(0, self.cur_val);
        if self.cur_cmd == VADJUST && self.scan_keyword(1492) {
            self.set_saved(1, 1);
        } else {
            self.set_saved(1, 0);
        };
        self.save_ptr += 2;
        self.new_save_level(INSERT_GROUP);
        self.scan_left_brace();
        self.normal_paragraph();
        self.push_nest();
        self.set_mode(-1);
        self.set_prev_depth(self.pdf_ignored_dimen());
    }
    /// §1286
    pub fn make_mark(&mut self) {
        let mut p: i32 = 0;
        let mut c: i32 = 0;
        if self.cur_chr == 0 {
            c = 0;
        } else {
            self.scan_register_num();
            c = self.cur_val;
        };
        p = self.scan_toks(false, true);
        p = self.get_node(SMALL_NODE_SIZE);
        self.set_mark_class(p, c);
        self.set_type(p, MARK_NODE);
        self.set_subtype(p, 0);
        self.set_mark_ptr(p, self.def_ref);
        self.set_link(self.tail(), p);
        self.set_tail(p);
    }
    /// §1288
    pub fn append_penalty(&mut self) {
        self.scan_int();
        self.prev_tail = self.tail();
        let t0 = self.new_penalty(self.cur_val);
        self.set_link(self.tail(), t0);
        self.set_tail(self.link(self.tail()));
        if self.mode() == VMODE {
            self.build_page();
        }
    }
    /// When `delete_last` is called, `cur_chr` is the `type` of node that
    /// will be deleted, if present.
    ///
    /// §1290
    pub fn delete_last(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut fm: bool = false;
        let mut tx: i32 = 0;
        let mut m: i32 = 0;
        if self.mode() == VMODE && self.tail() == self.head() {
            if self.cur_chr != GLUE_NODE || self.last_glue != 268435455 {
                self.you_cant();
                self.help_ptr = 2;
                self.help_line[1] = 1475;
                self.help_line[0] = 1493;
                if self.cur_chr == KERN_NODE {
                    self.help_line[0] = 1494;
                } else if self.cur_chr != GLUE_NODE {
                    self.help_line[0] = 1495;
                }
                self.error();
            }
        } else {
            tx = self.tail();
            if !self.is_char_node(tx) {
                if self.type_(tx) == MATH_NODE && self.subtype(tx) == END_M_CODE {
                    r = self.head();
                    loop {
                        q = r;
                        r = self.link(q);
                        if r == tx {
                            break;
                        }
                    };
                    tx = q;
                }
            }
            if !self.is_char_node(tx) {
                if self.type_(tx) == self.cur_chr {
                    q = self.head();
                    p = 0;
                    loop {
                        r = p;
                        p = q;
                        fm = false;
                        if !self.is_char_node(q) {
                            if self.type_(q) == DISC_NODE {
                                for i0 in 1..=self.subtype(q) {
                                    m = i0;
                                    p = self.link(p);
                                }
                                if p == tx {
                                    return;
                                }
                            } else if self.type_(q) == MATH_NODE
                                && self.subtype(q) == BEGIN_M_CODE
                            {
                                fm = true;
                            }
                        }
                        q = self.link(p);
                        if q == tx {
                            break;
                        }
                    };
                    q = self.link(tx);
                    self.set_link(p, q);
                    self.set_link(tx, 0);
                    if q == 0 {
                        if fm {
                            self.confusion(1473);
                        } else {
                            self.set_tail(p);
                        };
                    } else if fm {
                        self.set_tail(r);
                        self.set_link(r, 0);
                        self.flush_node_list(p);
                    }
                    self.flush_node_list(tx);
                }
            }
        };
    }
    /// §1295
    pub fn unpackage(&mut self) {
        let mut p: i32 = 0;
        let mut r: i32 = 0;
        let mut c: i32 = 0;
        'l30: {
            if self.cur_chr > COPY_CODE {
                self.set_link(
                    self.tail(),
                    self.disc_ptr[(self.cur_chr - 1) as usize],
                );
                self.disc_ptr[(self.cur_chr - 1) as usize] = 0;
                break 'l30;
            }
            c = self.cur_chr;
            self.scan_register_num();
            if self.cur_val < 256 {
                p = self.box_(self.cur_val);
            } else {
                self.find_sa_element(4, self.cur_val, false);
                if self.cur_ptr == 0 {
                    p = 0;
                } else {
                    p = self.sa_ptr(self.cur_ptr);
                };
            };
            if p == 0 {
                return;
            }
            if (self.mode()).abs() == MMODE
                || (self.mode()).abs() == VMODE && self.type_(p) != VLIST_NODE
                || (self.mode()).abs() == HMODE && self.type_(p) != HLIST_NODE
            {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1503);
                self.help_ptr = 3;
                self.help_line[2] = 1504;
                self.help_line[1] = 1505;
                self.help_line[0] = 1506;
                self.error();
                return;
            }
            if c == COPY_CODE {
                let t0 = self.copy_node_list(self.list_ptr(p));
                self.set_link(self.tail(), t0);
            } else {
                self.set_link(self.tail(), self.list_ptr(p));
                if self.cur_val < 256 {
                    self.set_box(self.cur_val, 0);
                } else {
                    self.find_sa_element(4, self.cur_val, false);
                    if self.cur_ptr != 0 {
                        self.set_sa_ptr(self.cur_ptr, 0);
                        self.set_sa_ref(self.cur_ptr, self.sa_ref(self.cur_ptr) + 1);
                        self.delete_sa_ref(self.cur_ptr);
                    }
                };
                self.free_node(p, BOX_NODE_SIZE);
            };
        };
        while self.link(self.tail()) != 0 {
            r = self.link(self.tail());
            if !self.is_char_node(r) && self.type_(r) == MARGIN_KERN_NODE {
                self.set_link(self.tail(), self.link(r));
                self.set_link(self.margin_char(r), self.avail);
                self.avail = self.margin_char(r);
                self.dyn_used -= 1;
                self.free_node(r, MARGIN_KERN_NODE_SIZE);
            }
            self.set_tail(self.link(self.tail()));
        }
    }
    /// §1298
    pub fn append_italic_correction(&mut self) {
        let mut p: i32 = 0;
        let mut f: i32 = 0;
        if self.tail() != self.head() {
            if self.is_char_node(self.tail()) {
                p = self.tail();
            } else if self.type_(self.tail()) == LIGATURE_NODE {
                p = self.tail() + 1;
            } else {
                return;
            };
            f = self.type_(p);
            self.prev_tail = self.tail();
            let t0 = self
                .new_kern(
                    self
                        .font_info[(self.italic_base[f as usize]
                            + self
                                .font_info[(self.char_base[f as usize] + self.subtype(p))
                                    as usize]
                                .qqqq_b2() / 4) as usize]
                        .int(),
                );
            self.set_link(self.tail(), t0);
            self.set_tail(self.link(self.tail()));
            self.set_subtype(self.tail(), EXPLICIT);
        }
    }
    /// The space factor does not change when we append a discretionary node,
    /// but it starts out as 1000 in the subsidiary lists.
    ///
    /// §1302
    pub fn append_discretionary(&mut self) {
        let mut c: i32 = 0;
        let mut app_kern: i32 = 0;
        let mut pre_kern: i32 = 0;
        let mut p: i32 = 0;
        let mut c_node: i32 = 0;
        self.prev_tail = self.tail();
        let t0 = self.new_disc();
        self.set_link(self.tail(), t0);
        self.set_tail(self.link(self.tail()));
        if self.cur_chr == 1 {
            c = self.hyphen_char[self.cur_font() as usize];
            if c >= 0 {
                if c < 256 {
                    pre_kern = self.get_auto_kern(self.cur_font(), 256, c);
                    app_kern = self.get_auto_kern(self.cur_font(), c, 256);
                    c_node = self.new_character(self.cur_font(), c);
                    if app_kern == 0 && pre_kern == 0 {
                        self.set_llink(self.tail(), c_node);
                    } else {
                        if pre_kern == 0 {
                            self.set_llink(self.tail(), c_node);
                        } else {
                            self.set_llink(self.tail(), pre_kern);
                            self.set_link(pre_kern, c_node);
                        };
                        if app_kern != 0 {
                            self.set_link(c_node, app_kern);
                        }
                    };
                }
            }
        } else {
            self.save_ptr += 1;
            self.set_saved(-1, 0);
            self.new_save_level(DISC_GROUP);
            self.scan_left_brace();
            self.push_nest();
            self.set_mode(-104);
            self.set_space_factor(1000);
        };
    }
    /// §1304
    pub fn build_discretionary(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut n: i32 = 0;
        self.unsave();
        q = self.head();
        p = self.link(q);
        n = 0;
        'l30: while p != 0 {
            if !self.is_char_node(p) {
                if self.type_(p) > RULE_NODE {
                    if self.type_(p) != KERN_NODE {
                        if self.type_(p) != LIGATURE_NODE {
                            if self.interaction == ERROR_STOP_MODE {}
                            self.print_nl(264);
                            self.print(1513);
                            self.help_ptr = 1;
                            self.help_line[0] = 1514;
                            self.error();
                            self.begin_diagnostic();
                            self.print_nl(1515);
                            self.show_box(p);
                            self.end_diagnostic(true);
                            self.flush_node_list(p);
                            self.set_link(q, 0);
                            break 'l30;
                        }
                    }
                }
            }
            q = p;
            p = self.link(q);
            n += 1;
        }
        p = self.link(self.head());
        self.pop_nest();
        match self.saved(-1) {
            0 => {
                self.set_llink(self.tail(), p);
            }
            1 => {
                self.set_rlink(self.tail(), p);
            }
            2 => {
                if n > 0 && (self.mode()).abs() == MMODE {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1507);
                    self.print_esc(360);
                    self.help_ptr = 2;
                    self.help_line[1] = 1508;
                    self.help_line[0] = 1509;
                    self.flush_node_list(p);
                    n = 0;
                    self.error();
                } else {
                    self.set_link(self.tail(), p);
                };
                if n <= MAX_QUARTERWORD {
                    self.set_subtype(self.tail(), n);
                } else {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1510);
                    self.help_ptr = 2;
                    self.help_line[1] = 1511;
                    self.help_line[0] = 1512;
                    self.error();
                };
                if n > 0 {
                    self.set_tail(q);
                }
                self.save_ptr -= 1;
                return;
            }
            _ => {}
        };
        self.set_saved(-1, self.saved(-1) + 1);
        self.new_save_level(DISC_GROUP);
        self.scan_left_brace();
        self.push_nest();
        self.set_mode(-104);
        self.set_space_factor(1000);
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
    pub fn make_accent(&mut self) {
        let mut s: f64 = 0.0;
        let mut t: f64 = 0.0;
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut f: i32 = 0;
        let mut a: i32 = 0;
        let mut h: i32 = 0;
        let mut x: i32 = 0;
        let mut w: i32 = 0;
        let mut delta: i32 = 0;
        let mut i: FourQuarters = zero();
        self.scan_char_num();
        f = self.cur_font();
        p = self.new_character(f, self.cur_val);
        if p != 0 {
            x = self
                .font_info[(X_HEIGHT_CODE + self.param_base[f as usize]) as usize]
                .int();
            s = self
                .font_info[(SLANT_CODE + self.param_base[f as usize]) as usize]
                .int() as f64 / 65536.0;
            a = self
                .font_info[(self.width_base[f as usize]
                    + self
                        .font_info[(self.char_base[f as usize] + self.subtype(p))
                            as usize]
                        .qqqq_b0()) as usize]
                .int();
            self.do_assignments();
            q = 0;
            f = self.cur_font();
            if self.cur_cmd == LETTER || self.cur_cmd == OTHER_CHAR
                || self.cur_cmd == CHAR_GIVEN
            {
                q = self.new_character(f, self.cur_chr);
            } else if self.cur_cmd == CHAR_NUM {
                self.scan_char_num();
                q = self.new_character(f, self.cur_val);
            } else {
                self.back_input();
            };
            if q != 0 {
                t = self
                    .font_info[(SLANT_CODE + self.param_base[f as usize]) as usize]
                    .int() as f64 / 65536.0;
                i = self
                    .font_info[(self.char_base[f as usize] + self.subtype(q))
                        as usize]
                    .qqqq();
                w = self
                    .font_info[(self.width_base[f as usize] + i.b0()) as usize]
                    .int();
                h = self
                    .font_info[(self.height_base[f as usize] + i.b1() / 16) as usize]
                    .int();
                if h != x {
                    p = self.hpack(p, 0, ADDITIONAL);
                    self.set_shift_amount(p, x - h);
                }
                delta = round((w - a) as f64 / 2.0 + h as f64 * t - x as f64 * s);
                r = self.new_kern(delta);
                self.set_subtype(r, ACC_KERN);
                self.set_link(self.tail(), r);
                self.set_link(r, p);
                let t0 = self.new_kern(-a - delta);
                self.set_tail(t0);
                self.set_subtype(self.tail(), ACC_KERN);
                self.set_link(p, self.tail());
                p = q;
            }
            self.set_link(self.tail(), p);
            self.set_tail(p);
            self.set_space_factor(1000);
        }
    }
    /// §1312
    pub fn align_error(&mut self) {
        if (self.align_state).abs() > 2 {
            if self.interaction == ERROR_STOP_MODE {}
            self.print_nl(264);
            self.print(1520);
            self.print_cmd_chr(self.cur_cmd, self.cur_chr);
            if self.cur_tok == 1062 {
                self.help_ptr = 6;
                self.help_line[5] = 1521;
                self.help_line[4] = 1522;
                self.help_line[3] = 1523;
                self.help_line[2] = 1524;
                self.help_line[1] = 1525;
                self.help_line[0] = 1526;
            } else {
                self.help_ptr = 5;
                self.help_line[4] = 1521;
                self.help_line[3] = 1527;
                self.help_line[2] = 1524;
                self.help_line[1] = 1525;
                self.help_line[0] = 1526;
            };
            self.error();
        } else {
            self.back_input();
            if self.align_state < 0 {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(733);
                self.align_state += 1;
                self.cur_tok = 379;
            } else {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1516);
                self.align_state -= 1;
                self.cur_tok = 637;
            };
            self.help_ptr = 3;
            self.help_line[2] = 1517;
            self.help_line[1] = 1518;
            self.help_line[0] = 1519;
            self.ins_error();
        };
    }
    /// The help messages here contain a little white lie, since `\noalign`
    /// and `\omit` are allowed also after ‘`\noalign{...}`’.
    ///
    /// §1314
    pub fn no_align_error(&mut self) {
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(264);
        self.print(1520);
        self.print_esc(597);
        self.help_ptr = 2;
        self.help_line[1] = 1528;
        self.help_line[0] = 1529;
        self.error();
    }
    /// §1314
    pub fn omit_error(&mut self) {
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(264);
        self.print(1520);
        self.print_esc(600);
        self.help_ptr = 2;
        self.help_line[1] = 1530;
        self.help_line[0] = 1529;
        self.error();
    }
    /// An `align_group` code is supposed to remain on the `save_stack`
    /// during an entire alignment, until `fin_align` removes it.
    ///
    /// A devious user might force an `endv` command to occur just about anywhere;
    /// we must defeat such hacks.
    ///
    /// §1316
    pub fn do_endv(&mut self) {
        self.base_ptr = self.input_ptr;
        self.input_stack[self.base_ptr as usize] = self.cur_input;
        while self.input_stack[self.base_ptr as usize].index_field != V_TEMPLATE
            && self.input_stack[self.base_ptr as usize].loc_field == 0
            && self.input_stack[self.base_ptr as usize].state_field == TOKEN_LIST
        {
            self.base_ptr -= 1;
        }
        if self.input_stack[self.base_ptr as usize].index_field != V_TEMPLATE
            || self.input_stack[self.base_ptr as usize].loc_field != 0
            || self.input_stack[self.base_ptr as usize].state_field != TOKEN_LIST
        {
            self.fatal_error(671);
        }
        if self.cur_group == ALIGN_GROUP {
            self.end_graf();
            if self.fin_col() {
                self.fin_row();
            }
        } else {
            self.off_save();
        };
    }
    /// §1320
    pub fn cs_error(&mut self) {
        if self.interaction == ERROR_STOP_MODE {}
        self.print_nl(264);
        self.print(922);
        self.print_esc(573);
        self.help_ptr = 1;
        self.help_line[0] = 1532;
        self.error();
    }
    /// §1253
    pub fn handle_right_brace(&mut self) {
        let mut p: i32 = 0;
        let mut q: i32 = 0;
        let mut d: i32 = 0;
        let mut f: i32 = 0;
        match self.cur_group {
            SIMPLE_GROUP => {
                self.unsave();
            }
            BOTTOM_LEVEL => {
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(1447);
                self.help_ptr = 2;
                self.help_line[1] = 1448;
                self.help_line[0] = 1449;
                self.error();
            }
            SEMI_SIMPLE_GROUP | MATH_SHIFT_GROUP | MATH_LEFT_GROUP => {
                self.extra_right_brace();
            }
            HBOX_GROUP => {
                self.package(0);
            }
            ADJUSTED_HBOX_GROUP => {
                self.adjust_tail = 4999994;
                self.pre_adjust_tail = 4999985;
                self.package(0);
            }
            VBOX_GROUP => {
                self.end_graf();
                self.package(0);
            }
            VTOP_GROUP => {
                self.end_graf();
                self.package(VTOP_CODE);
            }
            INSERT_GROUP => {
                self.end_graf();
                q = self.split_top_skip();
                self.set_glue_ref_count(q, self.glue_ref_count(q) + 1);
                d = self.split_max_depth();
                f = self.floating_penalty();
                self.unsave();
                self.save_ptr -= 2;
                p = self.vpackage(self.link(self.head()), 0, ADDITIONAL, 1073741823);
                self.pop_nest();
                if self.saved(0) < 255 {
                    self.prev_tail = self.tail();
                    let t0 = self.get_node(INS_NODE_SIZE);
                    self.set_link(self.tail(), t0);
                    self.set_tail(self.link(self.tail()));
                    self.set_type(self.tail(), INS_NODE);
                    self.set_subtype(self.tail(), self.saved(0));
                    self.set_height(self.tail(), self.height(p) + self.depth(p));
                    self.set_ins_ptr(self.tail(), self.list_ptr(p));
                    self.set_split_top_ptr(self.tail(), q);
                    self.set_depth(self.tail(), d);
                    self.set_float_cost(self.tail(), f);
                } else {
                    self.prev_tail = self.tail();
                    let t1 = self.get_node(SMALL_NODE_SIZE);
                    self.set_link(self.tail(), t1);
                    self.set_tail(self.link(self.tail()));
                    self.set_type(self.tail(), ADJUST_NODE);
                    self.set_subtype(self.tail(), self.saved(1));
                    self.set_adjust_ptr(self.tail(), self.list_ptr(p));
                    self.delete_glue_ref(q);
                };
                self.free_node(p, BOX_NODE_SIZE);
                if self.nest_ptr == 0 {
                    self.build_page();
                }
            }
            OUTPUT_GROUP => {
                if self.loc() != 0
                    || self.token_type() != OUTPUT_TEXT
                        && self.token_type() != BACKED_UP
                {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1414);
                    self.help_ptr = 2;
                    self.help_line[1] = 1415;
                    self.help_line[0] = 1416;
                    self.error();
                    loop {
                        self.get_token();
                        if self.loc() == 0 {
                            break;
                        }
                    };
                }
                self.end_token_list();
                self.end_graf();
                self.unsave();
                self.output_active = false;
                self.insert_penalties = 0;
                if self.box_(255) != 0 {
                    if self.interaction == ERROR_STOP_MODE {}
                    self.print_nl(264);
                    self.print(1417);
                    self.print_esc(424);
                    self.print_int(255);
                    self.help_ptr = 3;
                    self.help_line[2] = 1418;
                    self.help_line[1] = 1419;
                    self.help_line[0] = 1420;
                    self.box_error(255);
                }
                if self.tail() != self.head() {
                    self.set_link(self.page_tail, self.link(self.head()));
                    self.page_tail = self.tail();
                }
                if self.link(4999997) != 0 {
                    if self.link(4999998) == 0 {
                        self.set_contrib_tail(self.page_tail);
                    }
                    self.set_link(self.page_tail, self.link(4999998));
                    self.set_link(4999998, self.link(4999997));
                    self.set_link(4999997, 0);
                    self.page_tail = 4999997;
                }
                self.flush_node_list(self.page_disc());
                self.set_page_disc(0);
                self.pop_nest();
                self.build_page();
            }
            DISC_GROUP => {
                self.build_discretionary();
            }
            ALIGN_GROUP => {
                self.back_input();
                self.cur_tok = 619610;
                if self.interaction == ERROR_STOP_MODE {}
                self.print_nl(264);
                self.print(701);
                self.print_esc(1298);
                self.print(702);
                self.help_ptr = 1;
                self.help_line[0] = 1531;
                self.ins_error();
            }
            NO_ALIGN_GROUP => {
                self.end_graf();
                self.unsave();
                self.align_peek();
            }
            VCENTER_GROUP => {
                self.end_graf();
                self.unsave();
                self.save_ptr -= 2;
                p = self
                    .vpackage(
                        self.link(self.head()),
                        self.saved(1),
                        self.saved(0),
                        1073741823,
                    );
                self.pop_nest();
                self.prev_tail = self.tail();
                let t2 = self.new_noad();
                self.set_link(self.tail(), t2);
                self.set_tail(self.link(self.tail()));
                self.set_type(self.tail(), VCENTER_NOAD);
                self.set_link(self.tail() + 1, SUB_BOX);
                self.set_info(self.tail() + 1, p);
            }
            MATH_CHOICE_GROUP => {
                self.build_choices();
            }
            MATH_GROUP => {
                self.unsave();
                self.save_ptr -= 1;
                self.set_link(self.saved(0), SUB_MLIST);
                p = self.fin_mlist(0);
                self.set_info(self.saved(0), p);
                if p != 0 {
                    if self.link(p) == 0 {
                        if self.type_(p) == ORD_NOAD {
                            if self.link(p + 3) == EMPTY {
                                if self.link(p + 2) == EMPTY {
                                    self.mem[self.saved(0) as usize]
                                        .set_hh(self.mem[(p + 1) as usize].hh());
                                    self.free_node(p, NOAD_SIZE);
                                }
                            }
                        } else if self.type_(p) == ACCENT_NOAD {
                            if self.saved(0) == self.tail() + 1 {
                                if self.type_(self.tail()) == ORD_NOAD {
                                    q = self.head();
                                    while self.link(q) != self.tail() {
                                        q = self.link(q);
                                    }
                                    self.set_link(q, p);
                                    self.free_node(self.tail(), NOAD_SIZE);
                                    self.set_tail(p);
                                }
                            }
                        }
                    }
                }
            }
            _ => {
                self.confusion(1450);
            }
        };
    }
}
