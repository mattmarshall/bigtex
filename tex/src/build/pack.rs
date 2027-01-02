//! Packaging lists into boxes.
//!
//! Methods of [`Tex`]:
//!
//! - [`scan_spec`](crate::Tex::scan_spec): Scans a box specification and left brace.
//! - [`hpack`](crate::Tex::hpack): Here now is `hpack`, which contains few if any surprises.
//! - [`vpackage`](crate::Tex::vpackage): The `vpack` subroutine is actually a special case of a slightly more general routine called `vpackage`, which has four parameters.
//! - [`append_to_vlist`](crate::Tex::append_to_vlist): When a box is being appended to the current vertical list, the baselineskip calculation is handled by the `append_to_vlist` routine.
//!
//! # Packaging
//!
//! Part 33 of the book, §647 to §682.
//!
//! ## §647
//!
//! We’re essentially done with the parts of TeX that are concerned with
//! the input ([`get_next`]) and the output ([`ship_out`]). So it’s time to
//! get heavily into the remaining part, which does the real work of typesetting.
//!
//! After lists are constructed, TeX wraps them up and puts them into boxes.
//! Two major subroutines are given the responsibility for this task: [`hpack`]
//! applies to horizontal lists (hlists) and `vpack` applies to vertical lists
//! (vlists). The main duty of [`hpack`] and `vpack` is to compute the dimensions
//! of the resulting boxes, and to adjust the glue if one of those dimensions
//! is pre-specified. The computed sizes normally enclose all of the material
//! inside the new box; but some items may stick out if negative glue is used,
//! if the box is overfull, or if a `\vbox` includes other boxes that have
//! been shifted left.
//!
//! The subroutine call [`hpack(p,w,m)`] returns a pointer to an [`hlist_node`]
//! for a box containing the hlist that starts at `p`. Parameter `w` specifies
//! a width; and parameter `m` is either ‘[`exactly`]’ or ‘[`additional`]’.  Thus,
//! [`hpack(p,w,exactly)`] produces a box whose width is exactly `w`, while
//! [`hpack(p,w,additional)`] yields a box whose width is the natural width plus
//! `w`.  It is convenient to define a macro called ‘`natural`’ to cover the
//! most common case, so that we can say [`hpack(p,natural)`] to get a box that
//! has the natural width of list `p`.
//!
//! Similarly, `vpack(p,w,m)` returns a pointer to a [`vlist_node`] for a
//! box containing the vlist that starts at `p`. In this case `w` represents
//! a height instead of a width; the parameter `m` is interpreted as in [`hpack`].
//!
//! ## §649
//!
//! To figure out the glue setting, [`hpack`] and `vpack` determine how much
//! stretchability and shrinkability are present, considering all four orders
//! of infinity. The highest order of infinity that has a nonzero coefficient
//! is then used as if no other orders were present.
//!
//! For example, suppose that the given list contains six glue nodes with
//! the respective stretchabilities 3pt, 8fill, 5fil, 6pt, `-3`fil, `-8`fill.
//! Then the total is essentially 2fil; and if a total additional space of 6pt
//! is to be achieved by stretching, the actual amounts of stretch will be
//! 0pt, 0pt, 15pt, 0pt, `-9`pt, and 0pt, since only ‘fil’ glue will be
//! considered. (The ‘fill’ glue is therefore not really stretching infinitely
//! with respect to ‘fil’; nobody would actually want that to happen.)
//!
//! The arrays [`total_stretch`] and [`total_shrink`] are used to determine how much
//! glue of each kind is present. A global variable [`last_badness`] is used
//! to implement `\badness`.
//!
//! ## §650
//!
//! If the global variable [`adjust_tail`] is non-null, the [`hpack`] routine
//! also removes all occurrences of [`ins_node`], [`mark_node`], and [`adjust_node`]
//! items and appends the resulting material onto the list that ends at
//! location [`adjust_tail`].
//!
//! ## §656
//!
//! The code here implicitly uses the fact that running dimensions are
//! indicated by `null_flag`, which will be ignored in the calculations
//! because it is a highly negative number.
//!
//! ## §657
//!
//! The following code is part of TeX’s inner loop; i.e., adding another
//! character of text to the user’s input will cause each of these instructions
//! to be exercised one more time.
//!
//! ## §658
//!
//! Although node `q` is not necessarily the immediate predecessor of node `p`,
//! it always points to some node in the list preceding `p`. Thus, we can delete
//! nodes by moving `q` when necessary. The algorithm takes linear time, and the
//! extra computation does not intrude on the inner loop unless it is necessary
//! to make a deletion.
//!
//! ## §660
//!
//! When we get to the present part of the program, `x` is the natural width
//! of the box being packaged.
//!
//! ## §664
//!
//! In order to provide a decent indication of where an overfull or underfull
//! box originated, we use a global variable [`pack_begin_line`] that is
//! set nonzero only when [`hpack`] is being called by the paragraph builder
//! or the alignment finishing routine.
//!
//! ## §675
//!
//! When we get to the present part of the program, `x` is the natural height
//! of the box being packaged.
//!
//! [`additional`]: crate::build::pack::ADDITIONAL
//! [`adjust_node`]: crate::memory::nodes::ADJUST_NODE
//! [`adjust_tail`]: field@crate::build::pack::Packing::adjust_tail
//! [`exactly`]: crate::build::pack::EXACTLY
//! [`get_next`]: crate::Tex::get_next
//! [`hlist_node`]: crate::memory::nodes::HLIST_NODE
//! [`hpack`]: crate::Tex::hpack
//! [`hpack(p,natural)`]: crate::Tex::hpack
//! [`hpack(p,w,additional)`]: crate::Tex::hpack
//! [`hpack(p,w,exactly)`]: crate::Tex::hpack
//! [`hpack(p,w,m)`]: crate::Tex::hpack
//! [`ins_node`]: crate::memory::nodes::INS_NODE
//! [`last_badness`]: field@crate::build::pack::Packing::last_badness
//! [`mark_node`]: crate::memory::nodes::MARK_NODE
//! [`pack_begin_line`]: field@crate::build::pack::Packing::pack_begin_line
//! [`ship_out`]: crate::Tex::ship_out
//! [`total_shrink`]: field@crate::build::pack::Packing::total_shrink
//! [`total_stretch`]: field@crate::build::pack::Packing::total_stretch
//! [`vlist_node`]: crate::memory::nodes::VLIST_NODE

