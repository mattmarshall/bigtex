//! Showing boxes in the transcript.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_font_identifier`](crate::Tex::print_font_identifier): Boxes, rules, inserts, whatsits, marks, and things in general that are sort of “complicated” are indicated only by printing ‘`[]`’.
//! - [`short_display`](crate::Tex::short_display): Prints highlights of list `p`.
//! - [`print_font_and_char`](crate::Tex::print_font_and_char): Prints `char_node` data.
//! - [`print_mark`](crate::Tex::print_mark): Prints token list data in braces.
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
use crate::strings::{StrNumber, StringPool};
use crate::arith::Scaled;
use crate::print::Printer;
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::memory::word::MIN_QUARTERWORD;
use crate::memory::nodes::*;
use crate::equivalents::Equivalents;
use crate::fonts::InternalFontNumber;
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

impl Equivalents {
    /// Prints dimension in rule node.
    ///
    /// §200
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
    /// §201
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
            printer.print(317, self, strings);
        } else if order > NORMAL {
            printer.print(318, self, strings);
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
    /// Boxes, rules, inserts, whatsits, marks, and things in general that are
    /// sort of “complicated” are indicated only by printing ‘`[]`’.
    ///
    /// §198
    pub fn print_font_identifier(&mut self, mut f: InternalFontNumber) {
        if InternalFontNumber(self.pdf_fonts.pdf_font_blink[f.index()] as i32)
            == FONT_BASE
        {
            self.printer
                .print_esc(
                    self.equivalents.font_id_text(f),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        } else {
            self.printer
                .print_esc(
                    self
                        .equivalents
                        .font_id_text(
                            InternalFontNumber(
                                self.pdf_fonts.pdf_font_blink[f.index()] as i32,
                            ),
                        ),
                    &mut self.equivalents,
                    &mut self.strings,
                );
        };
        if self.equivalents.pdf_tracing_fonts() > 0 {
            self.printer.print(288, &mut self.equivalents, &mut self.strings);
            self.printer
                .print(
                    self.fonts.font_name[f.index()].0,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            if self.fonts.font_size[f.index()] != self.fonts.font_dsize[f.index()] {
                self.printer.print(64, &mut self.equivalents, &mut self.strings);
                self.equivalents
                    .print_scaled(
                        self.fonts.font_size[f.index()],
                        &mut self.printer,
                        &mut self.strings,
                    );
                self.printer.print(314, &mut self.equivalents, &mut self.strings);
            }
            self.printer.print(41, &mut self.equivalents, &mut self.strings);
        } else if self.pdf_fonts.pdf_font_expand_ratio[f.index()] != 0 {
            self.printer.print(288, &mut self.equivalents, &mut self.strings);
            if self.pdf_fonts.pdf_font_expand_ratio[f.index()] > 0 {
                self.printer.print(43, &mut self.equivalents, &mut self.strings);
            }
            self.printer
                .print_int(
                    self.pdf_fonts.pdf_font_expand_ratio[f.index()],
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(41, &mut self.equivalents, &mut self.strings);
        }
    }

    /// Prints highlights of list `p`.
    ///
    /// §198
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
                            self.print_font_identifier(
                                InternalFontNumber(self.memory.type_(Pointer(p)).0),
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
                            .print(315, &mut self.equivalents, &mut self.strings);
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
                        if self.memory.subtype(Pointer(p)) >= L_CODE {
                            self.printer
                                .print(315, &mut self.equivalents, &mut self.strings);
                        } else {
                            self.printer
                                .print_char(36, &mut self.equivalents, &mut self.strings);
                        };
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
    /// §200
    ///
    /// [`show_node_list`]: crate::Tex::show_node_list
    pub fn print_font_and_char(&mut self, mut p: i32) {
        if p > self.memory.mem_end.0 {
            self.printer
                .print_esc(StrNumber(316), &mut self.equivalents, &mut self.strings);
        } else {
            if self.memory.type_(Pointer(p)) < FONT_BASE
                || self.memory.type_(Pointer(p)) > FONT_MAX
            {
                self.printer.print_char(42, &mut self.equivalents, &mut self.strings);
            } else {
                self.print_font_identifier(
                    InternalFontNumber(self.memory.type_(Pointer(p)).0),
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
    /// §200
    pub fn print_mark(&mut self, mut p: i32) {
        self.printer.print_char(123, &mut self.equivalents, &mut self.strings);
        if p < self.memory.hi_mem_min.0 || p > self.memory.mem_end.0 {
            self.printer
                .print_esc(StrNumber(316), &mut self.equivalents, &mut self.strings);
        } else {
            self.show_token_list(self.memory.link(Pointer(p)).0, 0, MAX_PRINT_LINE - 10);
        };
        self.printer.print_char(125, &mut self.equivalents, &mut self.strings);
    }

    /// Prints a glue specification.
    ///
    /// The next subroutine prints a whole glue specification.
    ///
    /// §202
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
                self.printer.print(319, &mut self.equivalents, &mut self.strings);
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
                self.printer.print(320, &mut self.equivalents, &mut self.strings);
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
    /// §206
    ///
    /// [`show_box(p)`]: crate::Tex::show_box
    pub fn show_node_list(&mut self, mut p: i32) -> Result<(), Exit> {
        let mut n: i32 = 0;
        let mut g: f64 = 0.0;
        if self.strings.cur_length() > self.display.depth_threshold {
            if p > 0 {
                self.printer.print(321, &mut self.equivalents, &mut self.strings);
            }
            return Ok(());
        }
        n = 0;
        while p > MEM_MIN {
            self.printer.print_ln();
            self.printer.print_current_string(&mut self.equivalents, &mut self.strings);
            if p > self.memory.mem_end.0 {
                self.printer.print(322, &mut self.equivalents, &mut self.strings);
                return Ok(());
            }
            n += 1;
            if n > self.display.breadth_max {
                self.printer.print(323, &mut self.equivalents, &mut self.strings);
                return Ok(());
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
                                    StrNumber(328),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        };
                        self.printer
                            .print(329, &mut self.equivalents, &mut self.strings);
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
                            .print(330, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_scaled(
                                self.memory.width(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        if self.memory.type_(Pointer(p)) == UNSET_NODE {
                            if self.memory.subtype(Pointer(p)) != MIN_QUARTERWORD {
                                self.printer
                                    .print(288, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_int(
                                        self.memory.subtype(Pointer(p)) + 1,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(332, &mut self.equivalents, &mut self.strings);
                            }
                            if self.memory.glue_stretch(Pointer(p)) != 0 {
                                self.printer
                                    .print(333, &mut self.equivalents, &mut self.strings);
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
                                    .print(334, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_glue(
                                        self.memory.shift_amount(Pointer(p)),
                                        self.memory.glue_sign(Pointer(p)).0,
                                        StrNumber(0),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                            }
                        } else {
                            g = self.memory.glue_set(Pointer(p));
                            if g != 0.0 && self.memory.glue_sign(Pointer(p)) != NORMAL {
                                self.printer
                                    .print(335, &mut self.equivalents, &mut self.strings);
                                if self.memory.glue_sign(Pointer(p)) == SHRINKING {
                                    self.printer
                                        .print(336, &mut self.equivalents, &mut self.strings);
                                }
                                if (g).abs() > 20000.0 {
                                    if g > 0.0 {
                                        self.printer
                                            .print_char(62, &mut self.equivalents, &mut self.strings);
                                    } else {
                                        self.printer
                                            .print(337, &mut self.equivalents, &mut self.strings);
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
                                    .print(331, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_scaled(
                                        self.memory.shift_amount(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                            }
                            if self.etex.etex_ex() {
                                if self.memory.type_(Pointer(p)) == HLIST_NODE
                                    && self.memory.box_lr(Pointer(p)) == DLIST
                                {
                                    self.printer
                                        .print(2004, &mut self.equivalents, &mut self.strings);
                                }
                            }
                        };
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.list_ptr(Pointer(p)).0)?;
                        self.strings.pool_ptr -= 1;
                    }
                    RULE_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(338),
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
                            .print(330, &mut self.equivalents, &mut self.strings);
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
                                StrNumber(339),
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
                            .print(340, &mut self.equivalents, &mut self.strings);
                        self.equivalents
                            .print_scaled(
                                self.memory.height(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        self.printer
                            .print(341, &mut self.equivalents, &mut self.strings);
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
                            .print(342, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_int(
                                self.memory.float_cost(Pointer(p)),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.ins_ptr(Pointer(p)).0)?;
                        self.strings.pool_ptr -= 1;
                    }
                    WHATSIT_NODE => {
                        match self.memory.subtype(Pointer(p)) {
                            OPEN_NODE => {
                                self.print_write_whatsit(StrNumber(1705), Pointer(p));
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
                                self.print_write_whatsit(StrNumber(670), Pointer(p));
                                self.print_mark(self.memory.write_tokens(Pointer(p)).0);
                            }
                            CLOSE_NODE => {
                                self.print_write_whatsit(StrNumber(1706), Pointer(p));
                            }
                            SPECIAL_NODE => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1707),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_mark(self.memory.write_tokens(Pointer(p)).0);
                            }
                            4 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1707),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(1866, &mut self.equivalents, &mut self.strings);
                                self.print_mark(self.memory.write_tokens(Pointer(p)).0);
                            }
                            LANGUAGE_NODE => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1709),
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
                                    .print(1867, &mut self.equivalents, &mut self.strings);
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
                            7 | 8 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1710),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                if self.memory.subtype(Pointer(p)) == 8 {
                                    self.printer
                                        .print(1866, &mut self.equivalents, &mut self.strings);
                                }
                                match self.memory.pdf_literal_mode(Pointer(p)) {
                                    0 => {}
                                    1 => {
                                        self.printer
                                            .print(990, &mut self.equivalents, &mut self.strings);
                                    }
                                    2 => {
                                        self.printer
                                            .print(1868, &mut self.equivalents, &mut self.strings);
                                    }
                                    _ => {
                                        return Err(Exit::Confusion(StrNumber(1869)));
                                    }
                                };
                                self.print_mark(self.memory.pdf_literal_data(Pointer(p)));
                            }
                            40 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1870),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_int(
                                        self.memory.pdf_colorstack_stack(Pointer(p)),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                match self.memory.pdf_colorstack_cmd(Pointer(p)) {
                                    0 => {
                                        self.printer
                                            .print(1871, &mut self.equivalents, &mut self.strings);
                                    }
                                    1 => {
                                        self.printer
                                            .print(1872, &mut self.equivalents, &mut self.strings);
                                    }
                                    2 => {
                                        self.printer
                                            .print(1873, &mut self.equivalents, &mut self.strings);
                                    }
                                    3 => {
                                        self.printer
                                            .print(1874, &mut self.equivalents, &mut self.strings);
                                    }
                                    _ => {
                                        return Err(Exit::Confusion(StrNumber(1121)));
                                    }
                                };
                                if self.memory.pdf_colorstack_cmd(Pointer(p)) <= 1 {
                                    self.print_mark(
                                        self.memory.pdf_colorstack_data(Pointer(p)),
                                    );
                                }
                            }
                            41 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1711),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_mark(self.memory.pdf_setmatrix_data(Pointer(p)));
                            }
                            42 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1712),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            43 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1713),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            10 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1715),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                if self
                                    .pdf_objects
                                    .obj_obj_is_stream(
                                        self.memory.pdf_obj_objnum(p),
                                        &self.pdf_memory,
                                    ) > 0
                                {
                                    if self
                                        .pdf_objects
                                        .obj_obj_stream_attr(
                                            self.memory.pdf_obj_objnum(p),
                                            &self.pdf_memory,
                                        ) != 0
                                    {
                                        self.printer
                                            .print(1875, &mut self.equivalents, &mut self.strings);
                                        self.print_mark(
                                            self
                                                .pdf_objects
                                                .obj_obj_stream_attr(
                                                    self.memory.pdf_obj_objnum(p),
                                                    &self.pdf_memory,
                                                )
                                                .0,
                                        );
                                    }
                                    self.printer
                                        .print(1876, &mut self.equivalents, &mut self.strings);
                                }
                                if self
                                    .pdf_objects
                                    .obj_obj_is_file(
                                        self.memory.pdf_obj_objnum(p),
                                        &self.pdf_memory,
                                    ) > 0
                                {
                                    self.printer
                                        .print(1877, &mut self.equivalents, &mut self.strings);
                                }
                                self.print_mark(
                                    self
                                        .pdf_objects
                                        .obj_obj_data(
                                            self.memory.pdf_obj_objnum(p),
                                            &self.pdf_memory,
                                        )
                                        .0,
                                );
                            }
                            12 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1717),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(40, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_scaled(
                                        self
                                            .pdf_objects
                                            .obj_xform_height(
                                                self.memory.pdf_xform_objnum(Pointer(p)),
                                                &self.pdf_memory,
                                            ),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(43, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_scaled(
                                        self
                                            .pdf_objects
                                            .obj_xform_depth(
                                                self.memory.pdf_xform_objnum(Pointer(p)),
                                                &self.pdf_memory,
                                            ),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(330, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_scaled(
                                        self
                                            .pdf_objects
                                            .obj_xform_width(
                                                self.memory.pdf_xform_objnum(Pointer(p)),
                                                &self.pdf_memory,
                                            ),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                            }
                            14 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1719),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(40, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_scaled(
                                        self
                                            .pdf_objects
                                            .obj_ximage_height(
                                                self.memory.pdf_ximage_objnum(Pointer(p)),
                                                &self.pdf_memory,
                                            ),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(43, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_scaled(
                                        self
                                            .pdf_objects
                                            .obj_ximage_depth(
                                                self.memory.pdf_ximage_objnum(Pointer(p)),
                                                &self.pdf_memory,
                                            ),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(330, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_scaled(
                                        self
                                            .pdf_objects
                                            .obj_ximage_width(
                                                self.memory.pdf_ximage_objnum(Pointer(p)),
                                                &self.pdf_memory,
                                            ),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                            }
                            15 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1720),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(40, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_rule_dimen(
                                        self.memory.pdf_height(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(43, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_rule_dimen(
                                        self.memory.pdf_depth(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(330, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_rule_dimen(
                                        self.memory.pdf_width(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.print_mark(self.memory.pdf_annot_data(Pointer(p)));
                            }
                            16 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1721),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(40, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_rule_dimen(
                                        self.memory.pdf_height(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(43, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_rule_dimen(
                                        self.memory.pdf_depth(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(330, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_rule_dimen(
                                        self.memory.pdf_width(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                if self.memory.pdf_link_attr(Pointer(p)) != 0 {
                                    self.printer
                                        .print(1875, &mut self.equivalents, &mut self.strings);
                                    self.print_mark(self.memory.pdf_link_attr(Pointer(p)));
                                }
                                self.printer
                                    .print(1878, &mut self.equivalents, &mut self.strings);
                                if self
                                    .memory
                                    .type_(self.memory.pdf_link_action(Pointer(p))) == 3
                                {
                                    self.printer
                                        .print(1879, &mut self.equivalents, &mut self.strings);
                                    self.print_mark(
                                        self
                                            .memory
                                            .pdf_action_user_tokens(
                                                self.memory.pdf_link_action(Pointer(p)),
                                            )
                                            .0,
                                    );
                                } else {
                                    if self
                                        .memory
                                        .pdf_action_file(self.memory.pdf_link_action(Pointer(p)))
                                        != 0
                                    {
                                        self.printer
                                            .print(1877, &mut self.equivalents, &mut self.strings);
                                        self.print_mark(
                                            self
                                                .memory
                                                .pdf_action_file(self.memory.pdf_link_action(Pointer(p)))
                                                .0,
                                        );
                                    }
                                    match self
                                        .memory
                                        .type_(self.memory.pdf_link_action(Pointer(p)))
                                    {
                                        Type(1) => {
                                            if self
                                                .memory
                                                .subtype(self.memory.pdf_link_action(Pointer(p))) % 2 == 1
                                            {
                                                self.printer
                                                    .print(1880, &mut self.equivalents, &mut self.strings);
                                                self.print_mark(
                                                    self.memory.link(self.memory.pdf_link_action(Pointer(p))).0,
                                                );
                                            } else {
                                                self.printer
                                                    .print(1881, &mut self.equivalents, &mut self.strings);
                                                self.printer
                                                    .print_int(
                                                        self.memory.link(self.memory.pdf_link_action(Pointer(p))).0,
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                            };
                                        }
                                        Type(0) => {
                                            self.printer
                                                .print(990, &mut self.equivalents, &mut self.strings);
                                            self.printer
                                                .print_int(
                                                    self.memory.link(self.memory.pdf_link_action(Pointer(p))).0,
                                                    &mut self.equivalents,
                                                    &mut self.strings,
                                                );
                                            self.print_mark(
                                                self
                                                    .memory
                                                    .pdf_action_page_tokens(
                                                        self.memory.pdf_link_action(Pointer(p)),
                                                    )
                                                    .0,
                                            );
                                        }
                                        Type(2) => {
                                            if self
                                                .memory
                                                .subtype(self.memory.pdf_link_action(Pointer(p))) % 2 == 1
                                            {
                                                self.printer
                                                    .print(1882, &mut self.equivalents, &mut self.strings);
                                                self.print_mark(
                                                    self.memory.link(self.memory.pdf_link_action(Pointer(p))).0,
                                                );
                                            } else {
                                                self.printer
                                                    .print(1883, &mut self.equivalents, &mut self.strings);
                                                self.printer
                                                    .print_int(
                                                        self.memory.link(self.memory.pdf_link_action(Pointer(p))).0,
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                            };
                                        }
                                        _ => {
                                            return Err(
                                                Exit::PdfError(StrNumber(1884), StrNumber(1885)),
                                            );
                                        }
                                    };
                                };
                            }
                            17 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1722),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            19 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1724),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                if self.memory.pdf_dest_objnum(p) != 0 {
                                    self.printer
                                        .print(1886, &mut self.equivalents, &mut self.strings);
                                    self.printer
                                        .print_int(
                                            self.memory.pdf_dest_objnum(p),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                }
                                if self.memory.pdf_dest_named_id(Pointer(p)) > 0 {
                                    self.printer
                                        .print(1887, &mut self.equivalents, &mut self.strings);
                                    self.print_mark(self.memory.pdf_dest_id(Pointer(p)));
                                } else {
                                    self.printer
                                        .print(1888, &mut self.equivalents, &mut self.strings);
                                    self.printer
                                        .print_int(
                                            self.memory.pdf_dest_id(Pointer(p)),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                self.printer
                                    .print(32, &mut self.equivalents, &mut self.strings);
                                match self.memory.pdf_dest_type(Pointer(p)) {
                                    Type(0) => {
                                        self.printer
                                            .print(1826, &mut self.equivalents, &mut self.strings);
                                        if self.memory.pdf_dest_xyz_zoom(p) != 0 {
                                            self.printer
                                                .print(1889, &mut self.equivalents, &mut self.strings);
                                            self.printer
                                                .print_int(
                                                    self.memory.pdf_dest_xyz_zoom(p),
                                                    &mut self.equivalents,
                                                    &mut self.strings,
                                                );
                                        }
                                    }
                                    Type(5) => {
                                        self.printer
                                            .print(1828, &mut self.equivalents, &mut self.strings);
                                    }
                                    Type(6) => {
                                        self.printer
                                            .print(1829, &mut self.equivalents, &mut self.strings);
                                    }
                                    Type(4) => {
                                        self.printer
                                            .print(1830, &mut self.equivalents, &mut self.strings);
                                    }
                                    Type(2) => {
                                        self.printer
                                            .print(1831, &mut self.equivalents, &mut self.strings);
                                    }
                                    Type(3) => {
                                        self.printer
                                            .print(1832, &mut self.equivalents, &mut self.strings);
                                    }
                                    Type(7) => {
                                        self.printer
                                            .print(1833, &mut self.equivalents, &mut self.strings);
                                        self.printer
                                            .print(40, &mut self.equivalents, &mut self.strings);
                                        self.equivalents
                                            .print_rule_dimen(
                                                self.memory.pdf_height(Pointer(p)),
                                                &mut self.printer,
                                                &mut self.strings,
                                            );
                                        self.printer
                                            .print_char(43, &mut self.equivalents, &mut self.strings);
                                        self.equivalents
                                            .print_rule_dimen(
                                                self.memory.pdf_depth(Pointer(p)),
                                                &mut self.printer,
                                                &mut self.strings,
                                            );
                                        self.printer
                                            .print(330, &mut self.equivalents, &mut self.strings);
                                        self.equivalents
                                            .print_rule_dimen(
                                                self.memory.pdf_width(Pointer(p)),
                                                &mut self.printer,
                                                &mut self.strings,
                                            );
                                    }
                                    Type(1) => {
                                        self.printer
                                            .print(1834, &mut self.equivalents, &mut self.strings);
                                    }
                                    _ => {
                                        self.printer
                                            .print(1890, &mut self.equivalents, &mut self.strings);
                                    }
                                };
                            }
                            20 | 21 => {
                                if self.memory.subtype(Pointer(p)) == 20 {
                                    self.printer
                                        .print_esc(
                                            StrNumber(1725),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_esc(
                                            StrNumber(1726),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                self.printer
                                    .print(40, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_rule_dimen(
                                        self.memory.pdf_height(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(43, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_rule_dimen(
                                        self.memory.pdf_depth(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(330, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_rule_dimen(
                                        self.memory.pdf_width(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                                if self.memory.pdf_thread_attr(Pointer(p)) != 0 {
                                    self.printer
                                        .print(1875, &mut self.equivalents, &mut self.strings);
                                    self.print_mark(self.memory.pdf_thread_attr(Pointer(p)));
                                }
                                if self.memory.pdf_thread_named_id(Pointer(p)) > 0 {
                                    self.printer
                                        .print(1887, &mut self.equivalents, &mut self.strings);
                                    self.print_mark(self.memory.pdf_thread_id(Pointer(p)));
                                } else {
                                    self.printer
                                        .print(1888, &mut self.equivalents, &mut self.strings);
                                    self.printer
                                        .print_int(
                                            self.memory.pdf_thread_id(Pointer(p)),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                            }
                            22 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1727),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            23 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1728),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            36 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1729),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            37 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1730),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(32, &mut self.equivalents, &mut self.strings);
                                self.print_spec(
                                    self.memory.snap_glue_ptr(Pointer(p)).0,
                                    StrNumber(0),
                                );
                                self.printer
                                    .print_char(32, &mut self.equivalents, &mut self.strings);
                                self.print_spec(
                                    self.memory.final_skip(Pointer(p)),
                                    StrNumber(0),
                                );
                            }
                            38 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1731),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_char(32, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_int(
                                        self.memory.snapy_comp_ratio(Pointer(p)),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            45 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1746),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            46 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1747),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            47 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1748),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            48 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1749),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            49 => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1750),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            _ => {
                                self.printer
                                    .print(1891, &mut self.equivalents, &mut self.strings);
                            }
                        };
                    }
                    GLUE_NODE => {
                        if self.memory.subtype(Pointer(p)) >= A_LEADERS {
                            self.printer
                                .print_esc(
                                    StrNumber(347),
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
                                .print(348, &mut self.equivalents, &mut self.strings);
                            self.print_spec(
                                self.memory.llink(Pointer(p)).0,
                                StrNumber(0),
                            );
                            self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                            self.strings.pool_ptr += 1;
                            self.show_node_list(self.memory.rlink(Pointer(p)).0)?;
                            self.strings.pool_ptr -= 1;
                        } else {
                            self.printer
                                .print_esc(
                                    StrNumber(343),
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
                                            StrNumber(344),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_esc(
                                            StrNumber(345),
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
                                        StrNumber(346),
                                    );
                                };
                            }
                        };
                    }
                    MARGIN_KERN_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(324),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.equivalents
                            .print_scaled(
                                self.memory.width(Pointer(p)),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        if self.memory.subtype(Pointer(p)) == 0 {
                            self.printer
                                .print(325, &mut self.equivalents, &mut self.strings);
                        } else {
                            self.printer
                                .print(326, &mut self.equivalents, &mut self.strings);
                        };
                    }
                    KERN_NODE => {
                        if self.memory.subtype(Pointer(p)) != MU_GLUE {
                            self.printer
                                .print_esc(
                                    StrNumber(324),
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
                                    .print(349, &mut self.equivalents, &mut self.strings);
                            }
                            if self.memory.subtype(Pointer(p)) == AUTO_KERN {
                                self.printer
                                    .print(350, &mut self.equivalents, &mut self.strings);
                            }
                        } else {
                            self.printer
                                .print_esc(
                                    StrNumber(351),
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
                                .print(346, &mut self.equivalents, &mut self.strings);
                        };
                    }
                    MATH_NODE => {
                        if self.memory.subtype(Pointer(p)) > AFTER {
                            if odd(self.memory.subtype(Pointer(p))) {
                                self.printer
                                    .print_esc(
                                        StrNumber(352),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            } else {
                                self.printer
                                    .print_esc(
                                        StrNumber(353),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            };
                            if self.memory.subtype(Pointer(p)) > R_CODE {
                                self.printer
                                    .print_char(82, &mut self.equivalents, &mut self.strings);
                            } else if self.memory.subtype(Pointer(p)) > L_CODE {
                                self.printer
                                    .print_char(76, &mut self.equivalents, &mut self.strings);
                            } else {
                                self.printer
                                    .print_char(77, &mut self.equivalents, &mut self.strings);
                            };
                        } else {
                            self.printer
                                .print_esc(
                                    StrNumber(354),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            if self.memory.subtype(Pointer(p)) == BEFORE {
                                self.printer
                                    .print(355, &mut self.equivalents, &mut self.strings);
                            } else {
                                self.printer
                                    .print(356, &mut self.equivalents, &mut self.strings);
                            };
                            if self.memory.width(Pointer(p)) != 0 {
                                self.printer
                                    .print(357, &mut self.equivalents, &mut self.strings);
                                self.equivalents
                                    .print_scaled(
                                        self.memory.width(Pointer(p)),
                                        &mut self.printer,
                                        &mut self.strings,
                                    );
                            }
                        };
                    }
                    LIGATURE_NODE => {
                        self.print_font_and_char(p + 1);
                        self.printer
                            .print(358, &mut self.equivalents, &mut self.strings);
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
                                StrNumber(359),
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
                                StrNumber(360),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        if self.memory.subtype(Pointer(p)) > 0 {
                            self.printer
                                .print(361, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print_int(
                                    self.memory.subtype(Pointer(p)),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.llink(Pointer(p)).0)?;
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 124;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.rlink(Pointer(p)).0)?;
                        self.strings.pool_ptr -= 1;
                    }
                    MARK_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(362),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        if self.memory.mark_class(Pointer(p)) != 0 {
                            self.printer
                                .print_char(115, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print_int(
                                    self.memory.mark_class(Pointer(p)),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                        self.print_mark(self.memory.mark_ptr(Pointer(p)));
                    }
                    ADJUST_NODE => {
                        self.printer
                            .print_esc(
                                StrNumber(363),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        if self.memory.subtype(Pointer(p)) != 0 {
                            self.printer
                                .print(364, &mut self.equivalents, &mut self.strings);
                        }
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 46;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.adjust_ptr(Pointer(p)).0)?;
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
                                StrNumber(595),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 68;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.display_mlist(Pointer(p)).0)?;
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 84;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.text_mlist(Pointer(p)).0)?;
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 83;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(self.memory.script_mlist(Pointer(p)).0)?;
                        self.strings.pool_ptr -= 1;
                        self.strings.str_pool[self.strings.pool_ptr.index()] = 115;
                        self.strings.pool_ptr += 1;
                        self.show_node_list(
                            self.memory.script_script_mlist(Pointer(p)).0,
                        )?;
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
                                        StrNumber(1264),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            OP_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1265),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            BIN_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1266),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            REL_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1267),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            OPEN_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1268),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            CLOSE_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1269),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            PUNCT_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1270),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            INNER_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1271),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            OVER_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1272),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            UNDER_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1273),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            VCENTER_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(610),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                            }
                            RADICAL_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(604),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_delimiter(Pointer(p + 4));
                            }
                            ACCENT_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(576),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_fam_and_char(Pointer(p + 4));
                            }
                            LEFT_NOAD => {
                                self.printer
                                    .print_esc(
                                        StrNumber(1274),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.print_delimiter(Pointer(p + 1));
                            }
                            RIGHT_NOAD => {
                                if self.memory.subtype(Pointer(p)) == NORMAL {
                                    self.printer
                                        .print_esc(
                                            StrNumber(1275),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_esc(
                                            StrNumber(1276),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                self.print_delimiter(Pointer(p + 1));
                            }
                            _ => {}
                        };
                        if self.memory.type_(Pointer(p)) < LEFT_NOAD {
                            if self.memory.subtype(Pointer(p)) != NORMAL {
                                if self.memory.subtype(Pointer(p)) == LIMITS {
                                    self.printer
                                        .print_esc(
                                            StrNumber(1277),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_esc(
                                            StrNumber(1278),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                            }
                            self.print_subsidiary_data(Pointer(p + 1), 46)?;
                        }
                        self.print_subsidiary_data(Pointer(p + 2), 94)?;
                        self.print_subsidiary_data(Pointer(p + 3), 95)?;
                    }
                    FRACTION_NOAD => {
                        self.printer
                            .print_esc(
                                StrNumber(1279),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        if self.memory.width(Pointer(p)) == 1073741824 {
                            self.printer
                                .print(1280, &mut self.equivalents, &mut self.strings);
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
                                .print(1281, &mut self.equivalents, &mut self.strings);
                            self.print_delimiter(Pointer(p + 4));
                        }
                        if self.memory.small_fam(Pointer(p + 5)) != 0
                            || self.memory.small_char(Pointer(p + 5)) != MIN_QUARTERWORD
                            || self.memory.large_fam(Pointer(p + 5)) != 0
                            || self.memory.large_char(Pointer(p + 5)) != MIN_QUARTERWORD
                        {
                            self.printer
                                .print(1282, &mut self.equivalents, &mut self.strings);
                            self.print_delimiter(Pointer(p + 5));
                        }
                        self.print_subsidiary_data(Pointer(p + 2), 92)?;
                        self.print_subsidiary_data(Pointer(p + 3), 47)?;
                    }
                    _ => {
                        self.printer
                            .print(327, &mut self.equivalents, &mut self.strings);
                    }
                };
            };
            p = self.memory.link(Pointer(p)).0;
        }
        Ok(())
    }

    /// The recursive machinery is started by calling `show_box`.
    ///
    /// §222
    pub fn show_box(&mut self, mut p: Pointer) -> Result<(), Exit> {
        self.display.depth_threshold = self.equivalents.show_box_depth();
        self.display.breadth_max = self.equivalents.show_box_breadth();
        if self.display.breadth_max <= 0 {
            self.display.breadth_max = 5;
        }
        if self.strings.pool_ptr + self.display.depth_threshold >= POOL_SIZE {
            self.display.depth_threshold = POOL_SIZE - self.strings.pool_ptr.0 - 1;
        }
        self.show_node_list(p.0)?;
        self.printer.print_ln();
        Ok(())
    }
}
