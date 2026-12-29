//! Showing boxes in the transcript.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_font_identifier`](crate::Tex::print_font_identifier): Boxes, rules, inserts, whatsits, marks, and things in general that are sort of “complicated” are indicated only by printing ‘`[]`’.
//! - [`short_display`](crate::Tex::short_display): Prints highlights of list `p`.
//! - [`print_font_and_char`](crate::Tex::print_font_and_char): Prints `char_node` data.
//! - [`print_mark`](crate::Tex::print_mark): Prints token list data in braces.
//! - [`print_rule_dimen`](crate::Tex::print_rule_dimen): Prints dimension in rule node.
//! - [`print_glue`](crate::Tex::print_glue): Prints a glue component.
//! - [`print_spec`](crate::Tex::print_spec): Prints a glue specification.
//! - [`show_node_list`](crate::Tex::show_node_list): Prints a node list symbolically.
//! - [`show_box`](crate::Tex::show_box): The recursive machinery is started by calling `show_box`.
//!
//! # Displaying boxes
//!
//! Part 12 of the book, §197 to §222.
//!
//! ## §197
//!
//! We can reinforce our knowledge of the data structures just introduced
//! by considering two procedures that display a list in symbolic form.
//! The first of these, called [`short_display`], is used in “overfull box”
//! messages to give the top-level description of a list. The other one,
//! called [`show_node_list`], prints a detailed description of exactly what
//! is in the data structure.
//!
//! The philosophy of [`short_display`] is to ignore the fine points about exactly
//! what is inside boxes, except that ligatures and discretionary breaks are
//! expanded. As a result, [`short_display`] is a recursive procedure, but the
//! recursion is never more than one level deep.
//!
//! A global variable [`font_in_short_display`] keeps track of the font code that
//! is assumed to be present when [`short_display`] begins; deviations from this
//! font will be printed.
//!
//! ## §203
//!
//! We also need to declare some procedures that appear later in this
//! documentation.
//!
//! ## §204
//!
//! Since boxes can be inside of boxes, [`show_node_list`] is inherently recursive,
//! up to a given maximum number of levels.  The history of nesting is indicated
//! by the current string, which will be printed at the beginning of each line;
//! the length of this string, namely [`cur_length`], is the depth of nesting.
//!
//! Recursive calls on [`show_node_list`] therefore use the following pattern:
//!
//! ## §205
//!
//! A global variable called [`depth_threshold`] is used to record the maximum
//! depth of nesting for which [`show_node_list`] will show information.  If we
//! have `depth_threshold=0`, for example, only the top level information will
//! be given and no sublists will be traversed. Another global variable, called
//! [`breadth_max`], tells the maximum number of items to show at each level;
//! [`breadth_max`] had better be positive, or you won’t see anything.
//!
//! ## §210
//!
//! The code will have to change in this place if `glue_ratio` is
//! a structured type instead of an ordinary `real`. Note that this routine
//! should avoid arithmetic errors even if the [`glue_set`] field holds an
//! arbitrary random value. The following code assumes that a properly
//! formed nonzero `real` number has absolute value `2^20` or more when
//! it is regarded as an integer; this precaution was adequate to prevent
//! floating point underflow on the author’s computer.
//!
//! ## §215
//!
//! An “explicit” kern value is indicated implicitly by an explicit space.
//!
//! ## §219
//!
//! The `post_break` list of a discretionary node is indicated by a prefixed
//! ‘`|`’ instead of the ‘`.`’ before the `pre_break` list.
//!
//! [`breadth_max`]: field@crate::memory::show::BoxDisplay::breadth_max
//! [`cur_length`]: crate::strings::StringPool::cur_length
//! [`depth_threshold`]: field@crate::memory::show::BoxDisplay::depth_threshold
//! [`font_in_short_display`]: field@crate::memory::show::BoxDisplay::font_in_short_display
//! [`glue_set`]: crate::memory::Memory::glue_set
//! [`short_display`]: crate::Tex::short_display
//! [`show_node_list`]: crate::Tex::show_node_list

use crate::Tex;
use crate::config::{FONT_BASE, FONT_MAX, MAX_PRINT_LINE, MEM_BOT, MEM_MIN, POOL_SIZE};
use crate::memory::word::MIN_QUARTERWORD;
use crate::memory::nodes::*;
use crate::dvi::ship::DLIST;
use crate::math::*;
use crate::extensions::{CLOSE_NODE, LANGUAGE_NODE, OPEN_NODE, SPECIAL_NODE, WRITE_NODE};
use pascal_rt::{odd, round};

