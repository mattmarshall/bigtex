//! Packaging lists into boxes.
//!
//! Methods of [`Tex`]:
//!
//! - [`scan_spec`](crate::Tex::scan_spec): Scans a box specification and left brace.
//! - [`char_stretch`](crate::Tex::char_stretch)
//! - [`char_shrink`](crate::Tex::char_shrink)
//! - [`kern_stretch`](crate::Tex::kern_stretch)
//! - [`kern_shrink`](crate::Tex::kern_shrink)
//! - [`do_subst_font`](crate::Tex::do_subst_font)
//! - [`char_pw`](crate::Tex::char_pw)
//! - [`new_margin_kern`](crate::Tex::new_margin_kern)
//! - [`hpack`](crate::Tex::hpack)
//! - [`vpackage`](crate::Tex::vpackage): The `vpack` subroutine is actually a special case of a slightly more general routine called `vpackage`, which has four parameters.
//! - [`append_to_vlist`](crate::Tex::append_to_vlist): When a box is being appended to the current vertical list, the baselineskip calculation is handled by the `append_to_vlist` routine.
//!
//! # Packaging
//!
//! Part 33 of the book, §823 to §862.
//!
//! ## §823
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
//! ## §825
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
//! ## §826
//!
//! If the global variable [`adjust_tail`] is non-null, the [`hpack`] routine
//! also removes all occurrences of [`ins_node`], [`mark_node`], and [`adjust_node`]
//! items and appends the resulting material onto the list that ends at
//! location [`adjust_tail`].
//!
//! ## §834
//!
//! The code here implicitly uses the fact that running dimensions are
//! indicated by `null_flag`, which will be ignored in the calculations
//! because it is a highly negative number.
//!
//! ## §835
//!
//! The following code is part of TeX’s inner loop; i.e., adding another
//! character of text to the user’s input will cause each of these instructions
//! to be exercised one more time.
//!
//! ## §836
//!
//! Although node `q` is not necessarily the immediate predecessor of node `p`,
//! it always points to some node in the list preceding `p`. Thus, we can delete
//! nodes by moving `q` when necessary. The algorithm takes linear time, and the
//! extra computation does not intrude on the inner loop unless it is necessary
//! to make a deletion.
//!
//! ## §838
//!
//! Materials in `\vadjust` used with [`pre`] keyword will be appended to
//! [`pre_adjust_tail`] instead of [`adjust_tail`].
//!
//! ## §840
//!
//! When we get to the present part of the program, `x` is the natural width
//! of the box being packaged.
//!
//! ## §841
//!
//! If [`hpack`] is called with `m=cal_expand_ratio` we calculate
//! [`font_expand_ratio`] and return without checking for overfull or underfull box.
//!
//! ## §844
//!
//! In order to provide a decent indication of where an overfull or underfull
//! box originated, we use a global variable [`pack_begin_line`] that is
//! set nonzero only when [`hpack`] is being called by the paragraph builder
//! or the alignment finishing routine.
//!
//! ## §855
//!
//! When we get to the present part of the program, `x` is the natural height
//! of the box being packaged.
//!
//! [`additional`]: crate::build::pack::ADDITIONAL
//! [`adjust_node`]: crate::memory::nodes::ADJUST_NODE
//! [`adjust_tail`]: field@crate::build::pack::Packing::adjust_tail
//! [`exactly`]: crate::build::pack::EXACTLY
//! [`font_expand_ratio`]: field@crate::build::pack::Packing::font_expand_ratio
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
//! [`pre`]: crate::dvi::PRE
//! [`pre_adjust_tail`]: field@crate::build::pack::Packing::pre_adjust_tail
//! [`ship_out`]: crate::Tex::ship_out
//! [`total_shrink`]: field@crate::build::pack::Packing::total_shrink
//! [`total_stretch`]: field@crate::build::pack::Packing::total_stretch
//! [`vlist_node`]: crate::memory::nodes::VLIST_NODE

use crate::Tex;
use crate::config::FONT_BASE;
use crate::system::External;
use crate::strings::StrNumber;
use crate::arith::{Scaled, badness};
use crate::errors::Exit;
use crate::memory::Pointer;
use crate::memory::word::{FourQuarters, MIN_QUARTERWORD};
use crate::memory::nodes::*;
use crate::equivalents::{BASELINE_SKIP_CODE, LINE_SKIP_CODE};
use crate::equivalents::groups::GroupCode;
use crate::fonts::{Fonts, InternalFontNumber, LIG_TAG, QUAD_CODE};
use crate::pdf::output::fix_int;
use crate::pdf::fonts::PdfFonts;
use crate::paragraph::LineBreaker;
use pascal_rt::{boxed, odd, zero};

/// A box dimension is increased from the natural one.
///
/// §823
pub const ADDITIONAL: i32 = 1;

/// A box dimension is pre-specified.
///
/// §823
pub const EXACTLY: i32 = 0;

