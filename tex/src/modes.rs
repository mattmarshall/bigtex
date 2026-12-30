//! The semantic nest: which list is being built, and in which mode.
//!
//! Methods of [`Tex`]:
//!
//! - [`push_nest`](crate::Tex::push_nest): Enter a new semantic level, save the old.
//! - [`show_activities`](crate::Tex::show_activities): Here is a procedure that displays what TeX is working on, at all levels.
//!
//! # The semantic nest
//!
//! Part 16 of the book, §214 to §222.
//!
//! ## §215
//!
//! The state of affairs at any semantic level can be represented by
//! five values:
//!
//! - [`mode`] is the number representing the semantic mode, as
//! just explained.
//!
//! - [`head`] is a [`pointer`] to a list head for the list being built;
//! [`link(head)`] therefore points to the first element of the list, or
//! to `null` if the list is empty.
//!
//! - [`tail`] is a [`pointer`] to the final node of the list being
//! built; thus, `tail=head` if and only if the list is empty.
//!
//! - [`prev_graf`] is the number of lines of the current paragraph that
//! have already been put into the present vertical list.
//!
//! - `aux` is an auxiliary `memory_word` that gives further information
//! that is needed to characterize the situation.
//!
//! In vertical mode, `aux` is also known as [`prev_depth`]; it is the scaled
//! value representing the depth of the previous box, for use in baseline
//! calculations, or it is `<=-1000`pt if the next box on the vertical list is to
//! be exempt from baseline calculations.  In horizontal mode, `aux` is also
//! known as [`space_factor`] and [`clang`]; it holds the current space factor used in
//! spacing calculations, and the current language used for hyphenation.
//! (The value of [`clang`] is undefined in restricted horizontal mode.)
//! In math mode, `aux` is also known as [`incompleat_noad`]; if
//! not `null`, it points to a record that represents the numerator of a
//! generalized fraction for which the denominator is currently being formed
//! in the current list.
//!
//! There is also a sixth quantity, [`mode_line`], which correlates
//! the semantic nest with the user’s input; [`mode_line`] contains the source
//! line number at which the current level of nesting was entered. The negative
//! of this line number is the [`mode_line`] at the level of the
//! user’s output routine.
//!
//! In horizontal mode, the [`prev_graf`] field is used for initial language data.
//!
//! The semantic nest is an array called [`nest`] that holds the [`mode`], [`head`],
//! [`tail`], [`prev_graf`], `aux`, and [`mode_line`] values for all semantic levels
//! below the currently active one. Information about the currently active
//! level is kept in the global quantities [`mode`], [`head`], [`tail`], [`prev_graf`],
//! `aux`, and [`mode_line`], which live in a Pascal record that is ready to
//! be pushed onto [`nest`] if necessary.
//!
//! ## §217
//!
//! Here is a common way to make the current list grow:
//!
//! ## §218
//!
//! We will see later that the vertical list at the bottom semantic level is split
//! into two parts; the “current page” runs from `page_head` to [`page_tail`],
//! and the “contribution list” runs from `contrib_head` to [`tail`] of
//! semantic level zero. The idea is that contributions are first formed in
//! vertical mode, then “contributed” to the current page (during which time
//! the page-breaking decisions are made). For now, we don’t need to know
//! any more details about the page-building process.
//!
//! [`clang`]: crate::modes::SemanticNest::clang
//! [`head`]: crate::modes::SemanticNest::head
//! [`incompleat_noad`]: crate::modes::SemanticNest::incompleat_noad
//! [`link(head)`]: crate::memory::Memory::link
//! [`mode`]: crate::modes::SemanticNest::mode
//! [`mode_line`]: crate::modes::SemanticNest::mode_line
//! [`nest`]: field@crate::modes::SemanticNest::nest
//! [`page_tail`]: field@crate::page::PageBuilder::page_tail
//! [`pointer`]: crate::memory::Pointer
//! [`prev_depth`]: crate::modes::SemanticNest::prev_depth
//! [`prev_graf`]: crate::modes::SemanticNest::prev_graf
//! [`space_factor`]: crate::modes::SemanticNest::space_factor
//! [`tail`]: crate::modes::SemanticNest::tail

