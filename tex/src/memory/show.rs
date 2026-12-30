//! Showing boxes in the transcript.
//!
//! Methods of [`Tex`]:
//!
//! - [`short_display`](crate::Tex::short_display): Prints highlights of list `p`.
//! - [`print_font_and_char`](crate::Tex::print_font_and_char): Prints `char_node` data.
//! - [`print_mark`](crate::Tex::print_mark): Prints token list data in braces.
//! - [`print_spec`](crate::Tex::print_spec): Prints a glue specification.
//! - [`show_node_list`](crate::Tex::show_node_list): Prints a node list symbolically.
//! - [`show_box`](crate::Tex::show_box): The recursive machinery is started by calling `show_box`.
//!
//! # Displaying boxes
//!
//! Part 12 of the book, §176 to §201.
//!
//! ## §176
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
//! ## §182
//!
//! We also need to declare some procedures that appear later in this
//! documentation.
//!
//! ## §183
//!
//! Since boxes can be inside of boxes, [`show_node_list`] is inherently recursive,
//! up to a given maximum number of levels.  The history of nesting is indicated
//! by the current string, which will be printed at the beginning of each line;
//! the length of this string, namely [`cur_length`], is the depth of nesting.
//!
//! Recursive calls on [`show_node_list`] therefore use the following pattern:
//!
//! ## §184
//!
//! A global variable called [`depth_threshold`] is used to record the maximum
//! depth of nesting for which [`show_node_list`] will show information.  If we
//! have `depth_threshold=0`, for example, only the top level information will
//! be given and no sublists will be traversed. Another global variable, called
//! [`breadth_max`], tells the maximum number of items to show at each level;
//! [`breadth_max`] had better be positive, or you won’t see anything.
//!
//! ## §189
//!
//! The code will have to change in this place if `glue_ratio` is
//! a structured type instead of an ordinary `real`. Note that this routine
//! should avoid arithmetic errors even if the [`glue_set`] field holds an
//! arbitrary random value. The following code assumes that a properly
//! formed nonzero `real` number has absolute value `2^20` or more when
//! it is regarded as an integer; this precaution was adequate to prevent
//! floating point underflow on the author’s computer.
//!
//! ## §194
//!
//! An “explicit” kern value is indicated implicitly by an explicit space.
//!
//! ## §198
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
use crate::strings::{StrNumber, StringPool};
use crate::arith::Scaled;
use crate::print::Printer;
use crate::memory::Pointer;
use crate::memory::word::MIN_QUARTERWORD;
use crate::memory::nodes::*;
use crate::equivalents::Equivalents;
use crate::math::*;
use crate::extensions::{CLOSE_NODE, LANGUAGE_NODE, OPEN_NODE, SPECIAL_NODE, WRITE_NODE};
use pascal_rt::{odd, round};

/// Showing boxes in the transcript.
pub struct BoxDisplay {
    /// An internal font number.
    ///
    /// §176
    pub font_in_short_display: i32,
    /// Maximum nesting depth in box displays.
    ///
    /// §184
    pub depth_threshold: i32,
    /// Maximum number of items shown at the same list level.
    ///
    /// §184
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

impl Equivalents {
    /// Prints dimension in rule node.
    ///
    /// §179
    pub fn print_rule_dimen(
        &mut self,
        mut d: Scaled,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        if d == -1073741824 {
            printer.print_char(42, self, strings);
        } else {
            self.print_scaled(d, printer, strings);
        };
    }