/// Showing boxes in the transcript.
pub struct BoxDisplay {
    /// An internal font number.
    ///
    /// §197
    pub font_in_short_display: i32,
    /// Maximum nesting depth in box displays.
    ///
    /// §205
    pub depth_threshold: i32,
    /// Maximum number of items shown at the same list level.
    ///
    /// §205
    pub breadth_max: i32,
}

impl Default for BoxDisplay {
    fn default() -> Self {
        BoxDisplay {
            font_in_short_display: 0,
            depth_threshold: 0,
            breadth_max: 0,
        }
    }
}

/// # Showing boxes in the transcript
///
/// See [`memory::show`](crate::memory::show).
impl Tex {
    /// Boxes, rules, inserts, whatsits, marks, and things in general that are
    /// sort of “complicated” are indicated only by printing ‘`[]`’.
    ///
    /// §198
    pub fn print_font_identifier(&mut self, mut f: i32) {
        if self.pdf_fonts.pdf_font_blink[f as usize] as i32 == FONT_BASE {
            self.print_esc(self.equivalents.font_id_text(f));
        } else {
            self.print_esc(
                self
                    .equivalents
                    .font_id_text(self.pdf_fonts.pdf_font_blink[f as usize] as i32),
            );
        };
        if self.equivalents.pdf_tracing_fonts() > 0 {
            self.print(288);
            self.print(self.fonts.font_name[f as usize]);
            if self.fonts.font_size[f as usize] != self.fonts.font_dsize[f as usize] {
                self.print(64);
                self.print_scaled(self.fonts.font_size[f as usize]);
                self.print(314);
            }
            self.print(41);
        } else if self.pdf_fonts.pdf_font_expand_ratio[f as usize] != 0 {
            self.print(288);
            if self.pdf_fonts.pdf_font_expand_ratio[f as usize] > 0 {
                self.print(43);
            }
            self.print_int(self.pdf_fonts.pdf_font_expand_ratio[f as usize]);
            self.print(41);
        }
    }

    /// Prints highlights of list `p`.
    ///
    /// §198
    pub fn short_display(&mut self, mut p: i32) {
        let mut n: i32 = 0;
        while p > MEM_MIN {
            if self.memory.is_char_node(p) {
                if p <= self.memory.mem_end {
                    if self.memory.type_(p) != self.display.font_in_short_display {
                        if self.memory.type_(p) < FONT_BASE
                            || self.memory.type_(p) > FONT_MAX
                        {
                            self.print_char(42);
                        } else {
                            self.print_font_identifier(self.memory.type_(p));
                        };
                        self.print_char(32);
                        self.display.font_in_short_display = self.memory.type_(p);
                    }
                    self.print(self.memory.subtype(p));
                }
            } else {
                match self.memory.type_(p) {
                    HLIST_NODE
                    | VLIST_NODE
                    | INS_NODE
                    | WHATSIT_NODE
                    | MARK_NODE
                    | ADJUST_NODE
                    | UNSET_NODE => {
                        self.print(315);
                    }
                    RULE_NODE => {
                        self.print_char(124);
                    }
                    GLUE_NODE => {
                        if self.memory.llink(p) != MEM_BOT {
                            self.print_char(32);
                        }
                    }
                    MATH_NODE => {
                        if self.memory.subtype(p) >= L_CODE {
                            self.print(315);
                        } else {
                            self.print_char(36);
                        };
                    }
                    LIGATURE_NODE => {
                        self.short_display(self.memory.lig_ptr(p));
                    }
                    DISC_NODE => {
                        self.short_display(self.memory.llink(p));
                        self.short_display(self.memory.rlink(p));
                        n = self.memory.subtype(p);
                        while n > 0 {
                            if self.memory.link(p) != 0 {
                                p = self.memory.link(p);
                            }
                            n -= 1;
                        }
                    }
                    _ => {}
                };
            };
            p = self.memory.link(p);
        }
    }

    /// Prints `char_node` data.
    ///
    /// The [`show_node_list`] routine requires some auxiliary subroutines: one to
    /// print a font-and-character combination, one to print a token list without
    /// its reference count, and one to print a rule dimension.
    ///
    /// §200
    ///
    /// [`show_node_list`]: crate::Tex::show_node_list
    pub fn print_font_and_char(&mut self, mut p: i32) {
        if p > self.memory.mem_end {
            self.print_esc(316);
        } else {
            if self.memory.type_(p) < FONT_BASE || self.memory.type_(p) > FONT_MAX {
                self.print_char(42);
            } else {
                self.print_font_identifier(self.memory.type_(p));
            };
            self.print_char(32);
            self.print(self.memory.subtype(p));
        };
    }