use crate::Tex;
use crate::config::{EMPTY, NEST_SIZE};
use crate::strings::{StrNumber, StringPool};
use crate::arith::Scaled;
use crate::print::Printer;
use crate::errors::Exit;
use crate::memory::{Memory, Pointer};
use crate::memory::word::MemoryWord;
use crate::memory::nodes::INS_NODE;
use crate::equivalents::Equivalents;
use crate::page::SPLIT_UP;
use pascal_rt::{Zero, boxed, zero};

/// Horizontal mode.
///
/// §214
pub const HMODE: i32 = 102;

/// Math mode.
///
/// §214
pub const MMODE: i32 = 203;

/// Vertical mode.
///
/// §214
pub const VMODE: i32 = 1;

/// §215
#[derive(Clone, Copy)]
pub struct ListStateRecord {
    pub mode_field: i32,
    pub head_field: Pointer,
    pub tail_field: Pointer,
    pub pg_field: i32,
    pub ml_field: i32,
    pub aux_field: MemoryWord,
}

impl Zero for ListStateRecord {
    fn zero() -> Self {
        ListStateRecord {
            mode_field: 0,
            head_field: Pointer(0),
            tail_field: Pointer(0),
            pg_field: 0,
            ml_field: 0,
            aux_field: zero(),
        }
    }
}

/// The semantic nest: which list is being built, and in which mode.
pub struct SemanticNest {
    /// §216
    pub nest: Box<[ListStateRecord]>,
    /// First unused location of [`nest`].
    ///
    /// §216
    ///
    /// [`nest`]: field@crate::modes::SemanticNest::nest
    pub nest_ptr: i32,
    /// Maximum of [`nest_ptr`] when pushing.
    ///
    /// §216
    ///
    /// [`nest_ptr`]: field@crate::modes::SemanticNest::nest_ptr
    pub max_nest_stack: i32,
    /// The “top” semantic state.
    ///
    /// §216
    pub cur_list: ListStateRecord,
    /// Most recent mode shown by `\tracingcommands`.
    ///
    /// §216
    pub shown_mode: i32,
}

impl Default for SemanticNest {
    fn default() -> Self {
        SemanticNest {
            nest: boxed(1001),
            nest_ptr: 0,
            max_nest_stack: 0,
            cur_list: zero(),
            shown_mode: 0,
        }
    }
}

impl Equivalents {
    /// Prints the mode represented by `m`.
    ///
    /// TeX is typically in the midst of building many lists at once. For example,
    /// when a math formula is being processed, TeX is in math mode and
    /// working on an mlist; this formula has temporarily interrupted TeX from
    /// being in horizontal mode and building the hlist of a paragraph; and this
    /// paragraph has temporarily interrupted TeX from being in vertical mode
    /// and building the vlist for the next page of a document. Similarly, when a
    /// `\vbox` occurs inside of an `\hbox`, TeX is temporarily
    /// interrupted from working in restricted horizontal mode, and it enters
    /// internal vertical mode.  The “semantic nest” is a stack that
    /// keeps track of what lists and modes are currently suspended.
    ///
    /// At each level of processing we are in one of six modes:
    ///
    /// - [`vmode`] stands for vertical mode (the page builder);
    ///
    /// - [`hmode`] stands for horizontal mode (the paragraph builder);
    ///
    /// - [`mmode`] stands for displayed formula mode;
    ///
    /// - `-vmode` stands for internal vertical mode (e.g., in a `\vbox`);
    ///
    /// - `-hmode` stands for restricted horizontal mode (e.g., in an `\hbox`);
    ///
    /// - `-mmode` stands for math formula mode (not displayed).
    ///
    /// The mode is temporarily set to zero while processing `\write`
    /// texts.
    ///
    /// Numeric values are assigned to [`vmode`], [`hmode`], and [`mmode`] so that
    /// TeX’s “big semantic switch” can select the appropriate thing to
    /// do by computing the value `abs(mode)+cur_cmd`, where [`mode`] is the current
    /// mode and [`cur_cmd`] is the current command code.
    ///
    /// §214
    ///
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    /// [`hmode`]: crate::modes::HMODE
    /// [`mmode`]: crate::modes::MMODE
    /// [`mode`]: crate::modes::SemanticNest::mode
    /// [`vmode`]: crate::modes::VMODE
    pub fn print_mode(
        &mut self,
        mut m: i32,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        if m > 0 {
            match m / 101 {
                0 => {
                    printer.print(354, self, strings);
                }
                1 => {
                    printer.print(355, self, strings);
                }
                2 => {
                    printer.print(356, self, strings);
                }
                _ => {}
            };
        } else if m == 0 {
            printer.print(357, self, strings);
        } else {
            match -m / 101 {
                0 => {
                    printer.print(358, self, strings);
                }
                1 => {
                    printer.print(359, self, strings);
                }
                2 => {
                    printer.print(342, self, strings);
                }
                _ => {}
            };
        };
        printer.print(360, self, strings);
    }
}