    /// Prints a glue component.
    ///
    /// Then there is a subroutine that prints glue stretch and shrink, possibly
    /// followed by the name of finite units:
    ///
    /// §180
    pub fn print_glue(
        &mut self,
        mut d: Scaled,
        mut order: i32,
        mut s: StrNumber,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        self.print_scaled(d, printer, strings);
        if order < NORMAL || order > FILLL {
            printer.print(310, self, strings);
        } else if order > NORMAL {
            printer.print(311, self, strings);
            while order > FIL {
                printer.print_char(108, self, strings);
                order -= 1;
            }
        } else if s != 0 {
            printer.print(s.0, self, strings);
        }
    }
}

/// # Showing boxes in the transcript
///
/// See [`memory::show`](crate::memory::show).
impl Tex {
    /// Prints highlights of list `p`.
    ///
    /// Boxes, rules, inserts, whatsits, marks, and things in general that are
    /// sort of “complicated” are indicated only by printing ‘`[]`’.
    ///
    /// §177
    pub fn short_display(&mut self, mut p: i32) {
        let mut n: i32 = 0;
        while p > MEM_MIN {
            if self.memory.is_char_node(Pointer(p)) {
                if p <= self.memory.mem_end.0 {
                    if self.memory.type_(Pointer(p)).0
                        != self.display.font_in_short_display
                    {
                        if self.memory.type_(Pointer(p)) < FONT_BASE
                            || self.memory.type_(Pointer(p)) > FONT_MAX
                        {
                            self.printer
                                .print_char(42, &mut self.equivalents, &mut self.strings);
                        } else {
                            self.printer
                                .print_esc(
                                    self
                                        .equivalents
                                        .font_id_text(self.memory.type_(Pointer(p)).0),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        };
                        self.printer
                            .print_char(32, &mut self.equivalents, &mut self.strings);
                        self.display.font_in_short_display = self
                            .memory
                            .type_(Pointer(p))
                            .0;
                    }
                    self.printer
                        .print(
                            self.memory.subtype(Pointer(p)),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                }
            } else {
                match self.memory.type_(Pointer(p)) {
                    HLIST_NODE
                    | VLIST_NODE
                    | INS_NODE
                    | WHATSIT_NODE
                    | MARK_NODE
                    | ADJUST_NODE
                    | UNSET_NODE => {
                        self.printer
                            .print(308, &mut self.equivalents, &mut self.strings);
                    }
                    RULE_NODE => {
                        self.printer
                            .print_char(124, &mut self.equivalents, &mut self.strings);
                    }
                    GLUE_NODE => {
                        if self.memory.llink(Pointer(p)) != MEM_BOT {
                            self.printer
                                .print_char(32, &mut self.equivalents, &mut self.strings);
                        }
                    }
                    MATH_NODE => {
                        self.printer
                            .print_char(36, &mut self.equivalents, &mut self.strings);
                    }
                    LIGATURE_NODE => {
                        self.short_display(self.memory.lig_ptr(Pointer(p)).0);
                    }
                    DISC_NODE => {
                        self.short_display(self.memory.llink(Pointer(p)).0);
                        self.short_display(self.memory.rlink(Pointer(p)).0);
                        n = self.memory.subtype(Pointer(p));
                        while n > 0 {
                            if self.memory.link(Pointer(p)) != 0 {
                                p = self.memory.link(Pointer(p)).0;
                            }
                            n -= 1;
                        }
                    }
                    _ => {}
                };
            };
            p = self.memory.link(Pointer(p)).0;
        }
    }

    /// Prints `char_node` data.
    ///
    /// The [`show_node_list`] routine requires some auxiliary subroutines: one to
    /// print a font-and-character combination, one to print a token list without
    /// its reference count, and one to print a rule dimension.
    ///
    /// §179
    ///
    /// [`show_node_list`]: crate::Tex::show_node_list
    pub fn print_font_and_char(&mut self, mut p: i32) {
        if p > self.memory.mem_end.0 {
            self.printer
                .print_esc(StrNumber(309), &mut self.equivalents, &mut self.strings);
        } else {
            if self.memory.type_(Pointer(p)) < FONT_BASE
                || self.memory.type_(Pointer(p)) > FONT_MAX
            {
                self.printer.print_char(42, &mut self.equivalents, &mut self.strings);
            } else {
                self.printer
                    .print_esc(
                        self.equivalents.font_id_text(self.memory.type_(Pointer(p)).0),
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            };
            self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
            self.printer
                .print(
                    self.memory.subtype(Pointer(p)),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        };
    }

    /// Prints token list data in braces.
    ///
    /// §179
    pub fn print_mark(&mut self, mut p: i32) {
        self.printer.print_char(123, &mut self.equivalents, &mut self.strings);
        if p < self.memory.hi_mem_min.0 || p > self.memory.mem_end.0 {
            self.printer
                .print_esc(StrNumber(309), &mut self.equivalents, &mut self.strings);
        } else {
            self.show_token_list(self.memory.link(Pointer(p)).0, 0, MAX_PRINT_LINE - 10);
        };
        self.printer.print_char(125, &mut self.equivalents, &mut self.strings);
    }

    /// Prints a glue specification.
    ///
    /// The next subroutine prints a whole glue specification.
    ///
    /// §181
    pub fn print_spec(&mut self, mut p: i32, mut s: StrNumber) {
        if p < MEM_MIN || p >= self.memory.lo_mem_max.0 {
            self.printer.print_char(42, &mut self.equivalents, &mut self.strings);
        } else {
            self.equivalents
                .print_scaled(
                    self.memory.width(Pointer(p)),
                    &mut self.printer,
                    &mut self.strings,
                );
            if s != 0 {
                self.printer.print(s.0, &mut self.equivalents, &mut self.strings);
            }
            if self.memory.stretch(Pointer(p)) != 0 {
                self.printer.print(312, &mut self.equivalents, &mut self.strings);
                self.equivalents
                    .print_glue(
                        self.memory.stretch(Pointer(p)),
                        self.memory.type_(Pointer(p)).0,
                        s,
                        &mut self.printer,
                        &mut self.strings,
                    );
            }
            if self.memory.shrink(Pointer(p)) != 0 {
                self.printer.print(313, &mut self.equivalents, &mut self.strings);
                self.equivalents
                    .print_glue(
                        self.memory.shrink(Pointer(p)),
                        self.memory.subtype(Pointer(p)),
                        s,
                        &mut self.printer,
                        &mut self.strings,
                    );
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
    /// §185
    ///
    /// [`show_box(p)`]: crate::Tex::show_box
    pub fn show_node_list(&mut self, mut p: i32) {
        let mut n: i32 = 0;
        let mut g: f64 = 0.0;
        if self.strings.cur_length() > self.display.depth_threshold {
            if p > 0 {
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            }
            return;
        }
        n = 0;
        while p > MEM_MIN {
            self.printer.print_ln();
            self.printer.print_current_string(&mut self.equivalents, &mut self.strings);
            if p > self.memory.mem_end.0 {
                self.printer.print(315, &mut self.equivalents, &mut self.strings);
                return;
            }
            n += 1;
            if n > self.display.breadth_max {
                self.printer.print(316, &mut self.equivalents, &mut self.strings);
                return;
            }
            if self.memory.is_char_node(Pointer(p)) {
                self.print_font_and_char(p);
            } else {
                match self.memory.type_(Pointer(p)) {
                    HLIST_NODE | VLIST_NODE | UNSET_NODE => {
                        if self.memory.type_(Pointer(p)) == HLIST_NODE {
                            self.printer
                                .print_esc(
                                    StrNumber(104),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        } else if self.memory.type_(Pointer(p)) == VLIST_NODE {
                            self.printer
                                .print_esc(
                                    StrNumber(118),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        } else {
                            self.printer
                                .print_esc(
                                    StrNumber(318),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        };
                        self.printer
                            .print(319, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_scaled(
                                self.memory.height(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print_char(43, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_scaled(
                                self.memory.depth(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print(320, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_scaled(
                                self.memory.width(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        if self.memory.type_(Pointer(p)) == UNSET_NODE {
                            if self.memory.subtype(Pointer(p)) != MIN_QUARTERWORD {
                                self.printer
                                    .print(286, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_int(
                                        self.memory.subtype(Pointer(p)) + 1,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(322, &mut self.equivalents, &mut self.strings);
                            }
                            if self.memory.glue_stretch(Pointer(p)) != 0 {
                                self.printer
                                    .print(323, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_glue(
                                        self.memory.glue_stretch(Pointer(p)),
                                        self.memory.glue_order(Pointer(p)),
                                        StrNumber(0),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                            }
                            if self.memory.shift_amount(Pointer(p)) != 0 {
                                self.printer
                                    .print(324, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_glue(
                                        self.memory.shift_amount(Pointer(p)),
                                        self.memory.glue_sign(Pointer(p)),
                                        StrNumber(0),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                            }
                        } else {
                            g = self.memory.glue_set(Pointer(p));
                            if g != 0.0 && self.memory.glue_sign(Pointer(p)) != NORMAL {
                                self.printer
                                    .print(325, &mut self.equivalents, &mut self.strings);
                                if self.memory.glue_sign(Pointer(p)) == SHRINKING {
                                    self.printer
                                        .print(326, &mut self.equivalents, &mut self.strings);
                                }
                                if (g).abs() > 20000.0 {
                                    if g > 0.0 {
                                        self.printer
                                            .print_char(62, &mut self.equivalents, &mut self.strings);
                                    } else {
                                        self.printer
                                            .print(327, &mut self.equivalents, &mut self.strings);
                                    };
                                    self.equivalents
                                        .print_glue(
                                            Scaled(1310720000),
                                            self.memory.glue_order(Pointer(p)),
                                            StrNumber(0),
                                            &mut self.printer,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.equivalents
                                        .print_glue(
                                            Scaled(round(65536.0 * g)),
                                            self.memory.glue_order(Pointer(p)),
                                            StrNumber(0),
                                            &mut self.printer,
                                            &mut self.strings,
                                        );
                                };
                            }
                            if self.memory.shift_amount(Pointer(p)) != 0 {
                                self.printer
                                    .print(321, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_scaled(
                                        self.memory.shift_amount(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                            }
                        };
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.list_ptr(Pointer(p)).0);
                        self.strings.pool_ptr -= 1;
                    }
                    RULE_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(328),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.equivalents
                            .print_rule_dimen(
                                self.memory.height(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print_char(43, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_rule_dimen(
                                self.memory.depth(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print(320, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_rule_dimen(
                                self.memory.width(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                    }
                    INS_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(329),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print_int(
                                self.memory.subtype(Pointer(p)),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(330, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_scaled(
                                self.memory.height(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print(331, &mut self.equivalents, &mut self.strings);
                        self.print_spec(
                            self.memory.split_top_ptr(Pointer(p)).0,
                            StrNumber(0),
                        );
                        self.printer
                            .print_char(44, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_scaled(
                                self.memory.depth(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print(332, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_int(
                                self.memory.float_cost(Pointer(p)),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.ins_ptr(Pointer(p)).0);
                        self.strings.pool_ptr -= 1;
                    }
                    WHATSIT_NODE => {
                        match self.memory.subtype(Pointer(p)) {
                            OPEN_NODE => {
                                self.print_write_whatsit(StrNumber(1287), Pointer(p));
                                self.printer
                                    .print_char(61, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_file_name(
                                        self.memory.open_name(Pointer(p)),
                                        self.memory.open_area(Pointer(p)),
                                        self.memory.open_ext(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                            }
                            WRITE_NODE => {
                                self.print_write_whatsit(StrNumber(593), Pointer(p));
                                self.print_mark(self.memory.write_tokens(Pointer(p)).0);
                            }
                            CLOSE_NODE => {
                                self.print_write_whatsit(StrNumber(1288), Pointer(p));
                            }
                            SPECIAL_NODE => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1289),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_mark(self.memory.write_tokens(Pointer(p)).0);
                            }
                            LANGUAGE_NODE => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1291),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_int(
                                        self.memory.what_lang(Pointer(p)),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(1294, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_int(
                                        self.memory.what_lhm(Pointer(p)),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(44, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_int(
                                        self.memory.what_rhm(Pointer(p)),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(41, &mut self.equivalents, &mut self.strings);
                            }
                            _ => {
                                self.printer
                                    .print(1295, &mut self.equivalents, &mut self.strings);
                            }
                        };
                    }
                    GLUE_NODE => {
                        if self.memory.subtype(Pointer(p)) >= A_LEADERS {
                            self.printer
                                .print_esc(
                                    StrNumber(337),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            if self.memory.subtype(Pointer(p)) == C_LEADERS {
                                self.printer
                                    .print_char(99, &mut self.equivalents, &mut self.strings);
                            } else if self.memory.subtype(Pointer(p)) == X_LEADERS {
                                self.printer
                                    .print_char(120, &mut self.equivalents, &mut self.strings);
                            }
                            self.printer
                                .print(338, &mut self.equivalents, &mut self.strings);
                            self.print_spec(
                                self.memory.llink(Pointer(p)).0,
                                StrNumber(0),
                            );
                            self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                            self.strings.pool_ptr += 1;
                            self.show_node_list(self.memory.rlink(Pointer(p)).0);
                            self.strings.pool_ptr -= 1;
                        } else {
                            self.printer
                                .print_esc(
                                    StrNumber(333),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            if self.memory.subtype(Pointer(p)) != NORMAL {
                                self.printer
                                    .print_char(40, &mut self.equivalents, &mut self.strings);
                                if self.memory.subtype(Pointer(p)) < COND_MATH_GLUE {
                                    self.equivalents
                                        .print_skip_param(
                                            self.memory.subtype(Pointer(p)) - 1,
                                            &mut self.printer,
                                            &mut self.strings,
                                        );
                                } else if self.memory.subtype(Pointer(p)) == COND_MATH_GLUE
                                {
                                    self.printer
                                        .print_esc(
                                            StrNumber(334),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_esc(
                                            StrNumber(335),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                self.printer
                                    .print_char(41, &mut self.equivalents, &mut self.strings);
                            }
                            if self.memory.subtype(Pointer(p)) != COND_MATH_GLUE {
                                self.printer
                                    .print_char(32, &mut self.equivalents, &mut self.strings);
                                if self.memory.subtype(Pointer(p)) < COND_MATH_GLUE {
                                    self.print_spec(
                                        self.memory.llink(Pointer(p)).0,
                                        StrNumber(0),
                                    );
                                } else {
                                    self.print_spec(
                                        self.memory.llink(Pointer(p)).0,
                                        StrNumber(336),
                                    );
                                };
                            }
                        };
                    }
                    KERN_NODE => {
                        if self.memory.subtype(Pointer(p)) != MU_GLUE {
                            self.printer
                                .print_esc(
                                    StrNumber(339),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            if self.memory.subtype(Pointer(p)) != NORMAL {
                                self.printer
                                    .print_char(32, &mut self.equivalents, &mut self.strings);
                            }
                            self.equivalents
                                .print_scaled(
                                    self.memory.width(Pointer(p)),
                                    &mut self.printer,
                                    &mut self.strings,
                                );
                            if self.memory.subtype(Pointer(p)) == ACC_KERN {
                                self.printer
                                    .print(340, &mut self.equivalents, &mut self.strings);
                            }
                        } else {
                            self.printer
                                .print_esc(
                                    StrNumber(341),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.equivalents
                                .print_scaled(
                                    self.memory.width(Pointer(p)),
                                    &mut self.printer,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(336, &mut self.equivalents, &mut self.strings);
                        };
                    }
                    MATH_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(342),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        if self.memory.subtype(Pointer(p)) == BEFORE {
                            self.printer
                                .print(343, &mut self.equivalents, &mut self.strings);
                        } else {
                            self.printer
                                .print(344, &mut self.equivalents, &mut self.strings);
                        };
                        if self.memory.width(Pointer(p)) != 0 {
                            self.printer
                                .print(345, &mut self.equivalents, &mut self.strings);
                            self.equivalents
                                .print_scaled(
                                    self.memory.width(Pointer(p)),
                                    &mut self.printer,
                                    &mut self.strings,
                                );
                        }
                    }
                    LIGATURE_NODE => {
                        self.print_font_and_char(p + 1);
                        self.printer
                            .print(346, &mut self.equivalents, &mut self.strings);
                        if self.memory.subtype(Pointer(p)) > 1 {
                            self.printer
                                .print_char(124, &mut self.equivalents, &mut self.strings);
                        }
                        self.display.font_in_short_display = self
                            .memory
                            .type_(Pointer(p + 1))
                            .0;
                        self.short_display(self.memory.lig_ptr(Pointer(p)).0);
                        if odd(self.memory.subtype(Pointer(p))) {
                            self.printer
                                .print_char(124, &mut self.equivalents, &mut self.strings);
                        }
                        self.printer
                            .print_char(41, &mut self.equivalents, &mut self.strings);
                    }
                    PENALTY_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(347),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print_int(
                                self.memory.penalty(Pointer(p)),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                    }
                    DISC_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(348),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        if self.memory.subtype(Pointer(p)) > 0 {
                            self.printer
                                .print(349, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print_int(
                                    self.memory.subtype(Pointer(p)),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.llink(Pointer(p)).0);
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 124;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.rlink(Pointer(p)).0);
                        self.strings.pool_ptr -= 1;
                    }
                    MARK_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(350),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.print_mark(self.memory.mark_ptr(Pointer(p)));
                    }
                    ADJUST_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(351),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.mark_ptr(Pointer(p)));
                        self.strings.pool_ptr -= 1;
                    }
                    STYLE_NODE => {
                        self.equivalents
                            .print_style(
                                self.memory.subtype(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                    }
                    CHOICE_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(524),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 68;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.display_mlist(Pointer(p)).0);
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 84;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.text_mlist(Pointer(p)).0);
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 83;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.script_mlist(Pointer(p)).0);
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 115;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(
                            self.memory.script_script_mlist(Pointer(p)).0,
                        );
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
                        match self.memory.type_(Pointer(p)) {
                            ORD_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(868),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            OP_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(869),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            BIN_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(870),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            REL_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(871),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            OPEN_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(872),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            CLOSE_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(873),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            PUNCT_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(874),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            INNER_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(875),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            OVER_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(876),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            UNDER_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(877),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            VCENTER_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(538),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            RADICAL_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(532),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_delimiter(Pointer(p + 4));
                            }
                            ACCENT_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(507),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_fam_and_char(Pointer(p + 4));
                            }
                            LEFT_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(878),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_delimiter(Pointer(p + 1));
                            }
                            RIGHT_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(879),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_delimiter(Pointer(p + 1));
                            }
                            _ => {}
                        };
                        if self.memory.subtype(Pointer(p)) != NORMAL {
                            if self.memory.subtype(Pointer(p)) == LIMITS {
                                self.printer
                                    .print_esc(
                                        StrNumber(880),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            } else {
                                self.printer
                                    .print_esc(
                                        StrNumber(881),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            };
                        }
                        if self.memory.type_(Pointer(p)) < LEFT_NOAD {
                            self.print_subsidiary_data(Pointer(p + 1), 46);
                        }
                        self.print_subsidiary_data(Pointer(p + 2), 94);
                        self.print_subsidiary_data(Pointer(p + 3), 95);
                    }
                    FRACTION_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(882),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        if self.memory.width(Pointer(p)) == 1073741824 {
                            self.printer
                                .print(883, &mut self.equivalents, &mut self.strings);
                        } else {
                            self.equivalents
                                .print_scaled(
                                    self.memory.width(Pointer(p)),
                                    &mut self.printer,
                                    &mut self.strings,
                                );
                        };
                        if self.memory.small_fam(Pointer(p + 4)) != 0
                            || self.memory.small_char(Pointer(p + 4)) != MIN_QUARTERWORD
                            || self.memory.large_fam(Pointer(p + 4)) != 0
                            || self.memory.large_char(Pointer(p + 4)) != MIN_QUARTERWORD
                        {
                            self.printer
                                .print(884, &mut self.equivalents, &mut self.strings);
                            self.print_delimiter(Pointer(p + 4));
                        }
                        if self.memory.small_fam(Pointer(p + 5)) != 0
                            || self.memory.small_char(Pointer(p + 5)) != MIN_QUARTERWORD
                            || self.memory.large_fam(Pointer(p + 5)) != 0
                            || self.memory.large_char(Pointer(p + 5)) != MIN_QUARTERWORD
                        {
                            self.printer
                                .print(885, &mut self.equivalents, &mut self.strings);
                            self.print_delimiter(Pointer(p + 5));
                        }
                        self.print_subsidiary_data(Pointer(p + 2), 92);
                        self.print_subsidiary_data(Pointer(p + 3), 47);
                    }
                    _ => {
                        self.printer
                            .print(317, &mut self.equivalents, &mut self.strings);
                    }
                };
            };
            p = self.memory.link(Pointer(p)).0;
        }
    }

    /// The recursive machinery is started by calling `show_box`.
    ///
    /// §201
    pub fn show_box(&mut self, mut p: Pointer) {
        self.display.depth_threshold = self.equivalents.show_box_depth();
        self.display.breadth_max = self.equivalents.show_box_breadth();
        if self.display.breadth_max <= 0 {
            self.display.breadth_max = 5;
        }
        if self.strings.pool_ptr + self.display.depth_threshold >= POOL_SIZE {
            self.display.depth_threshold = POOL_SIZE - self.strings.pool_ptr.0 - 1;
        }
        self.show_node_list(p.0);
        self.printer.print_ln();
    }
}