use crate::Tex;
use crate::config::FONT_BASE;
use crate::strings::StrNumber;
use crate::arith::{Scaled, badness};
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::memory::word::{FourQuarters, MIN_QUARTERWORD};
use crate::memory::nodes::*;
use crate::equivalents::{BASELINE_SKIP_CODE, LINE_SKIP_CODE};
use crate::equivalents::groups::GroupCode;
use crate::fonts::InternalFontNumber;
use pascal_rt::{boxed, zero};

/// A box dimension is increased from the natural one.
///
/// §647
pub const ADDITIONAL: i32 = 1;

/// A box dimension is pre-specified.
///
/// §647
pub const EXACTLY: i32 = 0;

/// Packaging lists into boxes.
pub struct Packing {
    /// Glue found by [`hpack`] or `vpack`.
    ///
    /// §649
    ///
    /// [`hpack`]: crate::Tex::hpack
    pub total_stretch: Box<[Scaled]>,
    /// Glue found by [`hpack`] or `vpack`.
    ///
    /// §649
    ///
    /// [`hpack`]: crate::Tex::hpack
    pub total_shrink: Box<[Scaled]>,
    /// Badness of the most recently packaged box.
    ///
    /// §649
    pub last_badness: i32,
    /// Tail of adjustment list.
    ///
    /// §650
    pub adjust_tail: Pointer,
    /// Source file line where the current paragraph or alignment began; a negative value denotes alignment.
    ///
    /// §664
    pub pack_begin_line: i32,
}