/// Packaging lists into boxes.
pub struct Packing {
    /// Glue found by [`hpack`] or `vpack`.
    ///
    /// §825
    ///
    /// [`hpack`]: crate::Tex::hpack
    pub total_stretch: Box<[Scaled]>,
    /// Glue found by [`hpack`] or `vpack`.
    ///
    /// §825
    ///
    /// [`hpack`]: crate::Tex::hpack
    pub total_shrink: Box<[Scaled]>,
    /// Badness of the most recently packaged box.
    ///
    /// §825
    pub last_badness: i32,
    /// Tail of adjustment list.
    ///
    /// §826
    pub adjust_tail: Pointer,
    /// Current expansion ratio.
    ///
    /// §828
    pub font_expand_ratio: i32,
    /// §828
    pub last_leftmost_char: Pointer,
    /// §828
    pub last_rightmost_char: Pointer,
    /// Stack for [`find_protchar_left()`] and [`find_protchar_right()`].
    ///
    /// §828
    ///
    /// [`find_protchar_left()`]: crate::build::pack::Packing::find_protchar_left
    /// [`find_protchar_right()`]: crate::build::pack::Packing::find_protchar_right
    pub hlist_stack: Box<[Pointer]>,
    /// Fill level for [`hlist_stack`].
    ///
    /// §828
    ///
    /// [`hlist_stack`]: field@crate::build::pack::Packing::hlist_stack
    pub hlist_stack_level: i32,
    /// §836
    pub pre_adjust_tail: Pointer,
    /// Source file line where the current paragraph or alignment began; a negative value denotes alignment.
    ///
    /// §844
    pub pack_begin_line: i32,
}

impl Default for Packing {
    fn default() -> Self {
        Packing {
            total_stretch: boxed(4),
            total_shrink: boxed(4),
            last_badness: 0,
            adjust_tail: Pointer(0),
            font_expand_ratio: 0,
            last_leftmost_char: Pointer(0),
            last_rightmost_char: Pointer(0),
            hlist_stack: boxed(513),
            hlist_stack_level: 0,
            pre_adjust_tail: Pointer(0),
            pack_begin_line: 0,
        }
    }
}

impl Fonts {
    /// §830
    pub fn get_kern(
        &mut self,
        mut f: InternalFontNumber,
        mut lc: i32,
        mut rc: i32,
    ) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut i: FourQuarters = zero();
        let mut j: FourQuarters = zero();
        let mut k: i32 = 0;
        let mut machine0_at = 0;
        'machine0: loop {
            match machine0_at {
                0 => {
                    ret = Scaled(0);
                    i = self.font_info[(self.char_base[f.index()] + lc) as usize].qqqq();
                    if i.b2 as i32 % 4 != LIG_TAG {
                        return ret;
                    }
                    k = self.lig_kern_base[f.index()] + i.b3 as i32;
                    j = self.font_info[k as usize].qqqq();
                    if j.b0 as i32 <= 128 {
                        machine0_at = 2;
                        continue 'machine0;
                    }
                    k = self.lig_kern_base[f.index()] + 256 * j.b2 as i32 + j.b3 as i32;
                    machine0_at = 1;
                }
                1 => {
                    j = self.font_info[k as usize].qqqq();
                    machine0_at = 2;
                }
                _ => {
                    if j.b1 as i32 == rc && j.b0 as i32 <= 128 && j.b2 as i32 >= 128 {
                        ret = Scaled(
                            self
                                .font_info[(self.kern_base[f.index()] + 256 * j.b2 as i32
                                    + j.b3 as i32) as usize]
                                .int(),
                        );
                        return ret;
                    }
                    if j.b0 as i32 == 0 {
                        k += 1;
                    } else {
                        if j.b0 as i32 >= 128 {
                            return ret;
                        }
                        k = k + j.b0 as i32 + 1;
                    };
                    machine0_at = 1;
                    continue 'machine0;
                }
            };
        };
        ret
    }
}

impl PdfFonts {
    /// Here is [`hpack`], which is place where we do font substituting when
    /// font expansion is being used. We define some constants used when calling
    /// [`hpack`] to deal with font expansion.
    ///
    /// §830
    ///
    /// [`hpack`]: crate::Tex::hpack
    pub fn check_expand_pars(
        &mut self,
        mut f: InternalFontNumber,
        line_breaker: &mut LineBreaker,
    ) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut k: InternalFontNumber = InternalFontNumber(0);
        ret = false;
        if self.pdf_font_step[f.index()] == 0
            || self.pdf_font_stretch[f.index()] == FONT_BASE
                && self.pdf_font_shrink[f.index()] == FONT_BASE
        {
            return Ok(ret);
        }
        if line_breaker.cur_font_step < 0 {
            line_breaker.cur_font_step = self.pdf_font_step[f.index()];
        } else if line_breaker.cur_font_step != self.pdf_font_step[f.index()] {
            return Err(Exit::PdfError(StrNumber(1029), StrNumber(1236)));
        }
        k = InternalFontNumber(self.pdf_font_stretch[f.index()]);
        if k != FONT_BASE {
            if line_breaker.max_stretch_ratio < 0 {
                line_breaker.max_stretch_ratio = self.pdf_font_expand_ratio[k.index()];
            } else if line_breaker.max_stretch_ratio
                != self.pdf_font_expand_ratio[k.index()]
            {
                return Err(Exit::PdfError(StrNumber(1029), StrNumber(1237)));
            }
        }
        k = InternalFontNumber(self.pdf_font_shrink[f.index()]);
        if k != FONT_BASE {
            if line_breaker.max_shrink_ratio < 0 {
                line_breaker.max_shrink_ratio = -self.pdf_font_expand_ratio[k.index()];
            } else if line_breaker.max_shrink_ratio
                != -self.pdf_font_expand_ratio[k.index()]
            {
                return Err(Exit::PdfError(StrNumber(1029), StrNumber(1237)));
            }
        }
        ret = true;
        Ok(ret)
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
    /// §824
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
            if self.scan_keyword(StrNumber(1234))? {
                spec_code = EXACTLY;
            } else if self.scan_keyword(StrNumber(1235))? {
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
        self.new_save_level(c)?;
        self.scan_left_brace()?;
        Ok(())
    }

