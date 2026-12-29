//! Part 16: The semantic nest
//!
//! # §215
//!
//! The state of affairs at any semantic level can be represented by
//! five values:
//!
//! - `mode` is the number representing the semantic mode, as
//! just explained.
//!
//! - `head` is a `pointer` to a list head for the list being built;
//! `link(head)` therefore points to the first element of the list, or
//! to `null` if the list is empty.
//!
//! - `tail` is a `pointer` to the final node of the list being
//! built; thus, `tail=head` if and only if the list is empty.
//!
//! - `prev_graf` is the number of lines of the current paragraph that
//! have already been put into the present vertical list.
//!
//! - `aux` is an auxiliary `memory_word` that gives further information
//! that is needed to characterize the situation.
//!
//! In vertical mode, `aux` is also known as `prev_depth`; it is the scaled
//! value representing the depth of the previous box, for use in baseline
//! calculations, or it is `<=-1000`pt if the next box on the vertical list is to
//! be exempt from baseline calculations.  In horizontal mode, `aux` is also
//! known as `space_factor` and `clang`; it holds the current space factor used in
//! spacing calculations, and the current language used for hyphenation.
//! (The value of `clang` is undefined in restricted horizontal mode.)
//! In math mode, `aux` is also known as `incompleat_noad`; if
//! not `null`, it points to a record that represents the numerator of a
//! generalized fraction for which the denominator is currently being formed
//! in the current list.
//!
//! There is also a sixth quantity, `mode_line`, which correlates
//! the semantic nest with the user’s input; `mode_line` contains the source
//! line number at which the current level of nesting was entered. The negative
//! of this line number is the `mode_line` at the level of the
//! user’s output routine.
//!
//! In horizontal mode, the `prev_graf` field is used for initial language data.
//!
//! The semantic nest is an array called `nest` that holds the `mode`, `head`,
//! `tail`, `prev_graf`, `aux`, and `mode_line` values for all semantic levels
//! below the currently active one. Information about the currently active
//! level is kept in the global quantities `mode`, `head`, `tail`, `prev_graf`,
//! `aux`, and `mode_line`, which live in a Pascal record that is ready to
//! be pushed onto `nest` if necessary.
//!
//! # §217
//!
//! Here is a common way to make the current list grow:
//!
//! # §218
//!
//! We will see later that the vertical list at the bottom semantic level is split
//! into two parts; the “current page” runs from `page_head` to `page_tail`,
//! and the “contribution list” runs from `contrib_head` to `tail` of
//! semantic level zero. The idea is that contributions are first formed in
//! vertical mode, then “contributed” to the current page (during which time
//! the page-breaking decisions are made). For now, we don’t need to know
//! any more details about the page-building process.
use super::*;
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
impl Tex {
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
    pub fn head(&self) -> i32 {
        self.cur_list.head_field
    }
    /// Header node of current list.
    ///
    /// §216
    pub fn set_head(&mut self, v: i32) {
        self.cur_list.head_field = v;
    }
    /// Final node on current list.
    ///
    /// §216
    pub fn tail(&self) -> i32 {
        self.cur_list.tail_field
    }
    /// Final node on current list.
    ///
    /// §216
    pub fn set_tail(&mut self, v: i32) {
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
    pub fn incompleat_noad(&self) -> i32 {
        self.cur_list.aux_field.int()
    }
    /// The name of `aux` in math mode.
    ///
    /// §216
    pub fn set_incompleat_noad(&mut self, v: i32) {
        self.cur_list.aux_field.set_int(v);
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
    /// - `vmode` stands for vertical mode (the page builder);
    ///
    /// - `hmode` stands for horizontal mode (the paragraph builder);
    ///
    /// - `mmode` stands for displayed formula mode;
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
    /// Numeric values are assigned to `vmode`, `hmode`, and `mmode` so that
    /// TeX’s “big semantic switch” can select the appropriate thing to
    /// do by computing the value `abs(mode)+cur_cmd`, where `mode` is the current
    /// mode and `cur_cmd` is the current command code.
    ///
    /// §214
    pub fn print_mode(&mut self, mut m: i32) {
        if m > 0 {
            match m / 101 {
                0 => {
                    self.print(354);
                }
                1 => {
                    self.print(355);
                }
                2 => {
                    self.print(356);
                }
                _ => {}
            };
        } else if m == 0 {
            self.print(357);
        } else {
            match -m / 101 {
                0 => {
                    self.print(358);
                }
                1 => {
                    self.print(359);
                }
                2 => {
                    self.print(342);
                }
                _ => {}
            };
        };
        self.print(360);
    }
    /// Enter a new semantic level, save the old.
    ///
    /// When TeX’s work on one level is interrupted, the state is saved by
    /// calling `push_nest`. This routine changes `head` and `tail` so that
    /// a new (empty) list is begun; it does not change `mode` or `aux`.
    ///
    /// §219
    pub fn push_nest(&mut self) {
        if self.nest_ptr > self.max_nest_stack {
            self.max_nest_stack = self.nest_ptr;
            if self.nest_ptr == NEST_SIZE {
                self.overflow(361, NEST_SIZE);
            }
        }
        self.nest[self.nest_ptr as usize] = self.cur_list;
        self.nest_ptr += 1;
        let t0 = self.get_avail();
        self.set_head(t0);
        self.set_tail(self.head());
        self.set_prev_graf(0);
        self.set_mode_line(self.line);
    }
    /// Leave a semantic level, re-enter the old.
    ///
    /// Conversely, when TeX is finished on the current level, the former
    /// state is restored by calling `pop_nest`. This routine will never be
    /// called at the lowest semantic level, nor will it be called unless `head`
    /// is a node that should be returned to free memory.
    ///
    /// §220
    pub fn pop_nest(&mut self) {
        self.set_link(self.head(), self.avail);
        self.avail = self.head();
        self.dyn_used -= 1;
        self.nest_ptr -= 1;
        self.cur_list = self.nest[self.nest_ptr as usize];
    }
    /// Here is a procedure that displays what TeX is working on, at all levels.
    ///
    /// §221
    pub fn show_activities(&mut self) {
        let mut p: i32 = 0;
        let mut m: i32 = 0;
        let mut a: MemoryWord = zero();
        let mut q: i32 = 0;
        let mut r: i32 = 0;
        let mut t: i32 = 0;
        self.nest[self.nest_ptr as usize] = self.cur_list;
        self.print_nl(337);
        self.print_ln();
        for i0 in (0..=self.nest_ptr).rev() {
            p = i0;
            m = self.nest[p as usize].mode_field;
            a = self.nest[p as usize].aux_field;
            self.print_nl(362);
            self.print_mode(m);
            self.print(363);
            self.print_int((self.nest[p as usize].ml_field).abs());
            if m == HMODE {
                if self.nest[p as usize].pg_field != 8585216 {
                    self.print(364);
                    self.print_int(self.nest[p as usize].pg_field % 65536);
                    self.print(365);
                    self.print_int(self.nest[p as usize].pg_field / 4194304);
                    self.print_char(44);
                    self.print_int(self.nest[p as usize].pg_field / 65536 % 64);
                    self.print_char(41);
                }
            }
            if self.nest[p as usize].ml_field < 0 {
                self.print(366);
            }
            if p == 0 {
                if 4999997 != self.page_tail {
                    self.print_nl(982);
                    if self.output_active {
                        self.print(983);
                    }
                    self.show_box(self.link(4999997));
                    if self.page_contents > EMPTY {
                        self.print_nl(984);
                        self.print_totals();
                        self.print_nl(985);
                        self.print_scaled(self.page_goal());
                        r = self.link(4999999);
                        while r != 4999999 {
                            self.print_ln();
                            self.print_esc(329);
                            t = self.subtype(r);
                            self.print_int(t);
                            self.print(986);
                            if self.count(t) == 1000 {
                                t = self.height(r);
                            } else {
                                t = self.x_over_n(self.height(r), 1000) * self.count(t);
                            };
                            self.print_scaled(t);
                            if self.type_(r) == SPLIT_UP {
                                q = 4999997;
                                t = 0;
                                loop {
                                    q = self.link(q);
                                    if self.type_(q) == INS_NODE
                                        && self.subtype(q) == self.subtype(r)
                                    {
                                        t += 1;
                                    }
                                    if q == self.broken_ins(r) {
                                        break;
                                    }
                                };
                                self.print(987);
                                self.print_int(t);
                                self.print(988);
                            }
                            r = self.link(r);
                        }
                    }
                }
                if self.link(4999998) != 0 {
                    self.print_nl(367);
                }
            }
            self.show_box(self.link(self.nest[p as usize].head_field));
            match (m).abs() / 101 {
                0 => {
                    self.print_nl(368);
                    if a.int() <= -65536000 {
                        self.print(369);
                    } else {
                        self.print_scaled(a.int());
                    };
                    if self.nest[p as usize].pg_field != 0 {
                        self.print(370);
                        self.print_int(self.nest[p as usize].pg_field);
                        self.print(371);
                        if self.nest[p as usize].pg_field != 1 {
                            self.print_char(115);
                        }
                    }
                }
                1 => {
                    self.print_nl(372);
                    self.print_int(a.hh_lh());
                    if m > 0 {
                        if a.hh_rh() > 0 {
                            self.print(373);
                            self.print_int(a.hh_rh());
                        }
                    }
                }
                2 => {
                    if a.int() != 0 {
                        self.print(374);
                        self.show_box(a.int());
                    }
                }
                _ => {}
            };
        }
    }
}