impl Default for Packing {
    fn default() -> Self {
        Packing {
            total_stretch: boxed(4),
            total_shrink: boxed(4),
            last_badness: 0,
            adjust_tail: Pointer(0),
            pack_begin_line: 0,
        }
    }
}

/// # Packaging lists into boxes
///
/// See [`build::pack`](crate::build::pack).
impl Tex {
    /// Scans a box specification and left brace.
    ///
    /// The parameters to [`hpack`] and `vpack` correspond to TeX’s primitives
    /// like ‘`\hbox` `to` `300pt`’, ‘`\hbox` `spread` `10pt`’; note
    /// that ‘`\hbox`’ with no dimension following it is equivalent to
    /// ‘`\hbox` `spread` `0pt`’.  The `scan_spec` subroutine scans such
    /// constructions in the user’s input, including the mandatory left brace that
    /// follows them, and it puts the specification onto [`save_stack`] so that the
    /// desired box can later be obtained by executing the following code:
    ///
    /// ~~~text
    /// \vbox{\halign{#\hfil\cr
    /// |save_ptr:=save_ptr-2;|\cr
    /// |hpack(p,saved(1),saved(0)).|\cr}}
    /// ~~~
    ///
    /// Special care is necessary to ensure that the special [`save_stack`] codes
    /// are placed just below the new group code, because scanning can change
    /// [`save_stack`] when `\csname` appears.
    ///
    /// §648
    ///
    /// [`hpack`]: crate::Tex::hpack
    /// [`save_stack`]: field@crate::equivalents::groups::Groups::save_stack
    pub fn scan_spec(
        &mut self,
        mut c: GroupCode,
        mut three_codes: bool,
    ) -> Result<(), Exit> {
        let mut s: i32 = 0;
        let mut spec_code: i32 = 0;
        'l40: {
            if three_codes {
                s = self.groups.saved(0);
            }
            if self.scan_keyword(StrNumber(844))? {
                spec_code = EXACTLY;
            } else if self.scan_keyword(StrNumber(845))? {
                spec_code = ADDITIONAL;
            } else {
                spec_code = ADDITIONAL;
                self.scanner.cur_val = 0;
                break 'l40;
            };
            self.scan_dimen(false, false, false)?;
        };
        if three_codes {
            self.groups.set_saved(0, s);
            self.groups.save_ptr += 1;
        }
        self.groups.set_saved(0, spec_code);
        self.groups.set_saved(1, self.scanner.cur_val);
        self.groups.save_ptr += 2;
        self.groups.new_save_level(c)?;
        self.scan_left_brace()?;
        Ok(())
    }

    /// Here now is `hpack`, which contains few if any surprises.
    ///
    /// §652
    pub fn hpack(
        &mut self,
        mut p: Pointer,
        mut w: Scaled,
        mut m: i32,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut h: Scaled = Scaled(0);
        let mut d: Scaled = Scaled(0);
        let mut x: Scaled = Scaled(0);
        let mut s: Scaled = Scaled(0);
        let mut g: Pointer = Pointer(0);
        let mut o: i32 = 0;
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut i: FourQuarters = zero();
        let mut hd: i32 = 0;
        'l10: {
            'l50: {
                self.packing.last_badness = 0;
                r = self.get_node(BOX_NODE_SIZE)?;
                self.memory.set_type(r, HLIST_NODE);
                self.memory.set_subtype(r, MIN_QUARTERWORD);
                self.memory.set_shift_amount(r, Scaled(0));
                q = r + LIST_OFFSET;
                self.memory.set_link(q, p);
                h = Scaled(0);
                d = Scaled(0);
                x = Scaled(0);
                self.packing.total_stretch[0] = Scaled(0);
                self.packing.total_shrink[0] = Scaled(0);
                self.packing.total_stretch[1] = Scaled(0);
                self.packing.total_shrink[1] = Scaled(0);
                self.packing.total_stretch[2] = Scaled(0);
                self.packing.total_shrink[2] = Scaled(0);
                self.packing.total_stretch[3] = Scaled(0);
                self.packing.total_shrink[3] = Scaled(0);
                while p != 0 {
                    'l21_loop: loop {
                        while self.memory.is_char_node(p) {
                            f = InternalFontNumber(self.memory.type_(p).0);
                            i = self
                                .fonts
                                .font_info[(self.fonts.char_base[f.index()]
                                    + self.memory.subtype(p)) as usize]
                                .qqqq();
                            hd = i.b1 as i32;
                            x
                                += Scaled(
                                    self
                                        .fonts
                                        .font_info[(self.fonts.width_base[f.index()] + i.b0 as i32)
                                            as usize]
                                        .int(),
                                );
                            s = Scaled(
                                self
                                    .fonts
                                    .font_info[(self.fonts.height_base[f.index()] + hd / 16)
                                        as usize]
                                    .int(),
                            );
                            if s > h {
                                h = s;
                            }
                            s = Scaled(
                                self
                                    .fonts
                                    .font_info[(self.fonts.depth_base[f.index()] + hd % 16)
                                        as usize]
                                    .int(),
                            );
                            if s > d {
                                d = s;
                            }
                            p = self.memory.link(p);
                        }
                        if p != 0 {
                            match self.memory.type_(p) {
                                HLIST_NODE | VLIST_NODE | RULE_NODE | UNSET_NODE => {
                                    x += self.memory.width(p);
                                    if self.memory.type_(p) >= RULE_NODE {
                                        s = Scaled(0);
                                    } else {
                                        s = self.memory.shift_amount(p);
                                    };
                                    if self.memory.height(p) - s > h {
                                        h = self.memory.height(p) - s;
                                    }
                                    if self.memory.depth(p) + s > d {
                                        d = self.memory.depth(p) + s;
                                    }
                                }
                                INS_NODE | MARK_NODE | ADJUST_NODE => {
                                    if self.packing.adjust_tail != 0 {
                                        while self.memory.link(q) != p {
                                            q = self.memory.link(q);
                                        }
                                        if self.memory.type_(p) == ADJUST_NODE {
                                            self.memory
                                                .set_link(
                                                    self.packing.adjust_tail,
                                                    Pointer(self.memory.mark_ptr(p)),
                                                );
                                            while self.memory.link(self.packing.adjust_tail) != 0 {
                                                self.packing.adjust_tail = self
                                                    .memory
                                                    .link(self.packing.adjust_tail);
                                            }
                                            p = self.memory.link(p);
                                            self.memory.free_node(self.memory.link(q), SMALL_NODE_SIZE);
                                        } else {
                                            self.memory.set_link(self.packing.adjust_tail, p);
                                            self.packing.adjust_tail = p;
                                            p = self.memory.link(p);
                                        };
                                        self.memory.set_link(q, p);
                                        p = q;
                                    }
                                }
                                WHATSIT_NODE => {}
                                GLUE_NODE => {
                                    g = self.memory.llink(p);
                                    x += self.memory.width(g);
                                    o = self.memory.type_(g).0;
                                    self.packing.total_stretch[o as usize] = self
                                        .packing
                                        .total_stretch[o as usize] + self.memory.stretch(g);
                                    o = self.memory.subtype(g);
                                    self.packing.total_shrink[o as usize] = self
                                        .packing
                                        .total_shrink[o as usize] + self.memory.shrink(g);
                                    if self.memory.subtype(p) >= A_LEADERS {
                                        g = self.memory.rlink(p);
                                        if self.memory.height(g) > h {
                                            h = self.memory.height(g);
                                        }
                                        if self.memory.depth(g) > d {
                                            d = self.memory.depth(g);
                                        }
                                    }
                                }
                                KERN_NODE | MATH_NODE => {
                                    x += self.memory.width(p);
                                }
                                LIGATURE_NODE => {
                                    self.memory.mem[4999987] = self.memory.mem[(p + 1).index()];
                                    self.memory.set_link(Pointer(4999987), self.memory.link(p));
                                    p = Pointer(4999987);
                                    continue 'l21_loop;
                                }
                                _ => {}
                            };
                            p = self.memory.link(p);
                        }
                        break 'l21_loop;
                    };
                }
                if self.packing.adjust_tail != 0 {
                    self.memory.set_link(self.packing.adjust_tail, Pointer(0));
                }
                self.memory.set_height(r, h);
                self.memory.set_depth(r, d);
                if m == ADDITIONAL {
                    w = x + w;
                }
                self.memory.set_width(r, w);
                x = w - x;
                if x == 0 {
                    self.memory.set_glue_sign(r, NORMAL);
                    self.memory.set_glue_order(r, NORMAL);
                    self.memory.set_glue_set(r, 0.0);
                    break 'l10;
                } else if x > 0 {
                    if self.packing.total_stretch[3] != 0 {
                        o = FILLL;
                    } else if self.packing.total_stretch[2] != 0 {
                        o = FILL;
                    } else if self.packing.total_stretch[1] != 0 {
                        o = FIL;
                    } else {
                        o = NORMAL;
                    };
                    self.memory.set_glue_order(r, o);
                    self.memory.set_glue_sign(r, STRETCHING);
                    if self.packing.total_stretch[o as usize] != 0 {
                        self.memory
                            .set_glue_set(
                                r,
                                x.0 as f64 / self.packing.total_stretch[o as usize].0 as f64,
                            );
                    } else {
                        self.memory.set_glue_sign(r, NORMAL);
                        self.memory.set_glue_set(r, 0.0);
                    };
                    if o == NORMAL {
                        if self.memory.list_ptr(r) != 0 {
                            self.packing.last_badness = badness(
                                x,
                                self.packing.total_stretch[0],
                            );
                            if self.packing.last_badness > self.equivalents.hbadness() {
                                self.printer.print_ln();
                                if self.packing.last_badness > 100 {
                                    self.printer
                                        .print_nl(
                                            StrNumber(846),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_nl(
                                            StrNumber(847),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                self.printer
                                    .print(848, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_int(
                                        self.packing.last_badness,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                break 'l50;
                            }
                        }
                    }
                    break 'l10;
                } else {
                    if self.packing.total_shrink[3] != 0 {
                        o = FILLL;
                    } else if self.packing.total_shrink[2] != 0 {
                        o = FILL;
                    } else if self.packing.total_shrink[1] != 0 {
                        o = FIL;
                    } else {
                        o = NORMAL;
                    };
                    self.memory.set_glue_order(r, o);
                    self.memory.set_glue_sign(r, SHRINKING);
                    if self.packing.total_shrink[o as usize] != 0 {
                        self.memory
                            .set_glue_set(
                                r,
                                (-x).0 as f64
                                    / self.packing.total_shrink[o as usize].0 as f64,
                            );
                    } else {
                        self.memory.set_glue_sign(r, NORMAL);
                        self.memory.set_glue_set(r, 0.0);
                    };
                    if self.packing.total_shrink[o as usize] < -x && o == NORMAL
                        && self.memory.list_ptr(r) != 0
                    {
                        self.packing.last_badness = 1000000;
                        self.memory.set_glue_set(r, 1.0);
                        if (-x - self.packing.total_shrink[0]).0
                            > self.equivalents.hfuzz()
                            || self.equivalents.hbadness() < 100
                        {
                            if self.equivalents.overfull_rule() > 0
                                && (-x - self.packing.total_shrink[0]).0
                                    > self.equivalents.hfuzz()
                            {
                                while self.memory.link(q) != 0 {
                                    q = self.memory.link(q);
                                }
                                let t0 = self.new_rule()?;
                                self.memory.set_link(q, t0);
                                self.memory
                                    .set_width(
                                        self.memory.link(q),
                                        self.equivalents.overfull_rule(),
                                    );
                            }
                            self.printer.print_ln();
                            self.printer
                                .print_nl(
                                    StrNumber(854),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.equivalents
                                .print_scaled(
                                    -x - self.packing.total_shrink[0],
                                    &mut self.printer,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(855, &mut self.equivalents, &mut self.strings);
                            break 'l50;
                        }
                    } else if o == NORMAL {
                        if self.memory.list_ptr(r) != 0 {
                            self.packing.last_badness = badness(
                                -x,
                                self.packing.total_shrink[0],
                            );
                            if self.packing.last_badness > self.equivalents.hbadness() {
                                self.printer.print_ln();
                                self.printer
                                    .print_nl(
                                        StrNumber(856),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_int(
                                        self.packing.last_badness,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                break 'l50;
                            }
                        }
                    }
                    break 'l10;
                };
            };
            if self.page.output_active {
                self.printer.print(849, &mut self.equivalents, &mut self.strings);
            } else {
                if self.packing.pack_begin_line != 0 {
                    if self.packing.pack_begin_line > 0 {
                        self.printer
                            .print(850, &mut self.equivalents, &mut self.strings);
                    } else {
                        self.printer
                            .print(851, &mut self.equivalents, &mut self.strings);
                    };
                    self.printer
                        .print_int(
                            (self.packing.pack_begin_line).abs(),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(852, &mut self.equivalents, &mut self.strings);
                } else {
                    self.printer.print(853, &mut self.equivalents, &mut self.strings);
                };
                self.printer
                    .print_int(
                        self.input.line,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
            };
            self.printer.print_ln();
            self.display.font_in_short_display = FONT_BASE;
            self.short_display(self.memory.list_ptr(r).0);
            self.printer.print_ln();
            self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
            self.show_box(r);
            self.equivalents.end_diagnostic(true, &mut self.printer, &mut self.strings);
        };
        ret = r;
        Ok(ret)
    }

    /// The `vpack` subroutine is actually a special case of a slightly more
    /// general routine called `vpackage`, which has four parameters. The fourth
    /// parameter, which is `max_dimen` in the case of `vpack`, specifies the
    /// maximum depth of the page box that is constructed. The depth is first
    /// computed by the normal rules; if it exceeds this limit, the reference
    /// point is simply moved down until the limiting depth is attained.
    ///
    /// §671
    pub fn vpackage(
        &mut self,
        mut p: Pointer,
        mut h: Scaled,
        mut m: i32,
        mut l: Scaled,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut w: Scaled = Scaled(0);
        let mut d: Scaled = Scaled(0);
        let mut x: Scaled = Scaled(0);
        let mut s: Scaled = Scaled(0);
        let mut g: Pointer = Pointer(0);
        let mut o: i32 = 0;
        'l10: {
            'l50: {
                self.packing.last_badness = 0;
                r = self.get_node(BOX_NODE_SIZE)?;
                self.memory.set_type(r, VLIST_NODE);
                self.memory.set_subtype(r, MIN_QUARTERWORD);
                self.memory.set_shift_amount(r, Scaled(0));
                self.memory.set_list_ptr(r, p);
                w = Scaled(0);
                d = Scaled(0);
                x = Scaled(0);
                self.packing.total_stretch[0] = Scaled(0);
                self.packing.total_shrink[0] = Scaled(0);
                self.packing.total_stretch[1] = Scaled(0);
                self.packing.total_shrink[1] = Scaled(0);
                self.packing.total_stretch[2] = Scaled(0);
                self.packing.total_shrink[2] = Scaled(0);
                self.packing.total_stretch[3] = Scaled(0);
                self.packing.total_shrink[3] = Scaled(0);
                while p != 0 {
                    if self.memory.is_char_node(p) {
                        return Err(Exit::Confusion(StrNumber(857)));
                    } else {
                        match self.memory.type_(p) {
                            HLIST_NODE | VLIST_NODE | RULE_NODE | UNSET_NODE => {
                                x = x + d + self.memory.height(p);
                                d = self.memory.depth(p);
                                if self.memory.type_(p) >= RULE_NODE {
                                    s = Scaled(0);
                                } else {
                                    s = self.memory.shift_amount(p);
                                };
                                if self.memory.width(p) + s > w {
                                    w = self.memory.width(p) + s;
                                }
                            }
                            WHATSIT_NODE => {}
                            GLUE_NODE => {
                                x += d;
                                d = Scaled(0);
                                g = self.memory.llink(p);
                                x += self.memory.width(g);
                                o = self.memory.type_(g).0;
                                self.packing.total_stretch[o as usize] = self
                                    .packing
                                    .total_stretch[o as usize] + self.memory.stretch(g);
                                o = self.memory.subtype(g);
                                self.packing.total_shrink[o as usize] = self
                                    .packing
                                    .total_shrink[o as usize] + self.memory.shrink(g);
                                if self.memory.subtype(p) >= A_LEADERS {
                                    g = self.memory.rlink(p);
                                    if self.memory.width(g) > w {
                                        w = self.memory.width(g);
                                    }
                                }
                            }
                            KERN_NODE => {
                                x = x + d + self.memory.width(p);
                                d = Scaled(0);
                            }
                            _ => {}
                        };
                    };
                    p = self.memory.link(p);
                }
                self.memory.set_width(r, w);
                if d > l {
                    x = x + d - l;
                    self.memory.set_depth(r, l);
                } else {
                    self.memory.set_depth(r, d);
                };
                if m == ADDITIONAL {
                    h = x + h;
                }
                self.memory.set_height(r, h);
                x = h - x;
                if x == 0 {
                    self.memory.set_glue_sign(r, NORMAL);
                    self.memory.set_glue_order(r, NORMAL);
                    self.memory.set_glue_set(r, 0.0);
                    break 'l10;
                } else if x > 0 {
                    if self.packing.total_stretch[3] != 0 {
                        o = FILLL;
                    } else if self.packing.total_stretch[2] != 0 {
                        o = FILL;
                    } else if self.packing.total_stretch[1] != 0 {
                        o = FIL;
                    } else {
                        o = NORMAL;
                    };
                    self.memory.set_glue_order(r, o);
                    self.memory.set_glue_sign(r, STRETCHING);
                    if self.packing.total_stretch[o as usize] != 0 {
                        self.memory
                            .set_glue_set(
                                r,
                                x.0 as f64 / self.packing.total_stretch[o as usize].0 as f64,
                            );
                    } else {
                        self.memory.set_glue_sign(r, NORMAL);
                        self.memory.set_glue_set(r, 0.0);
                    };
                    if o == NORMAL {
                        if self.memory.list_ptr(r) != 0 {
                            self.packing.last_badness = badness(
                                x,
                                self.packing.total_stretch[0],
                            );
                            if self.packing.last_badness > self.equivalents.vbadness() {
                                self.printer.print_ln();
                                if self.packing.last_badness > 100 {
                                    self.printer
                                        .print_nl(
                                            StrNumber(846),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_nl(
                                            StrNumber(847),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                self.printer
                                    .print(858, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print_int(
                                        self.packing.last_badness,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                break 'l50;
                            }
                        }
                    }
                    break 'l10;
                } else {
                    if self.packing.total_shrink[3] != 0 {
                        o = FILLL;
                    } else if self.packing.total_shrink[2] != 0 {
                        o = FILL;
                    } else if self.packing.total_shrink[1] != 0 {
                        o = FIL;
                    } else {
                        o = NORMAL;
                    };
                    self.memory.set_glue_order(r, o);
                    self.memory.set_glue_sign(r, SHRINKING);
                    if self.packing.total_shrink[o as usize] != 0 {
                        self.memory
                            .set_glue_set(
                                r,
                                (-x).0 as f64
                                    / self.packing.total_shrink[o as usize].0 as f64,
                            );
                    } else {
                        self.memory.set_glue_sign(r, NORMAL);
                        self.memory.set_glue_set(r, 0.0);
                    };
                    if self.packing.total_shrink[o as usize] < -x && o == NORMAL
                        && self.memory.list_ptr(r) != 0
                    {
                        self.packing.last_badness = 1000000;
                        self.memory.set_glue_set(r, 1.0);
                        if -x - self.packing.total_shrink[0] > self.equivalents.vfuzz()
                            || self.equivalents.vbadness() < 100
                        {
                            self.printer.print_ln();
                            self.printer
                                .print_nl(
                                    StrNumber(859),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.equivalents
                                .print_scaled(
                                    -x - self.packing.total_shrink[0],
                                    &mut self.printer,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(860, &mut self.equivalents, &mut self.strings);
                            break 'l50;
                        }
                    } else if o == NORMAL {
                        if self.memory.list_ptr(r) != 0 {
                            self.packing.last_badness = badness(
                                -x,
                                self.packing.total_shrink[0],
                            );
                            if self.packing.last_badness > self.equivalents.vbadness() {
                                self.printer.print_ln();
                                self.printer
                                    .print_nl(
                                        StrNumber(861),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print_int(
                                        self.packing.last_badness,
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                break 'l50;
                            }
                        }
                    }
                    break 'l10;
                };
            };
            if self.page.output_active {
                self.printer.print(849, &mut self.equivalents, &mut self.strings);
            } else {
                if self.packing.pack_begin_line != 0 {
                    self.printer.print(851, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_int(
                            (self.packing.pack_begin_line).abs(),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(852, &mut self.equivalents, &mut self.strings);
                } else {
                    self.printer.print(853, &mut self.equivalents, &mut self.strings);
                };
                self.printer
                    .print_int(
                        self.input.line,
                        &mut self.equivalents,
                        &mut self.strings,
                    );
                self.printer.print_ln();
            };
            self.equivalents.begin_diagnostic(&mut self.errors, &mut self.printer);
            self.show_box(r);
            self.equivalents.end_diagnostic(true, &mut self.printer, &mut self.strings);
        };
        ret = r;
        Ok(ret)
    }

    /// When a box is being appended to the current vertical list, the
    /// baselineskip calculation is handled by the `append_to_vlist` routine.
    ///
    /// §682
    pub fn append_to_vlist(&mut self, mut b: Pointer) -> Result<(), Exit> {
        let mut d: Scaled = Scaled(0);
        let mut p: Pointer = Pointer(0);
        if self.modes.prev_depth() > -65536000 {
            d = self.memory.width(Pointer(self.equivalents.baseline_skip()))
                - Scaled(self.modes.prev_depth()) - self.memory.height(b);
            if d.0 < self.equivalents.line_skip_limit() {
                p = self.new_param_glue(LINE_SKIP_CODE)?;
            } else {
                p = self.new_skip_param(BASELINE_SKIP_CODE)?;
                self.memory.set_width(self.memory.temp_ptr, d);
            };
            self.memory.set_link(self.modes.tail(), p);
            self.modes.set_tail(p);
        }
        self.memory.set_link(self.modes.tail(), b);
        self.modes.set_tail(b);
        self.modes.set_prev_depth(self.memory.depth(b).0);
        Ok(())
    }
}