    /// §830
    pub fn char_stretch(&mut self, mut f: InternalFontNumber, mut c: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        let mut dw: Scaled = Scaled(0);
        let mut ef: i32 = 0;
        ret = Scaled(0);
        k = InternalFontNumber(self.pdf_fonts.pdf_font_stretch[f.index()]);
        ef = self.pdf_fonts.get_ef_code(f, c, &mut self.pdf_memory);
        if k != FONT_BASE && ef > 0 {
            dw = Scaled(
                self
                    .fonts
                    .font_info[(self.fonts.width_base[k.index()]
                        + self
                            .fonts
                            .font_info[(self.fonts.char_base[k.index()] + c) as usize]
                            .qqqq_b0()) as usize]
                    .int()
                    - self
                        .fonts
                        .font_info[(self.fonts.width_base[f.index()]
                            + self
                                .fonts
                                .font_info[(self.fonts.char_base[f.index()] + c) as usize]
                                .qqqq_b0()) as usize]
                        .int(),
            );
            if dw > 0 {
                ret = self.arith.round_xn_over_d(dw, ef, 1000);
            }
        }
        ret
    }

    /// §830
    pub fn char_shrink(&mut self, mut f: InternalFontNumber, mut c: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        let mut dw: Scaled = Scaled(0);
        let mut ef: i32 = 0;
        ret = Scaled(0);
        k = InternalFontNumber(self.pdf_fonts.pdf_font_shrink[f.index()]);
        ef = self.pdf_fonts.get_ef_code(f, c, &mut self.pdf_memory);
        if k != FONT_BASE && ef > 0 {
            dw = Scaled(
                self
                    .fonts
                    .font_info[(self.fonts.width_base[f.index()]
                        + self
                            .fonts
                            .font_info[(self.fonts.char_base[f.index()] + c) as usize]
                            .qqqq_b0()) as usize]
                    .int()
                    - self
                        .fonts
                        .font_info[(self.fonts.width_base[k.index()]
                            + self
                                .fonts
                                .font_info[(self.fonts.char_base[k.index()] + c) as usize]
                                .qqqq_b0()) as usize]
                        .int(),
            );
            if dw > 0 {
                ret = self.arith.round_xn_over_d(dw, ef, 1000);
            }
        }
        ret
    }