impl SemanticNest {
    /// Current mode.
    ///
    /// §216
    pub fn mode(&self) -> i32 {
        self.cur_list.mode_field
    }

    /// Current mode.
    ///
    /// §216
    pub fn set_mode(&mut self, v: i32) {
        self.cur_list.mode_field = v;
    }

    /// Header node of current list.
    ///
    /// §216
    pub fn head(&self) -> Pointer {
        self.cur_list.head_field
    }

    /// Header node of current list.
    ///
    /// §216
    pub fn set_head(&mut self, v: Pointer) {
        self.cur_list.head_field = v;
    }

    /// Final node on current list.
    ///
    /// §216
    pub fn tail(&self) -> Pointer {
        self.cur_list.tail_field
    }

    /// Final node on current list.
    ///
    /// §216
    pub fn set_tail(&mut self, v: Pointer) {
        self.cur_list.tail_field = v;
    }

    /// Number of paragraph lines accumulated.
    ///
    /// §216
    pub fn prev_graf(&self) -> i32 {
        self.cur_list.pg_field
    }

    /// Number of paragraph lines accumulated.
    ///
    /// §216
    pub fn set_prev_graf(&mut self, v: i32) {
        self.cur_list.pg_field = v;
    }

    /// The name of `aux` in vertical mode.
    ///
    /// §216
    pub fn prev_depth(&self) -> i32 {
        self.cur_list.aux_field.int()
    }

    /// The name of `aux` in vertical mode.
    ///
    /// §216
    pub fn set_prev_depth(&mut self, v: i32) {
        self.cur_list.aux_field.set_int(v);
    }

    /// Part of `aux` in horizontal mode.
    ///
    /// §216
    pub fn space_factor(&self) -> i32 {
        self.cur_list.aux_field.hh_lh()
    }

    /// Part of `aux` in horizontal mode.
    ///
    /// §216
    pub fn set_space_factor(&mut self, v: i32) {
        self.cur_list.aux_field.set_hh_lh(v);
    }

    /// The other part of `aux` in horizontal mode.
    ///
    /// §216
    pub fn clang(&self) -> i32 {
        self.cur_list.aux_field.hh_rh()
    }

    /// The other part of `aux` in horizontal mode.
    ///
    /// §216
    pub fn set_clang(&mut self, v: i32) {
        self.cur_list.aux_field.set_hh_rh(v);
    }

    /// The name of `aux` in math mode.
    ///
    /// §216
    pub fn incompleat_noad(&self) -> Pointer {
        Pointer(self.cur_list.aux_field.int())
    }