    /// Prints token list data in braces.
    ///
    /// §200
    pub fn print_mark(&mut self, mut p: i32) {
        self.print_char(123);
        if p < self.memory.hi_mem_min || p > self.memory.mem_end {
            self.print_esc(316);
        } else {
            self.show_token_list(self.memory.link(p), 0, MAX_PRINT_LINE - 10);
        };
        self.print_char(125);
    }

    /// Prints dimension in rule node.
    ///
    /// §200
    pub fn print_rule_dimen(&mut self, mut d: i32) {
        if d == -1073741824 {
            self.print_char(42);
        } else {
            self.print_scaled(d);
        };
    }

    /// Prints a glue component.
    ///
    /// Then there is a subroutine that prints glue stretch and shrink, possibly
    /// followed by the name of finite units:
    ///
    /// §201
    pub fn print_glue(&mut self, mut d: i32, mut order: i32, mut s: i32) {
        self.print_scaled(d);
        if order < NORMAL || order > FILLL {
            self.print(317);
        } else if order > NORMAL {
            self.print(318);
            while order > FIL {
                self.print_char(108);
                order -= 1;
            }
        } else if s != 0 {
            self.print(s);
        }
    }

    /// Prints a glue specification.
    ///
    /// The next subroutine prints a whole glue specification.
    ///
    /// §202
    pub fn print_spec(&mut self, mut p: i32, mut s: i32) {
        if p < MEM_MIN || p >= self.memory.lo_mem_max {
            self.print_char(42);
        } else {
            self.print_scaled(self.memory.width(p));
            if s != 0 {
                self.print(s);
            }
            if self.memory.stretch(p) != 0 {
                self.print(319);
                self.print_glue(self.memory.stretch(p), self.memory.type_(p), s);
            }
            if self.memory.shrink(p) != 0 {
                self.print(320);
                self.print_glue(self.memory.shrink(p), self.memory.subtype(p), s);
            }
        };
    }