    /// §830
    pub fn kern_stretch(&mut self, mut p: Pointer) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut l: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut d: Scaled = Scaled(0);
        ret = Scaled(0);
        if self.line_breaker.prev_char_p == 0
            || self.memory.link(self.line_breaker.prev_char_p) != p
            || self.memory.link(p) == 0
        {
            return ret;
        }
        l = self.line_breaker.prev_char_p;
        r = self.memory.link(p);
        if !self.memory.is_char_node(l) {
            if self.memory.type_(l) == LIGATURE_NODE {
                l += 1;
            } else {
                return ret;
            };
        }
        if !self.memory.is_char_node(r) {
            if self.memory.type_(r) == LIGATURE_NODE {
                r += 1;
            } else {
                return ret;
            };
        }
        if !(self.memory.type_(l) == self.memory.type_(r)
            && self.pdf_fonts.pdf_font_stretch[self.memory.type_(l).0 as usize]
                != FONT_BASE)
        {
            return ret;
        }
        d = self
            .fonts
            .get_kern(
                InternalFontNumber(
                    self.pdf_fonts.pdf_font_stretch[self.memory.type_(l).0 as usize],
                ),
                self.memory.subtype(l),
                self.memory.subtype(r),
            );
        ret = {
            let t0 = d - self.memory.width(p);
            let t1 = self
                .pdf_fonts
                .get_ef_code(
                    InternalFontNumber(self.memory.type_(l).0),
                    self.memory.subtype(l),
                    &mut self.pdf_memory,
                );
            self.arith.round_xn_over_d(t0, t1, 1000)
        };
        ret
    }

    /// §830
    pub fn kern_shrink(&mut self, mut p: Pointer) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut l: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut d: Scaled = Scaled(0);
        ret = Scaled(0);
        if self.line_breaker.prev_char_p == 0
            || self.memory.link(self.line_breaker.prev_char_p) != p
            || self.memory.link(p) == 0
        {
            return ret;
        }
        l = self.line_breaker.prev_char_p;
        r = self.memory.link(p);
        if !self.memory.is_char_node(l) {
            if self.memory.type_(l) == LIGATURE_NODE {
                l += 1;
            } else {
                return ret;
            };
        }
        if !self.memory.is_char_node(r) {
            if self.memory.type_(r) == LIGATURE_NODE {
                r += 1;
            } else {
                return ret;
            };
        }
        if !(self.memory.type_(l) == self.memory.type_(r)
            && self.pdf_fonts.pdf_font_shrink[self.memory.type_(l).0 as usize]
                != FONT_BASE)
        {
            return ret;
        }
        d = self
            .fonts
            .get_kern(
                InternalFontNumber(
                    self.pdf_fonts.pdf_font_shrink[self.memory.type_(l).0 as usize],
                ),
                self.memory.subtype(l),
                self.memory.subtype(r),
            );
        ret = {
            let t0 = self.memory.width(p) - d;
            let t1 = self
                .pdf_fonts
                .get_ef_code(
                    InternalFontNumber(self.memory.type_(l).0),
                    self.memory.subtype(l),
                    &mut self.pdf_memory,
                );
            self.arith.round_xn_over_d(t0, t1, 1000)
        };
        ret
    }

    /// §830
    pub fn do_subst_font(
        &mut self,
        mut p: Pointer,
        mut ex_ratio: i32,
    ) -> Result<(), Exit> {
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut k: InternalFontNumber = InternalFontNumber(0);
        let mut r: Pointer = Pointer(0);
        let mut ef: i32 = 0;
        if !self.memory.is_char_node(p) && self.memory.type_(p) == DISC_NODE {
            r = self.memory.llink(p);
            while r != 0 {
                if self.memory.is_char_node(r) || self.memory.type_(r) == LIGATURE_NODE {
                    self.do_subst_font(r, ex_ratio)?;
                }
                r = self.memory.link(r);
            }
            r = self.memory.rlink(p);
            while r != 0 {
                if self.memory.is_char_node(r) || self.memory.type_(r) == LIGATURE_NODE {
                    self.do_subst_font(r, ex_ratio)?;
                }
                r = self.memory.link(r);
            }
            return Ok(());
        }
        if self.memory.is_char_node(p) {
            r = p;
        } else if self.memory.type_(p) == LIGATURE_NODE {
            r = p + 1;
        } else {
            return Err(Exit::PdfError(StrNumber(1029), StrNumber(1238)));
        };
        f = InternalFontNumber(self.memory.type_(r).0);
        ef = self.pdf_fonts.get_ef_code(f, self.memory.subtype(r), &mut self.pdf_memory);
        if ef == 0 {
            return Ok(());
        }
        if self.pdf_fonts.pdf_font_stretch[f.index()] != FONT_BASE && ex_ratio > 0 {
            k = {
                let t0 = f;
                let t1 = self
                    .ext_xn_over_d(
                        ex_ratio * ef,
                        self
                            .pdf_fonts
                            .pdf_font_expand_ratio[self
                            .pdf_fonts
                            .pdf_font_stretch[f.index()] as usize],
                        1000000,
                    );
                self.expand_font(t0, t1)?
            };
        } else if self.pdf_fonts.pdf_font_shrink[f.index()] != FONT_BASE && ex_ratio < 0
        {
            k = {
                let t2 = f;
                let t3 = self
                    .ext_xn_over_d(
                        ex_ratio * ef,
                        -self
                            .pdf_fonts
                            .pdf_font_expand_ratio[self
                            .pdf_fonts
                            .pdf_font_shrink[f.index()] as usize],
                        1000000,
                    );
                self.expand_font(t2, t3)?
            };
        } else {
            k = f;
        };
        if k != f {
            self.memory.set_type(r, Type(k.0));
            if !self.memory.is_char_node(p) {
                r = self.memory.lig_ptr(p);
                while r != 0 {
                    self.memory.set_type(r, Type(k.0));
                    r = self.memory.link(r);
                }
            }
        }
        Ok(())
    }

    /// §830
    pub fn char_pw(&mut self, mut p: Pointer, mut side: i32) -> Scaled {
        let mut ret: Scaled = Scaled(0);
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut c: i32 = 0;
        ret = Scaled(0);
        if side == 0 {
            self.packing.last_leftmost_char = Pointer(0);
        } else {
            self.packing.last_rightmost_char = Pointer(0);
        };
        if p == 0 {
            return ret;
        }
        if !self.memory.is_char_node(p) {
            if self.memory.type_(p) == LIGATURE_NODE {
                p += 1;
            } else {
                return ret;
            };
        }
        f = InternalFontNumber(self.memory.type_(p).0);
        if side == 0 {
            c = self
                .pdf_fonts
                .get_lp_code(f, self.memory.subtype(p), &mut self.pdf_memory);
            self.packing.last_leftmost_char = p;
        } else {
            c = self
                .pdf_fonts
                .get_rp_code(f, self.memory.subtype(p), &mut self.pdf_memory);
            self.packing.last_rightmost_char = p;
        };
        if c == 0 {
            return ret;
        }
        ret = self
            .arith
            .round_xn_over_d(
                Scaled(
                    self
                        .fonts
                        .font_info[(QUAD_CODE + self.fonts.param_base[f.index()])
                            as usize]
                        .int(),
                ),
                c,
                1000,
            );
        ret
    }

    /// §830
    pub fn new_margin_kern(
        &mut self,
        mut w: Scaled,
        mut p: Pointer,
        mut side: i32,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut k: Pointer = Pointer(0);
        k = self.get_node(MARGIN_KERN_NODE_SIZE)?;
        self.memory.set_type(k, MARGIN_KERN_NODE);
        self.memory.set_subtype(k, side);
        self.memory.set_width(k, w);
        if p == 0 {
            return Err(Exit::PdfError(StrNumber(1239), StrNumber(1240)));
        }
        self.memory.set_margin_char(k, self.memory.avail);
        if self.memory.margin_char(k) == 0 {
            let t0 = self.get_avail()?;
            self.memory.set_margin_char(k, t0);
        } else {
            self.memory.avail = self.memory.link(self.memory.margin_char(k));
            self.memory.set_link(self.memory.margin_char(k), Pointer(0));
            self.memory.dyn_used += 1;
        };
        self.memory.set_subtype(self.memory.margin_char(k), self.memory.subtype(p));
        self.memory.set_type(self.memory.margin_char(k), self.memory.type_(p));
        ret = k;
        Ok(ret)
    }

    /// §830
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
        let mut font_stretch: Scaled = Scaled(0);
        let mut font_shrink: Scaled = Scaled(0);
        let mut k: Scaled = Scaled(0);
        let mut machine0_at = 0;
        'machine0: loop {
            match machine0_at {
                0 => {
                    self.packing.last_badness = 0;
                    r = self.get_node(BOX_NODE_SIZE)?;
                    self.memory.set_type(r, HLIST_NODE);
                    self.memory.set_subtype(r, MIN_QUARTERWORD);
                    self.memory.set_shift_amount(r, Scaled(0));
                    q = r + LIST_OFFSET;
                    self.memory.set_link(q, p);
                    if m == 2 {
                        self.line_breaker.prev_char_p = Pointer(0);
                        font_stretch = Scaled(0);
                        font_shrink = Scaled(0);
                        self.packing.font_expand_ratio = 0;
                    }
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
                    if self.equivalents.texxet_en() {
                        self.memory.temp_ptr = self.get_avail()?;
                        self.memory.set_info(self.memory.temp_ptr, BEFORE);
                        self.memory.set_link(self.memory.temp_ptr, self.etex.lr_ptr);
                        self.etex.lr_ptr = self.memory.temp_ptr;
                    }
                    while p != 0 {
                        'l21_loop: loop {
                            while self.memory.is_char_node(p) {
                                if m >= 2 {
                                    self.line_breaker.prev_char_p = p;
                                    match m {
                                        2 => {
                                            f = InternalFontNumber(self.memory.type_(p).0);
                                            font_stretch = font_stretch
                                                + self.char_stretch(f, self.memory.subtype(p));
                                            font_shrink = font_shrink
                                                + self.char_shrink(f, self.memory.subtype(p));
                                        }
                                        3 => {
                                            self.do_subst_font(p, self.packing.font_expand_ratio)?;
                                        }
                                        _ => {}
                                    };
                                }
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
                                        if self.packing.adjust_tail != 0
                                            || self.packing.pre_adjust_tail != 0
                                        {
                                            while self.memory.link(q) != p {
                                                q = self.memory.link(q);
                                            }
                                            if self.memory.type_(p) == ADJUST_NODE {
                                                if self.memory.subtype(p) != 0 {
                                                    if self.packing.pre_adjust_tail == 0 {
                                                        return Err(Exit::Confusion(StrNumber(1241)));
                                                    }
                                                    self.memory
                                                        .set_link(
                                                            self.packing.pre_adjust_tail,
                                                            self.memory.adjust_ptr(p),
                                                        );
                                                    while self.memory.link(self.packing.pre_adjust_tail) != 0 {
                                                        self.packing.pre_adjust_tail = self
                                                            .memory
                                                            .link(self.packing.pre_adjust_tail);
                                                    }
                                                } else {
                                                    if self.packing.adjust_tail == 0 {
                                                        return Err(Exit::Confusion(StrNumber(1241)));
                                                    }
                                                    self.memory
                                                        .set_link(
                                                            self.packing.adjust_tail,
                                                            self.memory.adjust_ptr(p),
                                                        );
                                                    while self.memory.link(self.packing.adjust_tail) != 0 {
                                                        self.packing.adjust_tail = self
                                                            .memory
                                                            .link(self.packing.adjust_tail);
                                                    }
                                                };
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
                                    WHATSIT_NODE => {
                                        if self.memory.subtype(p) == 12
                                            || self.memory.subtype(p) == 14
                                        {
                                            x += self.memory.pdf_width(p);
                                            s = Scaled(0);
                                            if self.memory.pdf_height(p) - s > h {
                                                h = self.memory.pdf_height(p) - s;
                                            }
                                            if self.memory.pdf_depth(p) + s > d {
                                                d = self.memory.pdf_depth(p) + s;
                                            }
                                        }
                                    }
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
                                    MARGIN_KERN_NODE => {
                                        if m == 2 {
                                            f = InternalFontNumber(
                                                self.memory.type_(self.memory.margin_char(p)).0,
                                            );
                                            self.do_subst_font(self.memory.margin_char(p), 1000)?;
                                            if f.0 != self.memory.type_(self.memory.margin_char(p)).0 {
                                                font_stretch = font_stretch - self.memory.width(p)
                                                    - self
                                                        .char_pw(
                                                            self.memory.margin_char(p),
                                                            self.memory.subtype(p),
                                                        );
                                            }
                                            self.memory.set_type(self.memory.margin_char(p), Type(f.0));
                                            self.do_subst_font(self.memory.margin_char(p), -1000)?;
                                            if f.0 != self.memory.type_(self.memory.margin_char(p)).0 {
                                                font_shrink = font_shrink - self.memory.width(p)
                                                    - self
                                                        .char_pw(
                                                            self.memory.margin_char(p),
                                                            self.memory.subtype(p),
                                                        );
                                            }
                                            self.memory.set_type(self.memory.margin_char(p), Type(f.0));
                                        } else if m == 3 {
                                            self.do_subst_font(
                                                self.memory.margin_char(p),
                                                self.packing.font_expand_ratio,
                                            )?;
                                            let t1 = -self
                                                .char_pw(
                                                    self.memory.margin_char(p),
                                                    self.memory.subtype(p),
                                                );
                                            self.memory.set_width(p, t1);
                                        }
                                        x += self.memory.width(p);
                                    }
                                    KERN_NODE => {
                                        if self.memory.subtype(p) == NORMAL {
                                            if m == 2 {
                                                font_stretch = font_stretch + self.kern_stretch(p);
                                                font_shrink = font_shrink + self.kern_shrink(p);
                                            } else if m == 3 {
                                                if self.packing.font_expand_ratio > 0 {
                                                    k = self.kern_stretch(p);
                                                } else if self.packing.font_expand_ratio < 0 {
                                                    k = self.kern_shrink(p);
                                                } else {
                                                    self.pdfassert(false);
                                                };
                                                if k != 0 {
                                                    if self.memory.is_char_node(self.memory.link(p)) {
                                                        let t2 = self
                                                            .fonts
                                                            .get_kern(
                                                                InternalFontNumber(
                                                                    self.memory.type_(self.line_breaker.prev_char_p).0,
                                                                ),
                                                                self.memory.subtype(self.line_breaker.prev_char_p),
                                                                self.memory.subtype(self.memory.link(p)),
                                                            );
                                                        self.memory.set_width(p, t2);
                                                    } else if self.memory.type_(self.memory.link(p))
                                                        == LIGATURE_NODE
                                                    {
                                                        let t3 = self
                                                            .fonts
                                                            .get_kern(
                                                                InternalFontNumber(
                                                                    self.memory.type_(self.line_breaker.prev_char_p).0,
                                                                ),
                                                                self.memory.subtype(self.line_breaker.prev_char_p),
                                                                self.memory.subtype(self.memory.link(p) + 1),
                                                            );
                                                        self.memory.set_width(p, t3);
                                                    }
                                                }
                                            }
                                        }
                                        x += self.memory.width(p);
                                    }
                                    MATH_NODE => {
                                        x += self.memory.width(p);
                                        if self.equivalents.texxet_en() {
                                            if odd(self.memory.subtype(p)) {
                                                if self.memory.info(self.etex.lr_ptr)
                                                    == self.memory.end_lr_type(p)
                                                {
                                                    self.memory.temp_ptr = self.etex.lr_ptr;
                                                    self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                                                    self.memory
                                                        .set_link(self.memory.temp_ptr, self.memory.avail);
                                                    self.memory.avail = self.memory.temp_ptr;
                                                    self.memory.dyn_used -= 1;
                                                } else {
                                                    self.etex.lr_problems += 1;
                                                    self.memory.set_type(p, KERN_NODE);
                                                    self.memory.set_subtype(p, EXPLICIT);
                                                };
                                            } else {
                                                self.memory.temp_ptr = self.get_avail()?;
                                                self.memory
                                                    .set_info(self.memory.temp_ptr, self.memory.end_lr_type(p));
                                                self.memory
                                                    .set_link(self.memory.temp_ptr, self.etex.lr_ptr);
                                                self.etex.lr_ptr = self.memory.temp_ptr;
                                            };
                                        }
                                    }
                                    LIGATURE_NODE => {
                                        if m == 3 {
                                            self.do_subst_font(p, self.packing.font_expand_ratio)?;
                                        }
                                        self.memory.mem[4999987] = self.memory.mem[(p + 1).index()];
                                        self.memory.set_link(Pointer(4999987), self.memory.link(p));
                                        p = Pointer(4999987);
                                        continue 'l21_loop;
                                    }
                                    DISC_NODE => {
                                        if m == 3 {
                                            self.do_subst_font(p, self.packing.font_expand_ratio)?;
                                        }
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
                    if self.packing.pre_adjust_tail != 0 {
                        self.memory.set_link(self.packing.pre_adjust_tail, Pointer(0));
                    }
                    self.memory.set_height(r, h);
                    self.memory.set_depth(r, d);
                    if m == ADDITIONAL {
                        w = x + w;
                    }
                    self.memory.set_width(r, w);
                    x = w - x;
                    if x == 0 {
                        self.memory.set_glue_sign(r, GlueSign(NORMAL));
                        self.memory.set_glue_order(r, NORMAL);
                        self.memory.set_glue_set(r, 0.0);
                        machine0_at = 2;
                        continue 'machine0;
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
                        if m == 2 && o == NORMAL && font_stretch > 0 {
                            self.packing.font_expand_ratio = self
                                .pdf_output
                                .divide_scaled(x, font_stretch, 3)?
                                .0;
                            machine0_at = 2;
                            continue 'machine0;
                        }
                        self.memory.set_glue_order(r, o);
                        self.memory.set_glue_sign(r, STRETCHING);
                        if self.packing.total_stretch[o as usize] != 0 {
                            self.memory
                                .set_glue_set(
                                    r,
                                    x.0 as f64 / self.packing.total_stretch[o as usize].0 as f64,
                                );
                        } else {
                            self.memory.set_glue_sign(r, GlueSign(NORMAL));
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
                                                StrNumber(1242),
                                                &mut self.equivalents,
                                                &mut self.strings,
                                            );
                                    } else {
                                        self.printer
                                            .print_nl(
                                                StrNumber(1243),
                                                &mut self.equivalents,
                                                &mut self.strings,
                                            );
                                    };
                                    self.printer
                                        .print(1244, &mut self.equivalents, &mut self.strings);
                                    self.printer
                                        .print_int(
                                            self.packing.last_badness,
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    machine0_at = 1;
                                    continue 'machine0;
                                }
                            }
                        }
                        machine0_at = 2;
                        continue 'machine0;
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
                        if m == 2 && o == NORMAL && font_shrink > 0 {
                            self.packing.font_expand_ratio = self
                                .pdf_output
                                .divide_scaled(x, font_shrink, 3)?
                                .0;
                            machine0_at = 2;
                            continue 'machine0;
                        }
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
                            self.memory.set_glue_sign(r, GlueSign(NORMAL));
                            self.memory.set_glue_set(r, 0.0);
                        };
                        if self.packing.total_shrink[o as usize] < -x && o == NORMAL
                            && self.memory.list_ptr(r) != 0
                        {
                            self.packing.last_badness = 1000000;
                            self.memory.set_glue_set(r, 1.0);
                            if -x - self.packing.total_shrink[0]
                                > self.equivalents.hfuzz()
                                || self.equivalents.hbadness() < 100
                            {
                                if self.equivalents.overfull_rule() > 0
                                    && -x - self.packing.total_shrink[0]
                                        > self.equivalents.hfuzz()
                                {
                                    while self.memory.link(q) != 0 {
                                        q = self.memory.link(q);
                                    }
                                    let t4 = self.new_rule()?;
                                    self.memory.set_link(q, t4);
                                    self.memory
                                        .set_width(
                                            self.memory.link(q),
                                            self.equivalents.overfull_rule(),
                                        );
                                }
                                self.printer.print_ln();
                                self.printer
                                    .print_nl(
                                        StrNumber(1250),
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
                                    .print(1251, &mut self.equivalents, &mut self.strings);
                                machine0_at = 1;
                                continue 'machine0;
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
                                            StrNumber(1252),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    self.printer
                                        .print_int(
                                            self.packing.last_badness,
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                    machine0_at = 1;
                                    continue 'machine0;
                                }
                            }
                        }
                        machine0_at = 2;
                        continue 'machine0;
                    };
                }
                1 => {
                    if self.page.output_active {
                        self.printer
                            .print(1245, &mut self.equivalents, &mut self.strings);
                    } else {
                        if self.packing.pack_begin_line != 0 {
                            if self.packing.pack_begin_line > 0 {
                                self.printer
                                    .print(1246, &mut self.equivalents, &mut self.strings);
                            } else {
                                self.printer
                                    .print(1247, &mut self.equivalents, &mut self.strings);
                            };
                            self.printer
                                .print_int(
                                    (self.packing.pack_begin_line).abs(),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(1248, &mut self.equivalents, &mut self.strings);
                        } else {
                            self.printer
                                .print(1249, &mut self.equivalents, &mut self.strings);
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
                    self.equivalents
                        .begin_diagnostic(&mut self.errors, &mut self.printer);
                    self.show_box(r)?;
                    self.equivalents
                        .end_diagnostic(true, &mut self.printer, &mut self.strings);
                    machine0_at = 2;
                }
                _ => {
                    if self.equivalents.texxet_en() {
                        if self.memory.info(self.etex.lr_ptr) != BEFORE {
                            while self.memory.link(q) != 0 {
                                q = self.memory.link(q);
                            }
                            loop {
                                self.memory.temp_ptr = q;
                                q = self
                                    .new_math(Scaled(0), self.memory.info(self.etex.lr_ptr))?;
                                self.memory.set_link(self.memory.temp_ptr, q);
                                self.etex.lr_problems += 10000;
                                self.memory.temp_ptr = self.etex.lr_ptr;
                                self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                                self.memory
                                    .set_link(self.memory.temp_ptr, self.memory.avail);
                                self.memory.avail = self.memory.temp_ptr;
                                self.memory.dyn_used -= 1;
                                if self.memory.info(self.etex.lr_ptr) == BEFORE {
                                    break;
                                }
                            };
                        }
                        if self.etex.lr_problems > 0 {
                            self.printer.print_ln();
                            self.printer
                                .print_nl(
                                    StrNumber(2006),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print_int(
                                    self.etex.lr_problems / 10000,
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(2007, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print_int(
                                    self.etex.lr_problems % 10000,
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(2008, &mut self.equivalents, &mut self.strings);
                            self.etex.lr_problems = 0;
                            machine0_at = 1;
                            continue 'machine0;
                        }
                        self.memory.temp_ptr = self.etex.lr_ptr;
                        self.etex.lr_ptr = self.memory.link(self.memory.temp_ptr);
                        self.memory.set_link(self.memory.temp_ptr, self.memory.avail);
                        self.memory.avail = self.memory.temp_ptr;
                        self.memory.dyn_used -= 1;
                        if self.etex.lr_ptr != 0 {
                            return Err(Exit::Confusion(StrNumber(2005)));
                        }
                    }
                    if m == 2 && self.packing.font_expand_ratio != 0 {
                        self.packing.font_expand_ratio = fix_int(
                            self.packing.font_expand_ratio,
                            -1000,
                            1000,
                        );
                        q = self.memory.list_ptr(r);
                        self.memory.free_node(r, BOX_NODE_SIZE);
                        r = self.hpack(q, w, 3)?;
                    }
                    ret = r;
                    break 'machine0;
                }
            };
        };
        Ok(ret)
    }

    /// The `vpack` subroutine is actually a special case of a slightly more
    /// general routine called `vpackage`, which has four parameters. The fourth
    /// parameter, which is `max_dimen` in the case of `vpack`, specifies the
    /// maximum depth of the page box that is constructed. The depth is first
    /// computed by the normal rules; if it exceeds this limit, the reference
    /// point is simply moved down until the limiting depth is attained.
    ///
    /// §851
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
                        return Err(Exit::Confusion(StrNumber(1253)));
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
                            WHATSIT_NODE => {
                                if self.memory.subtype(p) == 12
                                    || self.memory.subtype(p) == 14
                                {
                                    x = x + d + self.memory.pdf_height(p);
                                    d = self.memory.pdf_depth(p);
                                    s = Scaled(0);
                                    if self.memory.pdf_width(p) + s > w {
                                        w = self.memory.pdf_width(p) + s;
                                    }
                                }
                            }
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
                    self.memory.set_glue_sign(r, GlueSign(NORMAL));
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
                        self.memory.set_glue_sign(r, GlueSign(NORMAL));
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
                                            StrNumber(1242),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                } else {
                                    self.printer
                                        .print_nl(
                                            StrNumber(1243),
                                            &mut self.equivalents,
                                            &mut self.strings,
                                        );
                                };
                                self.printer
                                    .print(1254, &mut self.equivalents, &mut self.strings);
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
                        self.memory.set_glue_sign(r, GlueSign(NORMAL));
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
                                    StrNumber(1255),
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
                                .print(1256, &mut self.equivalents, &mut self.strings);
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
                                        StrNumber(1257),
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
                self.printer.print(1245, &mut self.equivalents, &mut self.strings);
            } else {
                if self.packing.pack_begin_line != 0 {
                    self.printer.print(1247, &mut self.equivalents, &mut self.strings);
                    self.printer
                        .print_int(
                            (self.packing.pack_begin_line).abs(),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(1248, &mut self.equivalents, &mut self.strings);
                } else {
                    self.printer.print(1249, &mut self.equivalents, &mut self.strings);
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
            self.show_box(r)?;
            self.equivalents.end_diagnostic(true, &mut self.printer, &mut self.strings);
        };
        ret = r;
        Ok(ret)
    }

    /// When a box is being appended to the current vertical list, the
    /// baselineskip calculation is handled by the `append_to_vlist` routine.
    ///
    /// §862
    pub fn append_to_vlist(&mut self, mut b: Pointer) -> Result<(), Exit> {
        let mut d: Scaled = Scaled(0);
        let mut p: Pointer = Pointer(0);
        if self.modes.prev_depth() > self.equivalents.pdf_ignored_dimen() {
            d = self.memory.width(Pointer(self.equivalents.baseline_skip()))
                - Scaled(self.modes.prev_depth()) - self.memory.height(b);
            if d < self.equivalents.line_skip_limit() {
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