    /// The name of `aux` in math mode.
    ///
    /// §216
    pub fn set_incompleat_noad(&mut self, v: Pointer) {
        self.cur_list.aux_field.set_int(v.0);
    }

    /// Source file line number at beginning of list.
    ///
    /// §216
    pub fn mode_line(&self) -> i32 {
        self.cur_list.ml_field
    }

    /// Source file line number at beginning of list.
    ///
    /// §216
    pub fn set_mode_line(&mut self, v: i32) {
        self.cur_list.ml_field = v;
    }

    /// Leave a semantic level, re-enter the old.
    ///
    /// Conversely, when TeX is finished on the current level, the former
    /// state is restored by calling `pop_nest`. This routine will never be
    /// called at the lowest semantic level, nor will it be called unless [`head`]
    /// is a node that should be returned to free memory.
    ///
    /// §220
    ///
    /// [`head`]: crate::modes::SemanticNest::head
    pub fn pop_nest(&mut self, memory: &mut Memory) {
        memory.set_link(self.head(), memory.avail);
        memory.avail = self.head();
        memory.dyn_used -= 1;
        self.nest_ptr -= 1;
        self.cur_list = self.nest[self.nest_ptr as usize];
    }
}

/// # The semantic nest: which list is being built, and in which mode
///
/// See [`modes`](crate::modes).
impl Tex {
    /// Enter a new semantic level, save the old.
    ///
    /// When TeX’s work on one level is interrupted, the state is saved by
    /// calling `push_nest`. This routine changes [`head`] and [`tail`] so that
    /// a new (empty) list is begun; it does not change [`mode`] or `aux`.
    ///
    /// §219
    ///
    /// [`head`]: crate::modes::SemanticNest::head
    /// [`mode`]: crate::modes::SemanticNest::mode
    /// [`tail`]: crate::modes::SemanticNest::tail
    pub fn push_nest(&mut self) -> Result<(), Exit> {
        if self.modes.nest_ptr > self.modes.max_nest_stack {
            self.modes.max_nest_stack = self.modes.nest_ptr;
            if self.modes.nest_ptr == NEST_SIZE {
                return Err(Exit::Overflow(StrNumber(361), NEST_SIZE));
            }
        }
        self.modes.nest[self.modes.nest_ptr as usize] = self.modes.cur_list;
        self.modes.nest_ptr += 1;
        let t0 = self.get_avail()?;
        self.modes.set_head(t0);
        self.modes.set_tail(self.modes.head());
        self.modes.set_prev_graf(0);
        self.modes.set_mode_line(self.input.line);
        Ok(())
    }