    /// Prints a node list symbolically.
    ///
    /// Now we are ready for `show_node_list` itself. This procedure has been
    /// written to be “extra robust” in the sense that it should not crash or get
    /// into a loop even if the data structures have been messed up by bugs in
    /// the rest of the program. You can safely call its parent routine
    /// [`show_box(p)`] for arbitrary values of `p` when you are debugging TeX.
    /// However, in the presence of bad data, the procedure may
    /// fetch a `memory_word` whose variant is different from the way it was stored;
    /// for example, it might try to read `mem[p].hh` when `mem[p]`
    /// contains a scaled integer, if `p` is a pointer that has been
    /// clobbered or chosen at random.
    ///
    /// §206
    ///
    /// [`show_box(p)`]: crate::Tex::show_box
    pub fn show_node_list(&mut self, mut p: i32) {
        let mut n: i32 = 0;
        let mut g: f64 = 0.0;
        if self.strings.cur_length() > self.display.depth_threshold {
            if p > 0 {
                self.print(321);
            }
            return;
        }
        n = 0;
        while p > MEM_MIN {
            self.printer.print_ln();
            self.print_current_string();
            if p > self.memory.mem_end {
                self.print(322);
                return;
            }
            n += 1;
            if n > self.display.breadth_max {
                self.print(323);
                return;
            }
            if self.memory.is_char_node(p) {
                self.print_font_and_char(p);
            } else {
                match self.memory.type_(p) {
                    HLIST_NODE | VLIST_NODE | UNSET_NODE => {
                        if self.memory.type_(p) == HLIST_NODE {
                            self.print_esc(104);
                        } else if self.memory.type_(p) == VLIST_NODE {
                            self.print_esc(118);
                        } else {
                            self.print_esc(328);
                        };
                        self.print(329);
                        self.print_scaled(self.memory.height(p));
                        self.print_char(43);
                        self.print_scaled(self.memory.depth(p));
                        self.print(330);
                        self.print_scaled(self.memory.width(p));
                        if self.memory.type_(p) == UNSET_NODE {
                            if self.memory.subtype(p) != MIN_QUARTERWORD {
                                self.print(288);
                                self.print_int(self.memory.subtype(p) + 1);
                                self.print(332);
                            }
                            if self.memory.glue_stretch(p) != 0 {
                                self.print(333);
                                self.print_glue(
                                    self.memory.glue_stretch(p),
                                    self.memory.glue_order(p),
                                    0,
                                );
                            }
                            if self.memory.shift_amount(p) != 0 {
                                self.print(334);
                                self.print_glue(
                                    self.memory.shift_amount(p),
                                    self.memory.glue_sign(p),
                                    0,
                                );
                            }
                        } else {
                            g = self.memory.glue_set(p);
                            if g != 0.0 && self.memory.glue_sign(p) != NORMAL {
                                self.print(335);
                                if self.memory.glue_sign(p) == SHRINKING {
                                    self.print(336);
                                }
                                if (g).abs() > 20000.0 {
                                    if g > 0.0 {
                                        self.print_char(62);
                                    } else {
                                        self.print(337);
                                    };
                                    self.print_glue(1310720000, self.memory.glue_order(p), 0);
                                } else {
                                    self.print_glue(
                                        round(65536.0 * g),
                                        self.memory.glue_order(p),
                                        0,
                                    );
                                };
                            }
                            if self.memory.shift_amount(p) != 0 {
                                self.print(331);
                                self.print_scaled(self.memory.shift_amount(p));
                            }
                            if self.etex.etex_ex() {
                                if self.memory.type_(p) == HLIST_NODE
                                    && self.memory.box_lr(p) == DLIST
                                {
                                    self.print(2004);
                                }
                            }
                        };
                        self.strings.str_pool[self.strings.pool_ptr as usize] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.list_ptr(p));
                        self.strings.pool_ptr -= 1;
                    }
                    RULE_NODE => {
                        self.print_esc(338);
                        self.print_rule_dimen(self.memory.height(p));
                        self.print_char(43);
                        self.print_rule_dimen(self.memory.depth(p));
                        self.print(330);
                        self.print_rule_dimen(self.memory.width(p));
                    }
                    INS_NODE => {
                        self.print_esc(339);
                        self.print_int(self.memory.subtype(p));
                        self.print(340);
                        self.print_scaled(self.memory.height(p));
                        self.print(341);
                        self.print_spec(self.memory.split_top_ptr(p), 0);
                        self.print_char(44);
                        self.print_scaled(self.memory.depth(p));
                        self.print(342);
                        self.print_int(self.memory.float_cost(p));
                        self.strings.str_pool[self.strings.pool_ptr as usize] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.ins_ptr(p));
                        self.strings.pool_ptr -= 1;
                    }
                    WHATSIT_NODE => {
                        match self.memory.subtype(p) {
                            OPEN_NODE => {
                                self.print_write_whatsit(1705, p);
                                self.print_char(61);
                                self.print_file_name(
                                    self.memory.open_name(p),
                                    self.memory.open_area(p),
                                    self.memory.open_ext(p),
                                );
                            }
                            WRITE_NODE => {
                                self.print_write_whatsit(670, p);
                                self.print_mark(self.memory.write_tokens(p));
                            }
                            CLOSE_NODE => {
                                self.print_write_whatsit(1706, p);
                            }
                            SPECIAL_NODE => {
                                self.print_esc(1707);
                                self.print_mark(self.memory.write_tokens(p));
                            }
                            4 => {
                                self.print_esc(1707);
                                self.print(1866);
                                self.print_mark(self.memory.write_tokens(p));
                            }
                            LANGUAGE_NODE => {
                                self.print_esc(1709);
                                self.print_int(self.memory.what_lang(p));
                                self.print(1867);
                                self.print_int(self.memory.what_lhm(p));
                                self.print_char(44);
                                self.print_int(self.memory.what_rhm(p));
                                self.print_char(41);
                            }
                            7 | 8 => {
                                self.print_esc(1710);
                                if self.memory.subtype(p) == 8 {
                                    self.print(1866);
                                }
                                match self.memory.pdf_literal_mode(p) {
                                    0 => {}
                                    1 => {
                                        self.print(990);
                                    }
                                    2 => {
                                        self.print(1868);
                                    }
                                    _ => {
                                        self.confusion(1869);
                                    }
                                };
                                self.print_mark(self.memory.pdf_literal_data(p));
                            }
                            40 => {
                                self.print_esc(1870);
                                self.print_int(self.memory.pdf_colorstack_stack(p));
                                match self.memory.pdf_colorstack_cmd(p) {
                                    0 => {
                                        self.print(1871);
                                    }
                                    1 => {
                                        self.print(1872);
                                    }
                                    2 => {
                                        self.print(1873);
                                    }
                                    3 => {
                                        self.print(1874);
                                    }
                                    _ => {
                                        self.confusion(1121);
                                    }
                                };
                                if self.memory.pdf_colorstack_cmd(p) <= 1 {
                                    self.print_mark(self.memory.pdf_colorstack_data(p));
                                }
                            }
                            41 => {
                                self.print_esc(1711);
                                self.print_mark(self.memory.pdf_setmatrix_data(p));
                            }
                            42 => {
                                self.print_esc(1712);
                            }
                            43 => {
                                self.print_esc(1713);
                            }
                            10 => {
                                self.print_esc(1715);
                                if self.obj_obj_is_stream(self.memory.pdf_obj_objnum(p)) > 0
                                {
                                    if self.obj_obj_stream_attr(self.memory.pdf_obj_objnum(p))
                                        != 0
                                    {
                                        self.print(1875);
                                        self.print_mark(
                                            self.obj_obj_stream_attr(self.memory.pdf_obj_objnum(p)),
                                        );
                                    }
                                    self.print(1876);
                                }
                                if self.obj_obj_is_file(self.memory.pdf_obj_objnum(p)) > 0 {
                                    self.print(1877);
                                }
                                self.print_mark(
                                    self.obj_obj_data(self.memory.pdf_obj_objnum(p)),
                                );
                            }
                            12 => {
                                self.print_esc(1717);
                                self.print(40);
                                self.print_scaled(
                                    self.obj_xform_height(self.memory.pdf_xform_objnum(p)),
                                );
                                self.print_char(43);
                                self.print_scaled(
                                    self.obj_xform_depth(self.memory.pdf_xform_objnum(p)),
                                );
                                self.print(330);
                                self.print_scaled(
                                    self.obj_xform_width(self.memory.pdf_xform_objnum(p)),
                                );
                            }
                            14 => {
                                self.print_esc(1719);
                                self.print(40);
                                self.print_scaled(
                                    self.obj_ximage_height(self.memory.pdf_ximage_objnum(p)),
                                );
                                self.print_char(43);
                                self.print_scaled(
                                    self.obj_ximage_depth(self.memory.pdf_ximage_objnum(p)),
                                );
                                self.print(330);
                                self.print_scaled(
                                    self.obj_ximage_width(self.memory.pdf_ximage_objnum(p)),
                                );
                            }
                            15 => {
                                self.print_esc(1720);
                                self.print(40);
                                self.print_rule_dimen(self.memory.pdf_height(p));
                                self.print_char(43);
                                self.print_rule_dimen(self.memory.pdf_depth(p));
                                self.print(330);
                                self.print_rule_dimen(self.memory.pdf_width(p));
                                self.print_mark(self.memory.pdf_annot_data(p));
                            }
                            16 => {
                                self.print_esc(1721);
                                self.print(40);
                                self.print_rule_dimen(self.memory.pdf_height(p));
                                self.print_char(43);
                                self.print_rule_dimen(self.memory.pdf_depth(p));
                                self.print(330);
                                self.print_rule_dimen(self.memory.pdf_width(p));
                                if self.memory.pdf_link_attr(p) != 0 {
                                    self.print(1875);
                                    self.print_mark(self.memory.pdf_link_attr(p));
                                }
                                self.print(1878);
                                if self.memory.type_(self.memory.pdf_link_action(p)) == 3 {
                                    self.print(1879);
                                    self.print_mark(
                                        self
                                            .memory
                                            .pdf_action_user_tokens(self.memory.pdf_link_action(p)),
                                    );
                                } else {
                                    if self
                                        .memory
                                        .pdf_action_file(self.memory.pdf_link_action(p)) != 0
                                    {
                                        self.print(1877);
                                        self.print_mark(
                                            self.memory.pdf_action_file(self.memory.pdf_link_action(p)),
                                        );
                                    }
                                    match self.memory.type_(self.memory.pdf_link_action(p)) {
                                        1 => {
                                            if self.memory.subtype(self.memory.pdf_link_action(p)) % 2
                                                == 1
                                            {
                                                self.print(1880);
                                                self.print_mark(
                                                    self.memory.link(self.memory.pdf_link_action(p)),
                                                );
                                            } else {
                                                self.print(1881);
                                                self.print_int(
                                                    self.memory.link(self.memory.pdf_link_action(p)),
                                                );
                                            };
                                        }
                                        0 => {
                                            self.print(990);
                                            self.print_int(
                                                self.memory.link(self.memory.pdf_link_action(p)),
                                            );
                                            self.print_mark(
                                                self
                                                    .memory
                                                    .pdf_action_page_tokens(self.memory.pdf_link_action(p)),
                                            );
                                        }
                                        2 => {
                                            if self.memory.subtype(self.memory.pdf_link_action(p)) % 2
                                                == 1
                                            {
                                                self.print(1882);
                                                self.print_mark(
                                                    self.memory.link(self.memory.pdf_link_action(p)),
                                                );
                                            } else {
                                                self.print(1883);
                                                self.print_int(
                                                    self.memory.link(self.memory.pdf_link_action(p)),
                                                );
                                            };
                                        }
                                        _ => {
                                            self.pdf_error(1884, 1885);
                                        }
                                    };
                                };
                            }
                            17 => {
                                self.print_esc(1722);
                            }
                            19 => {
                                self.print_esc(1724);
                                if self.memory.pdf_dest_objnum(p) != 0 {
                                    self.print(1886);
                                    self.print_int(self.memory.pdf_dest_objnum(p));
                                }
                                if self.memory.pdf_dest_named_id(p) > 0 {
                                    self.print(1887);
                                    self.print_mark(self.memory.pdf_dest_id(p));
                                } else {
                                    self.print(1888);
                                    self.print_int(self.memory.pdf_dest_id(p));
                                };
                                self.print(32);
                                match self.memory.pdf_dest_type(p) {
                                    0 => {
                                        self.print(1826);
                                        if self.memory.pdf_dest_xyz_zoom(p) != 0 {
                                            self.print(1889);
                                            self.print_int(self.memory.pdf_dest_xyz_zoom(p));
                                        }
                                    }
                                    5 => {
                                        self.print(1828);
                                    }
                                    6 => {
                                        self.print(1829);
                                    }
                                    4 => {
                                        self.print(1830);
                                    }
                                    2 => {
                                        self.print(1831);
                                    }
                                    3 => {
                                        self.print(1832);
                                    }
                                    7 => {
                                        self.print(1833);
                                        self.print(40);
                                        self.print_rule_dimen(self.memory.pdf_height(p));
                                        self.print_char(43);
                                        self.print_rule_dimen(self.memory.pdf_depth(p));
                                        self.print(330);
                                        self.print_rule_dimen(self.memory.pdf_width(p));
                                    }
                                    1 => {
                                        self.print(1834);
                                    }
                                    _ => {
                                        self.print(1890);
                                    }
                                };
                            }
                            20 | 21 => {
                                if self.memory.subtype(p) == 20 {
                                    self.print_esc(1725);
                                } else {
                                    self.print_esc(1726);
                                };
                                self.print(40);
                                self.print_rule_dimen(self.memory.pdf_height(p));
                                self.print_char(43);
                                self.print_rule_dimen(self.memory.pdf_depth(p));
                                self.print(330);
                                self.print_rule_dimen(self.memory.pdf_width(p));
                                if self.memory.pdf_thread_attr(p) != 0 {
                                    self.print(1875);
                                    self.print_mark(self.memory.pdf_thread_attr(p));
                                }
                                if self.memory.pdf_thread_named_id(p) > 0 {
                                    self.print(1887);
                                    self.print_mark(self.memory.pdf_thread_id(p));
                                } else {
                                    self.print(1888);
                                    self.print_int(self.memory.pdf_thread_id(p));
                                };
                            }
                            22 => {
                                self.print_esc(1727);
                            }
                            23 => {
                                self.print_esc(1728);
                            }
                            36 => {
                                self.print_esc(1729);
                            }
                            37 => {
                                self.print_esc(1730);
                                self.print_char(32);
                                self.print_spec(self.memory.snap_glue_ptr(p), 0);
                                self.print_char(32);
                                self.print_spec(self.memory.final_skip(p), 0);
                            }
                            38 => {
                                self.print_esc(1731);
                                self.print_char(32);
                                self.print_int(self.memory.snapy_comp_ratio(p));
                            }
                            45 => {
                                self.print_esc(1746);
                            }
                            46 => {
                                self.print_esc(1747);
                            }
                            47 => {
                                self.print_esc(1748);
                            }
                            48 => {
                                self.print_esc(1749);
                            }
                            49 => {
                                self.print_esc(1750);
                            }
                            _ => {
                                self.print(1891);
                            }
                        };
                    }
                    GLUE_NODE => {
                        if self.memory.subtype(p) >= A_LEADERS {
                            self.print_esc(347);
                            if self.memory.subtype(p) == C_LEADERS {
                                self.print_char(99);
                            } else if self.memory.subtype(p) == X_LEADERS {
                                self.print_char(120);
                            }
                            self.print(348);
                            self.print_spec(self.memory.llink(p), 0);
                            self.strings.str_pool[self.strings.pool_ptr as usize] = 46;
                            self.strings.pool_ptr += 1;
                            self.show_node_list(self.memory.rlink(p));
                            self.strings.pool_ptr -= 1;
                        } else {
                            self.print_esc(343);
                            if self.memory.subtype(p) != NORMAL {
                                self.print_char(40);
                                if self.memory.subtype(p) < COND_MATH_GLUE {
                                    self.print_skip_param(self.memory.subtype(p) - 1);
                                } else if self.memory.subtype(p) == COND_MATH_GLUE {
                                    self.print_esc(344);
                                } else {
                                    self.print_esc(345);
                                };
                                self.print_char(41);
                            }
                            if self.memory.subtype(p) != COND_MATH_GLUE {
                                self.print_char(32);
                                if self.memory.subtype(p) < COND_MATH_GLUE {
                                    self.print_spec(self.memory.llink(p), 0);
                                } else {
                                    self.print_spec(self.memory.llink(p), 346);
                                };
                            }
                        };
                    }
                    MARGIN_KERN_NODE => {
                        self.print_esc(324);
                        self.print_scaled(self.memory.width(p));
                        if self.memory.subtype(p) == 0 {
                            self.print(325);
                        } else {
                            self.print(326);
                        };
                    }
                    KERN_NODE => {
                        if self.memory.subtype(p) != MU_GLUE {
                            self.print_esc(324);
                            if self.memory.subtype(p) != NORMAL {
                                self.print_char(32);
                            }
                            self.print_scaled(self.memory.width(p));
                            if self.memory.subtype(p) == ACC_KERN {
                                self.print(349);
                            }
                            if self.memory.subtype(p) == AUTO_KERN {
                                self.print(350);
                            }
                        } else {
                            self.print_esc(351);
                            self.print_scaled(self.memory.width(p));
                            self.print(346);
                        };
                    }
                    MATH_NODE => {
                        if self.memory.subtype(p) > AFTER {
                            if odd(self.memory.subtype(p)) {
                                self.print_esc(352);
                            } else {
                                self.print_esc(353);
                            };
                            if self.memory.subtype(p) > R_CODE {
                                self.print_char(82);
                            } else if self.memory.subtype(p) > L_CODE {
                                self.print_char(76);
                            } else {
                                self.print_char(77);
                            };
                        } else {
                            self.print_esc(354);
                            if self.memory.subtype(p) == BEFORE {
                                self.print(355);
                            } else {
                                self.print(356);
                            };
                            if self.memory.width(p) != 0 {
                                self.print(357);
                                self.print_scaled(self.memory.width(p));
                            }
                        };
                    }
                    LIGATURE_NODE => {
                        self.print_font_and_char(p + 1);
                        self.print(358);
                        if self.memory.subtype(p) > 1 {
                            self.print_char(124);
                        }
                        self.display.font_in_short_display = self.memory.type_(p + 1);
                        self.short_display(self.memory.lig_ptr(p));
                        if odd(self.memory.subtype(p)) {
                            self.print_char(124);
                        }
                        self.print_char(41);
                    }
                    PENALTY_NODE => {
                        self.print_esc(359);
                        self.print_int(self.memory.penalty(p));
                    }
                    DISC_NODE => {
                        self.print_esc(360);
                        if self.memory.subtype(p) > 0 {
                            self.print(361);
                            self.print_int(self.memory.subtype(p));
                        }
                        self.strings.str_pool[self.strings.pool_ptr as usize] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.llink(p));
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr as usize] = 124;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.rlink(p));
                        self.strings.pool_ptr -= 1;
                    }
                    MARK_NODE => {
                        self.print_esc(362);
                        if self.memory.mark_class(p) != 0 {
                            self.print_char(115);
                            self.print_int(self.memory.mark_class(p));
                        }
                        self.print_mark(self.memory.mark_ptr(p));
                    }
                    ADJUST_NODE => {
                        self.print_esc(363);
                        if self.memory.subtype(p) != 0 {
                            self.print(364);
                        }
                        self.strings.str_pool[self.strings.pool_ptr as usize] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.adjust_ptr(p));
                        self.strings.pool_ptr -= 1;
                    }
                    STYLE_NODE => {
                        self.print_style(self.memory.subtype(p));
                    }
                    CHOICE_NODE => {
                        self.print_esc(595);
                        self.strings.str_pool[self.strings.pool_ptr as usize] = 68;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.display_mlist(p));
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr as usize] = 84;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.text_mlist(p));
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr as usize] = 83;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.script_mlist(p));
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr as usize] = 115;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.script_script_mlist(p));
                        self.strings.pool_ptr -= 1;
                    }
                    ORD_NOAD
                    | OP_NOAD
                    | BIN_NOAD
                    | REL_NOAD
                    | OPEN_NOAD
                    | CLOSE_NOAD
                    | PUNCT_NOAD
                    | INNER_NOAD
                    | RADICAL_NOAD
                    | OVER_NOAD
                    | UNDER_NOAD
                    | VCENTER_NOAD
                    | ACCENT_NOAD
                    | LEFT_NOAD
                    | RIGHT_NOAD => {
                        match self.memory.type_(p) {
                            ORD_NOAD => {
                                self.print_esc(1264);
                            }
                            OP_NOAD => {
                                self.print_esc(1265);
                            }
                            BIN_NOAD => {
                                self.print_esc(1266);
                            }
                            REL_NOAD => {
                                self.print_esc(1267);
                            }
                            OPEN_NOAD => {
                                self.print_esc(1268);
                            }
                            CLOSE_NOAD => {
                                self.print_esc(1269);
                            }
                            PUNCT_NOAD => {
                                self.print_esc(1270);
                            }
                            INNER_NOAD => {
                                self.print_esc(1271);
                            }
                            OVER_NOAD => {
                                self.print_esc(1272);
                            }
                            UNDER_NOAD => {
                                self.print_esc(1273);
                            }
                            VCENTER_NOAD => {
                                self.print_esc(610);
                            }
                            RADICAL_NOAD => {
                                self.print_esc(604);
                                self.print_delimiter(p + 4);
                            }
                            ACCENT_NOAD => {
                                self.print_esc(576);
                                self.print_fam_and_char(p + 4);
                            }
                            LEFT_NOAD => {
                                self.print_esc(1274);
                                self.print_delimiter(p + 1);
                            }
                            RIGHT_NOAD => {
                                if self.memory.subtype(p) == NORMAL {
                                    self.print_esc(1275);
                                } else {
                                    self.print_esc(1276);
                                };
                                self.print_delimiter(p + 1);
                            }
                            _ => {}
                        };
                        if self.memory.type_(p) < LEFT_NOAD {
                            if self.memory.subtype(p) != NORMAL {
                                if self.memory.subtype(p) == LIMITS {
                                    self.print_esc(1277);
                                } else {
                                    self.print_esc(1278);
                                };
                            }
                            self.print_subsidiary_data(p + 1, 46);
                        }
                        self.print_subsidiary_data(p + 2, 94);
                        self.print_subsidiary_data(p + 3, 95);
                    }
                    FRACTION_NOAD => {
                        self.print_esc(1279);
                        if self.memory.width(p) == 1073741824 {
                            self.print(1280);
                        } else {
                            self.print_scaled(self.memory.width(p));
                        };
                        if self.memory.small_fam(p + 4) != 0
                            || self.memory.small_char(p + 4) != MIN_QUARTERWORD
                            || self.memory.large_fam(p + 4) != 0
                            || self.memory.large_char(p + 4) != MIN_QUARTERWORD
                        {
                            self.print(1281);
                            self.print_delimiter(p + 4);
                        }
                        if self.memory.small_fam(p + 5) != 0
                            || self.memory.small_char(p + 5) != MIN_QUARTERWORD
                            || self.memory.large_fam(p + 5) != 0
                            || self.memory.large_char(p + 5) != MIN_QUARTERWORD
                        {
                            self.print(1282);
                            self.print_delimiter(p + 5);
                        }
                        self.print_subsidiary_data(p + 2, 92);
                        self.print_subsidiary_data(p + 3, 47);
                    }
                    _ => {
                        self.print(327);
                    }
                };
            };
            p = self.memory.link(p);
        }
    }

    /// The recursive machinery is started by calling `show_box`.
    ///
    /// §222
    pub fn show_box(&mut self, mut p: i32) {
        self.display.depth_threshold = self.equivalents.show_box_depth();
        self.display.breadth_max = self.equivalents.show_box_breadth();
        if self.display.breadth_max <= 0 {
            self.display.breadth_max = 5;
        }
        if self.strings.pool_ptr + self.display.depth_threshold >= POOL_SIZE {
            self.display.depth_threshold = POOL_SIZE - self.strings.pool_ptr - 1;
        }
        self.show_node_list(p);
        self.printer.print_ln();
    }
}