    /// Here is a procedure that displays what TeX is working on, at all levels.
    ///
    /// §221
    pub fn show_activities(&mut self) {
        let mut p: i32 = 0;
        let mut m: i32 = 0;
        let mut a: MemoryWord = zero();
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut t: i32 = 0;
        self.modes.nest[self.modes.nest_ptr as usize] = self.modes.cur_list;
        self.printer.print_nl(StrNumber(337), &mut self.equivalents, &mut self.strings);
        self.printer.print_ln();
        for i0 in (0..=self.modes.nest_ptr).rev() {
            p = i0;
            m = self.modes.nest[p as usize].mode_field;
            a = self.modes.nest[p as usize].aux_field;
            self.printer
                .print_nl(StrNumber(362), &mut self.equivalents, &mut self.strings);
            self.equivalents.print_mode(m, &mut self.printer, &mut self.strings);
            self.printer.print(363, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    (self.modes.nest[p as usize].ml_field).abs(),
                    &mut self.equivalents,
                    &mut self.strings,
                );
            if m == HMODE {
                if self.modes.nest[p as usize].pg_field != 8585216 {
                    self.printer.print(364, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_int(
                            self.modes.nest[p as usize].pg_field % 65536,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(365, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_int(
                            self.modes.nest[p as usize].pg_field / 4194304,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_char(44, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_int(
                            self.modes.nest[p as usize].pg_field / 65536 % 64,
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_char(41, &mut self.equivalents, &mut self.strings);
                }
            }
            if self.modes.nest[p as usize].ml_field < 0 {
                self.printer.print(366, &mut self.equivalents, &mut self.strings);
            }
            if p == 0 {
                if 4999997 != self.page.page_tail {
                    self.printer
                        .print_nl(
                            StrNumber(982),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    if self.page.output_active {
                        self.printer
                            .print(983, &mut self.equivalents, &mut self.strings);
                    }
                    self.show_box(self.memory.link(Pointer(4999997)));
                    if self.page.page_contents > EMPTY {
                        self.printer
                            .print_nl(
                                StrNumber(984),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.print_totals();
                        self.printer
                            .print_nl(
                                StrNumber(985),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.equivalents
                            .print_scaled(
                                self.page.page_goal(),
                                &mut self.printer,
                                &mut self.strings,
                            );
                        r = self.memory.link(Pointer(4999999));
                        while r != 4999999 {
                            self.printer.print_ln();
                            self.printer
                                .print_esc(
                                    StrNumber(329),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            t = self.memory.subtype(r);
                            self.printer
                                .print_int(t, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print(986, &mut self.equivalents, &mut self.strings);
                            if self.equivalents.count(t) == 1000 {
                                t = self.memory.height(r).0;
                            } else {
                                t = (self.arith.x_over_n(self.memory.height(r), 1000)
                                    * self.equivalents.count(t))
                                    .0;
                            };
                            self.equivalents
                                .print_scaled(
                                    Scaled(t),
                                    &mut self.printer,
                                    &mut self.strings,
                                );
                            if self.memory.type_(r) == SPLIT_UP {
                                q = Pointer(4999997);
                                t = 0;
                                loop {
                                    q = self.memory.link(q);
                                    if self.memory.type_(q) == INS_NODE
                                        && self.memory.subtype(q) == self.memory.subtype(r)
                                    {
                                        t += 1;
                                    }
                                    if q == self.memory.broken_ins(r) {
                                        break;
                                    }
                                };
                                self.printer
                                    .print(987, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_int(t, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print(988, &mut self.equivalents, &mut self.strings);
                            }
                            r = self.memory.link(r);
                        }
                    }
                }
                if self.memory.link(Pointer(4999998)) != 0 {
                    self.printer
                        .print_nl(
                            StrNumber(367),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                }
            }
            self.show_box(self.memory.link(self.modes.nest[p as usize].head_field));
            match (m).abs() / 101 {
                0 => {
                    self.printer
                        .print_nl(
                            StrNumber(368),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    if a.int() <= -65536000 {
                        self.printer
                            .print(369, &mut self.equivalents, &mut self.strings);
                    } else {
                        self.equivalents
                            .print_scaled(
                                Scaled(a.int()),
                                &mut self.printer,
                                &mut self.strings,
                            );
                    };
                    if self.modes.nest[p as usize].pg_field != 0 {
                        self.printer
                            .print(370, &mut self.equivalents, &mut self.strings);
                        self.printer
                            .print_int(
                                self.modes.nest[p as usize].pg_field,
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(371, &mut self.equivalents, &mut self.strings);
                        if self.modes.nest[p as usize].pg_field != 1 {
                            self.printer
                                .print_char(115, &mut self.equivalents, &mut self.strings);
                        }
                    }
                }
                1 => {
                    self.printer
                        .print_nl(
                            StrNumber(372),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer
                        .print_int(a.hh_lh(), &mut self.equivalents, &mut self.strings);
                    if m > 0 {
                        if a.hh_rh() > 0 {
                            self.printer
                                .print(373, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print_int(
                                    a.hh_rh(),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                        }
                    }
                }
                2 => {
                    if a.int() != 0 {
                        self.printer
                            .print(374, &mut self.equivalents, &mut self.strings);
                        self.show_box(Pointer(a.int()));
                    }
                }
                _ => {}
            };
        }
    }
}
