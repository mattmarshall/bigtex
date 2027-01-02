//! Typesetting formulas.
//!
//! Methods of [`Tex`]:
//!
//! - [`clean_box`](crate::Tex::clean_box): The recursion in `mlist_to_hlist` is due primarily to a subroutine called `clean_box` that puts a given noad field into a box using a given math style; `mlist_to_hlist` can call `clean_box`, which can call `mlist_to_hlist`.
//! - [`fetch`](crate::Tex::fetch): Unpack the `math_char` field `a`.
//! - [`make_over`](crate::Tex::make_over): Most of the actual construction work of `mlist_to_hlist` is done by procedures with names like `make_fraction`, `make_radical`, etc.
//! - [`make_under`](crate::Tex::make_under)
//! - [`make_vcenter`](crate::Tex::make_vcenter)
//! - [`make_radical`](crate::Tex::make_radical): According to the rules in the `DVI` file specifications, we ensure alignment between a square root sign and the rule above its nucleus by assuming that the baseline of the square-root symbol is the same as the bottom of the rule.
//! - [`make_math_accent`](crate::Tex::make_math_accent): Slants are not considered when placing accents in math mode.
//! - [`make_fraction`](crate::Tex::make_fraction): The `make_fraction` procedure is a bit different because it sets `new_hlist(q)` directly rather than making a sub-box.
//! - [`make_op`](crate::Tex::make_op): If the nucleus of an `op_noad` is a single character, it is to be centered vertically with respect to the axis, after first being enlarged (via a character list in the font) if we are in display style.
//! - [`make_ord`](crate::Tex::make_ord): A ligature found in a math formula does not create a `ligature_node`, because there is no question of hyphenation afterwards; the ligature will simply be stored in an ordinary `char_node`, after residing in an `ord_noad`.
//! - [`make_scripts`](crate::Tex::make_scripts): The purpose of `make_scripts(q,delta)` is to attach the subscript and/or superscript of noad `q` to the list that starts at `new_hlist(q)`, given that the subscript and superscript aren’t both empty.
//! - [`make_left_right`](crate::Tex::make_left_right): The `make_left_right` function constructs a left or right delimiter of the required size and returns the value `open_noad` or `close_noad`.
//! - [`mlist_to_hlist`](crate::Tex::mlist_to_hlist): Here is the overall plan of `mlist_to_hlist`, and the list of its local variables.
//!
//! # Typesetting math formulas
//!
//! Part 36 of the book, §902 to §950.
//!
//! ## §902
//!
//! TeX’s most important routine for dealing with formulas is called
//! [`mlist_to_hlist`].  After a formula has been scanned and represented as an
//! mlist, this routine converts it to an hlist that can be placed into a box
//! or incorporated into the text of a paragraph. There are three implicit
//! parameters, passed in global variables: [`cur_mlist`] points to the first
//! node or noad in the given mlist (and it might be `null`); [`cur_style`] is a
//! style code; and [`mlist_penalties`] is `true` if penalty nodes for potential
//! line breaks are to be inserted into the resulting hlist. After
//! [`mlist_to_hlist`] has acted, [`link(temp_head)`] points to the translated hlist.
//!
//! Since mlists can be inside mlists, the procedure is recursive. And since this
//! is not part of TeX’s inner loop, the program has been written in a manner
//! that stresses compactness over efficiency.
//!
//! ## §904
//!
//! Here we save memory space in a common case.
//!
//! ## §907
//!
//! The outputs of [`fetch`] are placed in global variables.
//!
//! ## §908
//!
//! We need to do a lot of different things, so [`mlist_to_hlist`] makes two
//! passes over the given mlist.
//!
//! The first pass does most of the processing: It removes “mu” spacing from
//! glue, it recursively evaluates all subsidiary mlists so that only the
//! top-level mlist remains to be handled, it puts fractions and square roots
//! and such things into boxes, it attaches subscripts and superscripts, and
//! it computes the overall height and depth of the top-level mlist so that
//! the size of delimiters for a [`left_noad`] and a [`right_noad`] will be known.
//! The hlist resulting from each noad is recorded in that noad’s [`new_hlist`]
//! field, an integer field that replaces the `nucleus` or `thickness`.
//!
//! The second pass eliminates all noads and inserts the correct glue and
//! penalties between nodes.
//!
//! ## §910
//!
//! We use the fact that no character nodes appear in an mlist, hence
//! the field [`type(q)`] is always present.
//!
//! ## §911
//!
//! One of the things we must do on the first pass is change a [`bin_noad`] to
//! an [`ord_noad`] if the [`bin_noad`] is not in the context of a binary operator.
//! The values of `r` and `r_type` make this fairly easy.
//!
//! ## §915
//!
//! Conditional math glue (‘`\nonscript`’) results in a [`glue_node`]
//! pointing to `zero_glue`, with `subtype(q)=cond_math_glue`; in such a case
//! the node following will be eliminated if it is a glue or kern node and if the
//! current size is different from [`text_size`]. Unconditional math glue
//! (‘`\muskip`’) is converted to normal glue by multiplying the dimensions
//! by [`cur_mu`].
//!
//! ## §928
//!
//! The numerator and denominator must be separated by a certain minimum
//! clearance, called `clr` in the following program. The difference between
//! `clr` and the actual clearance is twice `delta`.
//!
//! ## §929
//!
//! In the case of a fraction line, the minimum clearance depends on the actual
//! thickness of the line.
//!
//! ## §933
//!
//! The following program builds a vlist box `v` for displayed limits. The
//! width of the box is not affected by the fact that the limits may be skewed.
//!
//! ## §934
//!
//! We use `shift_up` and `shift_down` in the following program for the
//! amount of glue between the displayed operator `y` and its limits `x` and
//! `z`. The vlist inside box `v` will consist of `x` followed by `y` followed
//! by `z`, with kern nodes for the spaces between and around them.
//!
//! ## §936
//!
//! Note that a ligature between an [`ord_noad`] and another kind of noad
//! is replaced by an [`ord_noad`], when the two noads collapse into one.
//! But we could make a parenthesis (say) change shape when it follows
//! certain letters. Presumably a font designer will define such
//! ligatures only when this convention makes sense.
//!
//! ~~~text
//! \chardef\?='174 % vertical line to indicate character retention
//! ~~~
//!
//! ## §937
//!
//! When we get to the following part of the program, we have “fallen through”
//! from cases that did not lead to `check_dimensions` or `done_with_noad` or
//! `done_with_node`. Thus, `q` points to a noad whose nucleus may need to be
//! converted to an hlist, and whose subscripts and superscripts need to be
//! appended if they are present.
//!
//! If `nucleus(q)` is not a [`math_char`], the variable `delta` is the amount
//! by which a superscript should be moved right with respect to a subscript
//! when both are present.
//!
//! ## §940
//!
//! When there is a subscript without a superscript, the top of the subscript
//! should not exceed the baseline plus four-fifths of the x-height.
//!
//! ## §941
//!
//! The bottom of a superscript should never descend below the baseline plus
//! one-fourth of the x-height.
//!
//! ## §942
//!
//! When both subscript and superscript are present, the subscript must be
//! separated from the superscript by at least four times [`default_rule_thickness`].
//! If this condition would be violated, the subscript moves down, after which
//! both subscript and superscript move up so that the bottom of the superscript
//! is at least as high as the baseline plus four-fifths of the x-height.
//!
//! ## §943
//!
//! We have now tied up all the loose ends of the first pass of [`mlist_to_hlist`].
//! The second pass simply goes through and hooks everything together with the
//! proper glue and penalties. It also handles the [`left_noad`] and [`right_noad`] that
//! might be present, since [`max_h`] and `max_d` are now known. Variable `p` points
//! to a node at the current end of the final hlist.
//!
//! ## §944
//!
//! Just before doing the big `case` switch in the second pass, the program
//! sets up default values so that most of the branches are short.
//!
//! ## §947
//!
//! The inter-element spacing in math formulas depends on an `8×8` table that
//! TeX preloads as a 64-digit string. The elements of this string have the
//! following significance:
//!
//! ~~~text
//! \vbox{\halign{#\hfil\cr
//! \.0 means no space;\cr
//! \.1 means a conditional thin space (\.{\\nonscript\\mskip\\thinmuskip});\cr
//! \.2 means a thin space (\.{\\mskip\\thinmuskip});\cr
//! \.3 means a conditional medium space
//!   (\.{\\nonscript\\mskip\\medmuskip});\cr
//! \.4 means a conditional thick space
//!   (\.{\\nonscript\\mskip\\thickmuskip});\cr
//! \.* means an impossible case.\cr}}
//! ~~~
//!
//! This is all pretty cryptic, but *The TeXbook* explains what is
//! supposed to happen, and the string makes it happen.
//!
//! A global variable [`magic_offset`] is computed so that if `a` and `b` are
//! in the range `ord_noad..inner_noad`, then `str_pool[a*8+b+magic_offset]`
//! is the digit for spacing between noad types `a` and `b`.
//!
//! If Pascal had provided a good way to preload constant arrays, this part of
//! the program would not have been so strange.
//!
//! ## §950
//!
//! We insert a penalty node after the hlist entries of noad `q` if `pen`
//! is not an “infinite” penalty, and if the node immediately following `q`
//! is not a penalty node or a [`rel_noad`] or absent entirely.
//!
//! [`bin_noad`]: crate::math::BIN_NOAD
//! [`cur_mlist`]: field@crate::math::typeset::MathStyle::cur_mlist
//! [`cur_mu`]: field@crate::math::typeset::MathStyle::cur_mu
//! [`cur_style`]: field@crate::math::typeset::MathStyle::cur_style
//! [`default_rule_thickness`]: crate::equivalents::Equivalents::default_rule_thickness
//! [`fetch`]: crate::Tex::fetch
//! [`glue_node`]: crate::memory::nodes::GLUE_NODE
//! [`left_noad`]: crate::math::LEFT_NOAD
//! [`link(temp_head)`]: crate::memory::Memory::link
//! [`magic_offset`]: field@crate::math::typeset::MathStyle::magic_offset
//! [`math_char`]: crate::math::MATH_CHAR
//! [`max_h`]: field@crate::dvi::ship::DviWriter::max_h
//! [`mlist_penalties`]: field@crate::math::typeset::MathStyle::mlist_penalties
//! [`mlist_to_hlist`]: crate::Tex::mlist_to_hlist
//! [`new_hlist`]: crate::memory::Memory::new_hlist
//! [`ord_noad`]: crate::math::ORD_NOAD
//! [`rel_noad`]: crate::math::REL_NOAD
//! [`right_noad`]: crate::math::RIGHT_NOAD
//! [`text_size`]: crate::math::params::TEXT_SIZE
//! [`type(q)`]: crate::memory::Memory::type_

use crate::Tex;
use crate::config::{EMPTY, FONT_BASE};
use crate::strings::StrNumber;
use crate::arith::{Scaled, half};
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::{Memory, Pointer};
use crate::memory::word::{FourQuarters, MIN_QUARTERWORD, TwoHalves};
use crate::memory::nodes::*;
use crate::equivalents::{MED_MU_SKIP_CODE, THICK_MU_SKIP_CODE, THIN_MU_SKIP_CODE};
use crate::fonts::{InternalFontNumber, LIG_TAG, LIST_TAG, SPACE_CODE, X_HEIGHT_CODE};
use crate::build::pack::ADDITIONAL;
use crate::math::*;
use crate::math::params::{SCRIPT_SCRIPT_SIZE, SCRIPT_SIZE, TEXT_SIZE};
use pascal_rt::{code, odd, zero};

/// §947
pub const MATH_SPACING: i32 = 1291;

/// Style code at current place in the list.
///
/// §902
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurStyle(pub i32);

code!(CurStyle);

/// Typesetting formulas.
pub struct MathStyle {
    /// §867
    pub empty_field: TwoHalves,
    /// §867
    pub null_delimiter: FourQuarters,
    /// Beginning of mlist to be translated.
    ///
    /// §902
    pub cur_mlist: Pointer,
    /// Style code at current place in the list.
    ///
    /// §902
    pub cur_style: CurStyle,
    /// Size code corresponding to [`cur_style`].
    ///
    /// §902
    ///
    /// [`cur_style`]: field@crate::math::typeset::MathStyle::cur_style
    pub cur_size: i32,
    /// The math unit width corresponding to [`cur_size`].
    ///
    /// §902
    ///
    /// [`cur_size`]: field@crate::math::typeset::MathStyle::cur_size
    pub cur_mu: Scaled,
    /// Should [`mlist_to_hlist`] insert penalties?
    ///
    /// §902
    ///
    /// [`mlist_to_hlist`]: crate::Tex::mlist_to_hlist
    pub mlist_penalties: bool,
    /// The `font` field of a [`math_char`].
    ///
    /// §907
    ///
    /// [`math_char`]: crate::math::MATH_CHAR
    pub cur_f: InternalFontNumber,
    /// The `character` field of a [`math_char`].
    ///
    /// §907
    ///
    /// [`math_char`]: crate::math::MATH_CHAR
    pub cur_c: i32,
    /// The `char_info` of a [`math_char`], or a lig/kern instruction.
    ///
    /// §907
    ///
    /// [`math_char`]: crate::math::MATH_CHAR
    pub cur_i: FourQuarters,
    /// Used to find inter-element spacing.
    ///
    /// §947
    pub magic_offset: i32,
}

impl Default for MathStyle {
    fn default() -> Self {
        MathStyle {
            empty_field: zero(),
            null_delimiter: zero(),
            cur_mlist: Pointer(0),
            cur_style: CurStyle(0),
            cur_size: 0,
            cur_mu: Scaled(0),
            mlist_penalties: false,
            cur_f: InternalFontNumber(0),
            cur_c: 0,
            cur_i: zero(),
            magic_offset: 0,
        }
    }
}

impl Memory {
    /// The translation of an mlist.
    ///
    /// §908
    pub fn new_hlist(&self, p: Pointer) -> Pointer {
        Pointer(self.mem[(p + 1).index()].int())
    }

    /// The translation of an mlist.
    ///
    /// §908
    pub fn set_new_hlist(&mut self, p: Pointer, v: Pointer) {
        self.mem[(p + 1).index()].set_int(v.0);
    }
}

/// # Typesetting formulas
///
/// See [`math::typeset`](crate::math::typeset).
impl Tex {
    /// The recursion in [`mlist_to_hlist`] is due primarily to a subroutine
    /// called `clean_box` that puts a given noad field into a box using a given
    /// math style; [`mlist_to_hlist`] can call `clean_box`, which can call
    /// [`mlist_to_hlist`].
    ///
    /// The box returned by `clean_box` is “clean” in the
    /// sense that its [`shift_amount`] is zero.
    ///
    /// §903
    ///
    /// [`mlist_to_hlist`]: crate::Tex::mlist_to_hlist
    /// [`shift_amount`]: crate::memory::Memory::shift_amount
    pub fn clean_box(
        &mut self,
        mut p: Pointer,
        mut s: CurStyle,
    ) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut save_style: CurStyle = CurStyle(0);
        let mut x: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        'l40: {
            match self.memory.link(p) {
                Pointer(MATH_CHAR) => {
                    self.math.cur_mlist = self.new_noad()?;
                    self.memory.mem[(self.math.cur_mlist + 1).index()] = self
                        .memory
                        .mem[p.index()];
                }
                Pointer(SUB_BOX) => {
                    q = Pointer(self.memory.info(p));
                    break 'l40;
                }
                Pointer(SUB_MLIST) => {
                    self.math.cur_mlist = Pointer(self.memory.info(p));
                }
                _ => {
                    q = self.new_null_box()?;
                    break 'l40;
                }
            };
            save_style = self.math.cur_style;
            self.math.cur_style = s;
            self.math.mlist_penalties = false;
            self.mlist_to_hlist()?;
            q = self.memory.link(Pointer(4999996));
            self.math.cur_style = save_style;
            if self.math.cur_style < SCRIPT_STYLE {
                self.math.cur_size = TEXT_SIZE;
            } else {
                self.math.cur_size = 16 * ((self.math.cur_style.0 - TEXT_STYLE.0) / 2);
            };
            self.math.cur_mu = self
                .arith
                .x_over_n(
                    Scaled(
                        self
                            .fonts
                            .font_info[(6
                                + self
                                    .fonts
                                    .param_base[self
                                    .equivalents
                                    .fam_fnt(2 + self.math.cur_size)
                                    .index()]) as usize]
                            .int(),
                    ),
                    18,
                );
        };
        if self.memory.is_char_node(q) || q == 0 {
            x = self.hpack(q, Scaled(0), ADDITIONAL)?;
        } else if self.memory.link(q) == 0 && self.memory.type_(q) <= VLIST_NODE
            && self.memory.shift_amount(q) == 0
        {
            x = q;
        } else {
            x = self.hpack(q, Scaled(0), ADDITIONAL)?;
        };
        q = self.memory.list_ptr(x);
        if self.memory.is_char_node(q) {
            r = self.memory.link(q);
            if r != 0 {
                if self.memory.link(r) == 0 {
                    if !self.memory.is_char_node(r) {
                        if self.memory.type_(r) == KERN_NODE {
                            self.memory.free_node(r, SMALL_NODE_SIZE);
                            self.memory.set_link(q, Pointer(0));
                        }
                    }
                }
            }
        }
        ret = x;
        Ok(ret)
    }

    /// Unpack the [`math_char`] field `a`.
    ///
    /// It is convenient to have a procedure that converts a [`math_char`]
    /// field to an “unpacked” form. The `fetch` routine sets [`cur_f`], [`cur_c`],
    /// and [`cur_i`] to the font code, character code, and character information bytes of
    /// a given noad field. It also takes care of issuing error messages for
    /// nonexistent characters; in such cases, `char_exists(cur_i)` will be `false`
    /// after `fetch` has acted, and the field will also have been reset to [`empty`].
    ///
    /// §905
    ///
    /// [`cur_c`]: field@crate::math::typeset::MathStyle::cur_c
    /// [`cur_f`]: field@crate::math::typeset::MathStyle::cur_f
    /// [`cur_i`]: field@crate::math::typeset::MathStyle::cur_i
    /// [`empty`]: crate::config::EMPTY
    /// [`math_char`]: crate::math::MATH_CHAR
    pub fn fetch(&mut self, mut a: Pointer) -> Result<(), Exit> {
        self.math.cur_c = self.memory.subtype(a);
        self.math.cur_f = self
            .equivalents
            .fam_fnt(self.memory.type_(a).0 + self.math.cur_size);
        if self.math.cur_f == FONT_BASE {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(264), &mut self.equivalents, &mut self.strings);
            self.printer.print(347, &mut self.equivalents, &mut self.strings);
            self.equivalents
                .print_size(self.math.cur_size, &mut self.printer, &mut self.strings);
            self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
            self.printer
                .print_int(
                    self.memory.type_(a).0,
                    &mut self.equivalents,
                    &mut self.strings,
                );
            self.printer.print(1283, &mut self.equivalents, &mut self.strings);
            self.printer
                .print(self.math.cur_c, &mut self.equivalents, &mut self.strings);
            self.printer.print_char(41, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 4;
            self.errors.help_line[3] = StrNumber(1284);
            self.errors.help_line[2] = StrNumber(1285);
            self.errors.help_line[1] = StrNumber(1286);
            self.errors.help_line[0] = StrNumber(1287);
            self.error()?;
            self.math.cur_i = self.fonts.null_character;
            self.memory.set_link(a, Pointer(EMPTY));
        } else {
            if self.math.cur_c >= self.fonts.font_bc[self.math.cur_f.index()] as i32
                && self.math.cur_c <= self.fonts.font_ec[self.math.cur_f.index()] as i32
            {
                self.math.cur_i = self
                    .fonts
                    .font_info[(self.fonts.char_base[self.math.cur_f.index()]
                        + self.math.cur_c) as usize]
                    .qqqq();
            } else {
                self.math.cur_i = self.fonts.null_character;
            };
            if !(self.math.cur_i.b0 as i32 > MIN_QUARTERWORD) {
                self.char_warning(self.math.cur_f, self.math.cur_c);
                self.memory.set_link(a, Pointer(EMPTY));
                self.math.cur_i = self.fonts.null_character;
            }
        };
        Ok(())
    }

    /// Most of the actual construction work of [`mlist_to_hlist`] is done
    /// by procedures with names
    /// like [`make_fraction`], [`make_radical`], etc. To illustrate
    /// the general setup of such procedures, let’s begin with a couple of
    /// simple ones.
    ///
    /// §917
    ///
    /// [`make_fraction`]: crate::Tex::make_fraction
    /// [`make_radical`]: crate::Tex::make_radical
    /// [`mlist_to_hlist`]: crate::Tex::mlist_to_hlist
    pub fn make_over(&mut self, mut q: Pointer) -> Result<(), Exit> {
        let t1 = {
            let t0 = self
                .clean_box(q + 1, CurStyle(2 * (self.math.cur_style.0 / 2) + CRAMPED))?;
            self.overbar(
                t0,
                3 * self.equivalents.default_rule_thickness(&self.fonts, &self.math),
                self.equivalents.default_rule_thickness(&self.fonts, &self.math),
            )?
        }
            .0;
        self.memory.set_info(q + 1, t1);
        self.memory.set_link(q + 1, Pointer(SUB_BOX));
        Ok(())
    }

    /// §918
    pub fn make_under(&mut self, mut q: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut x: Pointer = Pointer(0);
        let mut y: Pointer = Pointer(0);
        let mut delta: Scaled = Scaled(0);
        x = self.clean_box(q + 1, self.math.cur_style)?;
        p = self
            .new_kern(
                3 * self.equivalents.default_rule_thickness(&self.fonts, &self.math),
            )?;
        self.memory.set_link(x, p);
        let t0 = self
            .fraction_rule(
                self.equivalents.default_rule_thickness(&self.fonts, &self.math),
            )?;
        self.memory.set_link(p, t0);
        y = self.vpackage(x, Scaled(0), ADDITIONAL, Scaled(1073741823))?;
        delta = self.memory.height(y) + self.memory.depth(y)
            + self.equivalents.default_rule_thickness(&self.fonts, &self.math);
        self.memory.set_height(y, self.memory.height(x));
        self.memory.set_depth(y, delta - self.memory.height(y));
        self.memory.set_info(q + 1, y.0);
        self.memory.set_link(q + 1, Pointer(SUB_BOX));
        Ok(())
    }

    /// §919
    pub fn make_vcenter(&mut self, mut q: Pointer) -> Result<(), Exit> {
        let mut v: Pointer = Pointer(0);
        let mut delta: Scaled = Scaled(0);
        v = Pointer(self.memory.info(q + 1));
        if self.memory.type_(v) != VLIST_NODE {
            return Err(Exit::Confusion(StrNumber(610)));
        }
        delta = self.memory.height(v) + self.memory.depth(v);
        let t0 = Scaled(
            self
                .fonts
                .font_info[(22
                    + self
                        .fonts
                        .param_base[self
                        .equivalents
                        .fam_fnt(2 + self.math.cur_size)
                        .index()]) as usize]
                .int() + half(delta.0),
        );
        self.memory.set_height(v, t0);
        self.memory.set_depth(v, delta - self.memory.height(v));
        Ok(())
    }

    /// According to the rules in the `DVI` file specifications, we ensure alignment
    /// between a square root sign and the rule above its nucleus by assuming that the
    /// baseline of the square-root symbol is the same as the bottom of the rule. The
    /// height of the square-root symbol will be the thickness of the rule, and the
    /// depth of the square-root symbol should exceed or equal the height-plus-depth
    /// of the nucleus plus a certain minimum clearance `clr`. The symbol will be
    /// placed so that the actual clearance is `clr` plus half the excess.
    ///
    /// §920
    pub fn make_radical(&mut self, mut q: Pointer) -> Result<(), Exit> {
        let mut x: Pointer = Pointer(0);
        let mut y: Pointer = Pointer(0);
        let mut delta: Scaled = Scaled(0);
        let mut clr: Scaled = Scaled(0);
        x = self.clean_box(q + 1, CurStyle(2 * (self.math.cur_style.0 / 2) + CRAMPED))?;
        if self.math.cur_style < TEXT_STYLE {
            clr = self.equivalents.default_rule_thickness(&self.fonts, &self.math)
                + Scaled(
                    (self
                        .fonts
                        .font_info[(5
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int())
                        .abs() / 4,
                );
        } else {
            clr = self.equivalents.default_rule_thickness(&self.fonts, &self.math);
            clr += (clr).abs() / 4;
        };
        y = self
            .var_delimiter(
                q + 4,
                self.math.cur_size,
                self.memory.height(x) + self.memory.depth(x) + clr
                    + self.equivalents.default_rule_thickness(&self.fonts, &self.math),
            )?;
        delta = self.memory.depth(y)
            - (self.memory.height(x) + self.memory.depth(x) + clr);
        if delta > 0 {
            clr = clr + Scaled(half(delta.0));
        }
        self.memory.set_shift_amount(y, -(self.memory.height(x) + clr));
        let t0 = self.overbar(x, clr, self.memory.height(y))?;
        self.memory.set_link(y, t0);
        let t1 = self.hpack(y, Scaled(0), ADDITIONAL)?.0;
        self.memory.set_info(q + 1, t1);
        self.memory.set_link(q + 1, Pointer(SUB_BOX));
        Ok(())
    }

    /// Slants are not considered when placing accents in math mode. The accenter is
    /// centered over the accentee, and the accent width is treated as zero with
    /// respect to the size of the final box.
    ///
    /// §921
    pub fn make_math_accent(&mut self, mut q: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut x: Pointer = Pointer(0);
        let mut y: Pointer = Pointer(0);
        let mut a: i32 = 0;
        let mut c: i32 = 0;
        let mut f: InternalFontNumber = InternalFontNumber(0);
        let mut i: FourQuarters = zero();
        let mut s: Scaled = Scaled(0);
        let mut h: Scaled = Scaled(0);
        let mut delta: Scaled = Scaled(0);
        let mut w: Scaled = Scaled(0);
        self.fetch(q + 4)?;
        if self.math.cur_i.b0 as i32 > MIN_QUARTERWORD {
            'l30: {
                'l31: {
                    i = self.math.cur_i;
                    c = self.math.cur_c;
                    f = self.math.cur_f;
                    s = Scaled(0);
                    if self.memory.link(q + 1) == MATH_CHAR {
                        self.fetch(q + 1)?;
                        if self.math.cur_i.b2 as i32 % 4 == LIG_TAG {
                            a = self.fonts.lig_kern_base[self.math.cur_f.index()]
                                + self.math.cur_i.b3 as i32;
                            self.math.cur_i = self.fonts.font_info[a as usize].qqqq();
                            if self.math.cur_i.b0 as i32 > 128 {
                                a = self.fonts.lig_kern_base[self.math.cur_f.index()]
                                    + 256 * self.math.cur_i.b2 as i32
                                    + self.math.cur_i.b3 as i32;
                                self.math.cur_i = self.fonts.font_info[a as usize].qqqq();
                            }
                            loop {
                                if self.math.cur_i.b1 as i32
                                    == self.fonts.skew_char[self.math.cur_f.index()]
                                {
                                    if self.math.cur_i.b2 as i32 >= 128 {
                                        if self.math.cur_i.b0 as i32 <= 128 {
                                            s = Scaled(
                                                self
                                                    .fonts
                                                    .font_info[(self.fonts.kern_base[self.math.cur_f.index()]
                                                        + 256 * self.math.cur_i.b2 as i32
                                                        + self.math.cur_i.b3 as i32) as usize]
                                                    .int(),
                                            );
                                        }
                                    }
                                    break 'l31;
                                }
                                if self.math.cur_i.b0 as i32 >= 128 {
                                    break 'l31;
                                }
                                a = a + self.math.cur_i.b0 as i32 + 1;
                                self.math.cur_i = self.fonts.font_info[a as usize].qqqq();
                            };
                        }
                    }
                };
                x = self
                    .clean_box(
                        q + 1,
                        CurStyle(2 * (self.math.cur_style.0 / 2) + CRAMPED),
                    )?;
                w = self.memory.width(x);
                h = self.memory.height(x);
                loop {
                    if i.b2 as i32 % 4 != LIST_TAG {
                        break 'l30;
                    }
                    y = Pointer(i.b3 as i32);
                    i = self
                        .fonts
                        .font_info[(self.fonts.char_base[f.index()] + y).index()]
                        .qqqq();
                    if !(i.b0 as i32 > MIN_QUARTERWORD) {
                        break 'l30;
                    }
                    if self
                        .fonts
                        .font_info[(self.fonts.width_base[f.index()] + i.b0 as i32)
                            as usize]
                        .int() > w.0
                    {
                        break 'l30;
                    }
                    c = y.0;
                };
            };
            if h.0
                < self
                    .fonts
                    .font_info[(X_HEIGHT_CODE + self.fonts.param_base[f.index()])
                        as usize]
                    .int()
            {
                delta = h;
            } else {
                delta = Scaled(
                    self
                        .fonts
                        .font_info[(X_HEIGHT_CODE + self.fonts.param_base[f.index()])
                            as usize]
                        .int(),
                );
            };
            if self.memory.link(q + 2) != EMPTY || self.memory.link(q + 3) != EMPTY {
                if self.memory.link(q + 1) == MATH_CHAR {
                    self.memory.flush_node_list(x)?;
                    x = self.new_noad()?;
                    self.memory.mem[(x + 1).index()] = self.memory.mem[(q + 1).index()];
                    self.memory.mem[(x + 2).index()] = self.memory.mem[(q + 2).index()];
                    self.memory.mem[(x + 3).index()] = self.memory.mem[(q + 3).index()];
                    self.memory.mem[(q + 2).index()].hh = self.math.empty_field;
                    self.memory.mem[(q + 3).index()].hh = self.math.empty_field;
                    self.memory.set_link(q + 1, Pointer(SUB_MLIST));
                    self.memory.set_info(q + 1, x.0);
                    x = self.clean_box(q + 1, self.math.cur_style)?;
                    delta = delta + self.memory.height(x) - h;
                    h = self.memory.height(x);
                }
            }
            y = self.char_box(f, c)?;
            let t0 = s + Scaled(half((w - self.memory.width(y)).0));
            self.memory.set_shift_amount(y, t0);
            self.memory.set_width(y, Scaled(0));
            p = self.new_kern(-delta)?;
            self.memory.set_link(p, x);
            self.memory.set_link(y, p);
            y = self.vpackage(y, Scaled(0), ADDITIONAL, Scaled(1073741823))?;
            self.memory.set_width(y, self.memory.width(x));
            if self.memory.height(y) < h {
                p = self.new_kern(h - self.memory.height(y))?;
                self.memory.set_link(p, self.memory.list_ptr(y));
                self.memory.set_list_ptr(y, p);
                self.memory.set_height(y, h);
            }
            self.memory.set_info(q + 1, y.0);
            self.memory.set_link(q + 1, Pointer(SUB_BOX));
        }
        Ok(())
    }

    /// The `make_fraction` procedure is a bit different because it sets
    /// [`new_hlist(q)`] directly rather than making a sub-box.
    ///
    /// §926
    ///
    /// [`new_hlist(q)`]: crate::memory::Memory::new_hlist
    pub fn make_fraction(&mut self, mut q: Pointer) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut v: Pointer = Pointer(0);
        let mut x: Pointer = Pointer(0);
        let mut y: Pointer = Pointer(0);
        let mut z: Pointer = Pointer(0);
        let mut delta: Scaled = Scaled(0);
        let mut delta1: Scaled = Scaled(0);
        let mut delta2: Scaled = Scaled(0);
        let mut shift_up: Scaled = Scaled(0);
        let mut shift_down: Scaled = Scaled(0);
        let mut clr: Scaled = Scaled(0);
        if self.memory.width(q) == 1073741824 {
            self.memory
                .set_width(
                    q,
                    self.equivalents.default_rule_thickness(&self.fonts, &self.math),
                );
        }
        x = self
            .clean_box(
                q + 2,
                CurStyle(self.math.cur_style.0 + 2 - 2 * (self.math.cur_style.0 / 6)),
            )?;
        z = self
            .clean_box(
                q + 3,
                CurStyle(
                    2 * (self.math.cur_style.0 / 2) + 3 - 2 * (self.math.cur_style.0 / 6),
                ),
            )?;
        if self.memory.width(x) < self.memory.width(z) {
            x = self.rebox(x, self.memory.width(z))?;
        } else {
            z = self.rebox(z, self.memory.width(x))?;
        };
        if self.math.cur_style < TEXT_STYLE {
            shift_up = Scaled(
                self
                    .fonts
                    .font_info[(8
                        + self
                            .fonts
                            .param_base[self
                            .equivalents
                            .fam_fnt(2 + self.math.cur_size)
                            .index()]) as usize]
                    .int(),
            );
            shift_down = Scaled(
                self
                    .fonts
                    .font_info[(11
                        + self
                            .fonts
                            .param_base[self
                            .equivalents
                            .fam_fnt(2 + self.math.cur_size)
                            .index()]) as usize]
                    .int(),
            );
        } else {
            shift_down = Scaled(
                self
                    .fonts
                    .font_info[(12
                        + self
                            .fonts
                            .param_base[self
                            .equivalents
                            .fam_fnt(2 + self.math.cur_size)
                            .index()]) as usize]
                    .int(),
            );
            if self.memory.width(q) != 0 {
                shift_up = Scaled(
                    self
                        .fonts
                        .font_info[(9
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                );
            } else {
                shift_up = Scaled(
                    self
                        .fonts
                        .font_info[(10
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                );
            };
        };
        if self.memory.width(q) == 0 {
            if self.math.cur_style < TEXT_STYLE {
                clr = 7
                    * self.equivalents.default_rule_thickness(&self.fonts, &self.math);
            } else {
                clr = 3
                    * self.equivalents.default_rule_thickness(&self.fonts, &self.math);
            };
            delta = Scaled(
                half(
                    (clr
                        - (shift_up - self.memory.depth(x)
                            - (self.memory.height(z) - shift_down)))
                        .0,
                ),
            );
            if delta > 0 {
                shift_up += delta;
                shift_down += delta;
            }
        } else {
            if self.math.cur_style < TEXT_STYLE {
                clr = 3 * self.memory.width(q);
            } else {
                clr = self.memory.width(q);
            };
            delta = Scaled(half(self.memory.width(q).0));
            delta1 = clr
                - (shift_up - self.memory.depth(x)
                    - (Scaled(
                        self
                            .fonts
                            .font_info[(22
                                + self
                                    .fonts
                                    .param_base[self
                                    .equivalents
                                    .fam_fnt(2 + self.math.cur_size)
                                    .index()]) as usize]
                            .int(),
                    ) + delta));
            delta2 = clr
                - (Scaled(
                    self
                        .fonts
                        .font_info[(22
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                ) - delta - (self.memory.height(z) - shift_down));
            if delta1 > 0 {
                shift_up += delta1;
            }
            if delta2 > 0 {
                shift_down += delta2;
            }
        };
        v = self.new_null_box()?;
        self.memory.set_type(v, VLIST_NODE);
        self.memory.set_height(v, shift_up + self.memory.height(x));
        self.memory.set_depth(v, self.memory.depth(z) + shift_down);
        self.memory.set_width(v, self.memory.width(x));
        if self.memory.width(q) == 0 {
            p = self
                .new_kern(
                    shift_up - self.memory.depth(x)
                        - (self.memory.height(z) - shift_down),
                )?;
            self.memory.set_link(p, z);
        } else {
            y = self.fraction_rule(self.memory.width(q))?;
            p = self
                .new_kern(
                    Scaled(
                        self
                            .fonts
                            .font_info[(22
                                + self
                                    .fonts
                                    .param_base[self
                                    .equivalents
                                    .fam_fnt(2 + self.math.cur_size)
                                    .index()]) as usize]
                            .int(),
                    ) - delta - (self.memory.height(z) - shift_down),
                )?;
            self.memory.set_link(y, p);
            self.memory.set_link(p, z);
            p = self
                .new_kern(
                    shift_up - self.memory.depth(x)
                        - (Scaled(
                            self
                                .fonts
                                .font_info[(22
                                    + self
                                        .fonts
                                        .param_base[self
                                        .equivalents
                                        .fam_fnt(2 + self.math.cur_size)
                                        .index()]) as usize]
                                .int(),
                        ) + delta),
                )?;
            self.memory.set_link(p, y);
        };
        self.memory.set_link(x, p);
        self.memory.set_list_ptr(v, x);
        if self.math.cur_style < TEXT_STYLE {
            delta = Scaled(
                self
                    .fonts
                    .font_info[(20
                        + self
                            .fonts
                            .param_base[self
                            .equivalents
                            .fam_fnt(2 + self.math.cur_size)
                            .index()]) as usize]
                    .int(),
            );
        } else {
            delta = Scaled(
                self
                    .fonts
                    .font_info[(21
                        + self
                            .fonts
                            .param_base[self
                            .equivalents
                            .fam_fnt(2 + self.math.cur_size)
                            .index()]) as usize]
                    .int(),
            );
        };
        x = self.var_delimiter(q + 4, self.math.cur_size, delta)?;
        self.memory.set_link(x, v);
        z = self.var_delimiter(q + 5, self.math.cur_size, delta)?;
        self.memory.set_link(v, z);
        let t0 = self.hpack(x, Scaled(0), ADDITIONAL)?;
        self.memory.set_new_hlist(q, t0);
        Ok(())
    }

    /// If the nucleus of an [`op_noad`] is a single character, it is to be
    /// centered vertically with respect to the axis, after first being enlarged
    /// (via a character list in the font) if we are in display style.  The normal
    /// convention for placing displayed limits is to put them above and below the
    /// operator in display style.
    ///
    /// The italic correction is removed from the character if there is a subscript
    /// and the limits are not being displayed. The `make_op`
    /// routine returns the value that should be used as an offset between
    /// subscript and superscript.
    ///
    /// After `make_op` has acted, [`subtype(q)`] will be [`limits`] if and only if
    /// the limits have been set above and below the operator. In that case,
    /// [`new_hlist(q)`] will already contain the desired final box.
    ///
    /// §932
    ///
    /// [`limits`]: crate::math::LIMITS
    /// [`new_hlist(q)`]: crate::memory::Memory::new_hlist
    /// [`op_noad`]: crate::math::OP_NOAD
    /// [`subtype(q)`]: crate::memory::Memory::subtype
    pub fn make_op(&mut self, mut q: Pointer) -> Result<Scaled, Exit> {
        let mut ret: Scaled = Scaled(0);
        let mut delta: Scaled = Scaled(0);
        let mut p: Pointer = Pointer(0);
        let mut v: Pointer = Pointer(0);
        let mut x: Pointer = Pointer(0);
        let mut y: Pointer = Pointer(0);
        let mut z: Pointer = Pointer(0);
        let mut c: i32 = 0;
        let mut i: FourQuarters = zero();
        let mut shift_up: Scaled = Scaled(0);
        let mut shift_down: Scaled = Scaled(0);
        if self.memory.subtype(q) == NORMAL && self.math.cur_style < TEXT_STYLE {
            self.memory.set_subtype(q, LIMITS);
        }
        if self.memory.link(q + 1) == MATH_CHAR {
            self.fetch(q + 1)?;
            if self.math.cur_style < TEXT_STYLE
                && self.math.cur_i.b2 as i32 % 4 == LIST_TAG
            {
                c = self.math.cur_i.b3 as i32;
                i = self
                    .fonts
                    .font_info[(self.fonts.char_base[self.math.cur_f.index()] + c)
                        as usize]
                    .qqqq();
                if i.b0 as i32 > MIN_QUARTERWORD {
                    self.math.cur_c = c;
                    self.math.cur_i = i;
                    self.memory.set_subtype(q + 1, c);
                }
            }
            delta = Scaled(
                self
                    .fonts
                    .font_info[(self.fonts.italic_base[self.math.cur_f.index()]
                        + self.math.cur_i.b2 as i32 / 4) as usize]
                    .int(),
            );
            x = self.clean_box(q + 1, self.math.cur_style)?;
            if self.memory.link(q + 3) != EMPTY && self.memory.subtype(q) != LIMITS {
                self.memory.set_width(x, self.memory.width(x) - delta);
            }
            let t0 = Scaled(
                half((self.memory.height(x) - self.memory.depth(x)).0)
                    - self
                        .fonts
                        .font_info[(22
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
            );
            self.memory.set_shift_amount(x, t0);
            self.memory.set_link(q + 1, Pointer(SUB_BOX));
            self.memory.set_info(q + 1, x.0);
        } else {
            delta = Scaled(0);
        };
        if self.memory.subtype(q) == LIMITS {
            x = self
                .clean_box(
                    q + 2,
                    CurStyle(
                        2 * (self.math.cur_style.0 / 4) + SCRIPT_STYLE.0
                            + self.math.cur_style.0 % 2,
                    ),
                )?;
            y = self.clean_box(q + 1, self.math.cur_style)?;
            z = self.clean_box(q + 3, CurStyle(2 * (self.math.cur_style.0 / 4) + 5))?;
            v = self.new_null_box()?;
            self.memory.set_type(v, VLIST_NODE);
            self.memory.set_width(v, self.memory.width(y));
            if self.memory.width(x) > self.memory.width(v) {
                self.memory.set_width(v, self.memory.width(x));
            }
            if self.memory.width(z) > self.memory.width(v) {
                self.memory.set_width(v, self.memory.width(z));
            }
            x = self.rebox(x, self.memory.width(v))?;
            y = self.rebox(y, self.memory.width(v))?;
            z = self.rebox(z, self.memory.width(v))?;
            let t1 = Scaled(half(delta.0));
            self.memory.set_shift_amount(x, t1);
            self.memory.set_shift_amount(z, -self.memory.shift_amount(x));
            self.memory.set_height(v, self.memory.height(y));
            self.memory.set_depth(v, self.memory.depth(y));
            if self.memory.link(q + 2) == EMPTY {
                self.memory.free_node(x, BOX_NODE_SIZE);
                self.memory.set_list_ptr(v, y);
            } else {
                shift_up = self.equivalents.big_op_spacing3(&self.fonts, &self.math)
                    - self.memory.depth(x);
                if shift_up < self.equivalents.big_op_spacing1(&self.fonts, &self.math) {
                    shift_up = self.equivalents.big_op_spacing1(&self.fonts, &self.math);
                }
                p = self.new_kern(shift_up)?;
                self.memory.set_link(p, y);
                self.memory.set_link(x, p);
                p = self
                    .new_kern(
                        self.equivalents.big_op_spacing5(&self.fonts, &self.math),
                    )?;
                self.memory.set_link(p, x);
                self.memory.set_list_ptr(v, p);
                self.memory
                    .set_height(
                        v,
                        self.memory.height(v)
                            + self.equivalents.big_op_spacing5(&self.fonts, &self.math)
                            + self.memory.height(x) + self.memory.depth(x) + shift_up,
                    );
            };
            if self.memory.link(q + 3) == EMPTY {
                self.memory.free_node(z, BOX_NODE_SIZE);
            } else {
                shift_down = self.equivalents.big_op_spacing4(&self.fonts, &self.math)
                    - self.memory.height(z);
                if shift_down < self.equivalents.big_op_spacing2(&self.fonts, &self.math)
                {
                    shift_down = self
                        .equivalents
                        .big_op_spacing2(&self.fonts, &self.math);
                }
                p = self.new_kern(shift_down)?;
                self.memory.set_link(y, p);
                self.memory.set_link(p, z);
                p = self
                    .new_kern(
                        self.equivalents.big_op_spacing5(&self.fonts, &self.math),
                    )?;
                self.memory.set_link(z, p);
                self.memory
                    .set_depth(
                        v,
                        self.memory.depth(v)
                            + self.equivalents.big_op_spacing5(&self.fonts, &self.math)
                            + self.memory.height(z) + self.memory.depth(z) + shift_down,
                    );
            };
            self.memory.set_new_hlist(q, v);
        }
        ret = delta;
        Ok(ret)
    }

    /// A ligature found in a math formula does not create a [`ligature_node`], because
    /// there is no question of hyphenation afterwards; the ligature will simply be
    /// stored in an ordinary `char_node`, after residing in an [`ord_noad`].
    ///
    /// The `math_type` is converted to [`math_text_char`] here if we would not want to
    /// apply an italic correction to the current character unless it belongs
    /// to a math font (i.e., a font with `space=0`).
    ///
    /// No boundary characters enter into these ligatures.
    ///
    /// §935
    ///
    /// [`ligature_node`]: crate::memory::nodes::LIGATURE_NODE
    /// [`math_text_char`]: crate::math::MATH_TEXT_CHAR
    /// [`ord_noad`]: crate::math::ORD_NOAD
    pub fn make_ord(&mut self, mut q: Pointer) -> Result<(), Exit> {
        let mut a: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        'l20_loop: loop {
            if self.memory.link(q + 3) == EMPTY {
                if self.memory.link(q + 2) == EMPTY {
                    if self.memory.link(q + 1) == MATH_CHAR {
                        p = self.memory.link(q);
                        if p != 0 {
                            if self.memory.type_(p) >= ORD_NOAD
                                && self.memory.type_(p) <= PUNCT_NOAD
                            {
                                if self.memory.link(p + 1) == MATH_CHAR {
                                    if self.memory.type_(p + 1) == self.memory.type_(q + 1) {
                                        self.memory.set_link(q + 1, Pointer(MATH_TEXT_CHAR));
                                        self.fetch(q + 1)?;
                                        if self.math.cur_i.b2 as i32 % 4 == LIG_TAG {
                                            a = self.fonts.lig_kern_base[self.math.cur_f.index()]
                                                + self.math.cur_i.b3 as i32;
                                            self.math.cur_c = self.memory.subtype(p + 1);
                                            self.math.cur_i = self.fonts.font_info[a as usize].qqqq();
                                            if self.math.cur_i.b0 as i32 > 128 {
                                                a = self.fonts.lig_kern_base[self.math.cur_f.index()]
                                                    + 256 * self.math.cur_i.b2 as i32
                                                    + self.math.cur_i.b3 as i32;
                                                self.math.cur_i = self.fonts.font_info[a as usize].qqqq();
                                            }
                                            loop {
                                                if self.math.cur_i.b1 as i32 == self.math.cur_c {
                                                    if self.math.cur_i.b0 as i32 <= 128 {
                                                        if self.math.cur_i.b2 as i32 >= 128 {
                                                            p = self
                                                                .new_kern(
                                                                    Scaled(
                                                                        self
                                                                            .fonts
                                                                            .font_info[(self.fonts.kern_base[self.math.cur_f.index()]
                                                                                + 256 * self.math.cur_i.b2 as i32
                                                                                + self.math.cur_i.b3 as i32) as usize]
                                                                            .int(),
                                                                    ),
                                                                )?;
                                                            self.memory.set_link(p, self.memory.link(q));
                                                            self.memory.set_link(q, p);
                                                            return Ok(());
                                                        } else {
                                                            if self.errors.interrupt != 0 {
                                                                self.pause_for_instructions()?;
                                                            }
                                                            match self.math.cur_i.b2 as i32 {
                                                                1 | 5 => {
                                                                    self.memory.set_subtype(q + 1, self.math.cur_i.b3 as i32);
                                                                }
                                                                2 | 6 => {
                                                                    self.memory.set_subtype(p + 1, self.math.cur_i.b3 as i32);
                                                                }
                                                                3 | 7 | 11 => {
                                                                    r = self.new_noad()?;
                                                                    self.memory.set_subtype(r + 1, self.math.cur_i.b3 as i32);
                                                                    self.memory.set_type(r + 1, self.memory.type_(q + 1));
                                                                    self.memory.set_link(q, r);
                                                                    self.memory.set_link(r, p);
                                                                    if (self.math.cur_i.b2 as i32) < 11 {
                                                                        self.memory.set_link(r + 1, Pointer(MATH_CHAR));
                                                                    } else {
                                                                        self.memory.set_link(r + 1, Pointer(MATH_TEXT_CHAR));
                                                                    };
                                                                }
                                                                _ => {
                                                                    self.memory.set_link(q, self.memory.link(p));
                                                                    self.memory.set_subtype(q + 1, self.math.cur_i.b3 as i32);
                                                                    self.memory.mem[(q + 3).index()] = self
                                                                        .memory
                                                                        .mem[(p + 3).index()];
                                                                    self.memory.mem[(q + 2).index()] = self
                                                                        .memory
                                                                        .mem[(p + 2).index()];
                                                                    self.memory.free_node(p, NOAD_SIZE);
                                                                }
                                                            };
                                                            if self.math.cur_i.b2 as i32 > 3 {
                                                                return Ok(());
                                                            }
                                                            self.memory.set_link(q + 1, Pointer(MATH_CHAR));
                                                            continue 'l20_loop;
                                                        };
                                                    }
                                                }
                                                if self.math.cur_i.b0 as i32 >= 128 {
                                                    return Ok(());
                                                }
                                                a = a + self.math.cur_i.b0 as i32 + 1;
                                                self.math.cur_i = self.fonts.font_info[a as usize].qqqq();
                                            };
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            break 'l20_loop;
        };
        Ok(())
    }

    /// The purpose of `make_scripts(q,delta)` is to attach the subscript and/or
    /// superscript of noad `q` to the list that starts at [`new_hlist(q)`],
    /// given that the subscript and superscript aren’t both empty. The superscript
    /// will appear to the right of the subscript by a given distance `delta`.
    ///
    /// We set `shift_down` and `shift_up` to the minimum amounts to shift the
    /// baseline of subscripts and superscripts based on the given nucleus.
    ///
    /// §939
    ///
    /// [`new_hlist(q)`]: crate::memory::Memory::new_hlist
    pub fn make_scripts(
        &mut self,
        mut q: Pointer,
        mut delta: Scaled,
    ) -> Result<(), Exit> {
        let mut p: Pointer = Pointer(0);
        let mut x: Pointer = Pointer(0);
        let mut y: Pointer = Pointer(0);
        let mut z: Pointer = Pointer(0);
        let mut shift_up: Scaled = Scaled(0);
        let mut shift_down: Scaled = Scaled(0);
        let mut clr: Scaled = Scaled(0);
        let mut t: i32 = 0;
        p = self.memory.new_hlist(q);
        if self.memory.is_char_node(p) {
            shift_up = Scaled(0);
            shift_down = Scaled(0);
        } else {
            z = self.hpack(p, Scaled(0), ADDITIONAL)?;
            if self.math.cur_style < SCRIPT_STYLE {
                t = SCRIPT_SIZE;
            } else {
                t = SCRIPT_SCRIPT_SIZE;
            };
            shift_up = self.memory.height(z)
                - Scaled(
                    self
                        .fonts
                        .font_info[(18
                            + self
                                .fonts
                                .param_base[self.equivalents.fam_fnt(2 + t).index()])
                            as usize]
                        .int(),
                );
            shift_down = self.memory.depth(z)
                + Scaled(
                    self
                        .fonts
                        .font_info[(19
                            + self
                                .fonts
                                .param_base[self.equivalents.fam_fnt(2 + t).index()])
                            as usize]
                        .int(),
                );
            self.memory.free_node(z, BOX_NODE_SIZE);
        };
        if self.memory.link(q + 2) == EMPTY {
            x = self.clean_box(q + 3, CurStyle(2 * (self.math.cur_style.0 / 4) + 5))?;
            self.memory
                .set_width(x, self.memory.width(x) + self.equivalents.script_space());
            if shift_down.0
                < self
                    .fonts
                    .font_info[(16
                        + self
                            .fonts
                            .param_base[self
                            .equivalents
                            .fam_fnt(2 + self.math.cur_size)
                            .index()]) as usize]
                    .int()
            {
                shift_down = Scaled(
                    self
                        .fonts
                        .font_info[(16
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                );
            }
            clr = self.memory.height(x)
                - Scaled(
                    (self
                        .fonts
                        .font_info[(5
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int() * 4)
                        .abs() / 5,
                );
            if shift_down < clr {
                shift_down = clr;
            }
            self.memory.set_shift_amount(x, shift_down);
        } else {
            x = self
                .clean_box(
                    q + 2,
                    CurStyle(
                        2 * (self.math.cur_style.0 / 4) + SCRIPT_STYLE.0
                            + self.math.cur_style.0 % 2,
                    ),
                )?;
            self.memory
                .set_width(x, self.memory.width(x) + self.equivalents.script_space());
            if odd(self.math.cur_style.0) {
                clr = Scaled(
                    self
                        .fonts
                        .font_info[(15
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                );
            } else if self.math.cur_style < TEXT_STYLE {
                clr = Scaled(
                    self
                        .fonts
                        .font_info[(13
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                );
            } else {
                clr = Scaled(
                    self
                        .fonts
                        .font_info[(14
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                );
            };
            if shift_up < clr {
                shift_up = clr;
            }
            clr = self.memory.depth(x)
                + Scaled(
                    (self
                        .fonts
                        .font_info[(5
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int())
                        .abs() / 4,
                );
            if shift_up < clr {
                shift_up = clr;
            }
            if self.memory.link(q + 3) == EMPTY {
                self.memory.set_shift_amount(x, -shift_up);
            } else {
                y = self
                    .clean_box(q + 3, CurStyle(2 * (self.math.cur_style.0 / 4) + 5))?;
                self.memory
                    .set_width(
                        y,
                        self.memory.width(y) + self.equivalents.script_space(),
                    );
                if shift_down.0
                    < self
                        .fonts
                        .font_info[(17
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int()
                {
                    shift_down = Scaled(
                        self
                            .fonts
                            .font_info[(17
                                + self
                                    .fonts
                                    .param_base[self
                                    .equivalents
                                    .fam_fnt(2 + self.math.cur_size)
                                    .index()]) as usize]
                            .int(),
                    );
                }
                clr = 4
                    * self.equivalents.default_rule_thickness(&self.fonts, &self.math)
                    - (shift_up - self.memory.depth(x)
                        - (self.memory.height(y) - shift_down));
                if clr > 0 {
                    shift_down += clr;
                    clr = Scaled(
                        (self
                            .fonts
                            .font_info[(5
                                + self
                                    .fonts
                                    .param_base[self
                                    .equivalents
                                    .fam_fnt(2 + self.math.cur_size)
                                    .index()]) as usize]
                            .int() * 4)
                            .abs() / 5,
                    ) - (shift_up - self.memory.depth(x));
                    if clr > 0 {
                        shift_up += clr;
                        shift_down -= clr;
                    }
                }
                self.memory.set_shift_amount(x, delta);
                p = self
                    .new_kern(
                        shift_up - self.memory.depth(x)
                            - (self.memory.height(y) - shift_down),
                    )?;
                self.memory.set_link(x, p);
                self.memory.set_link(p, y);
                x = self.vpackage(x, Scaled(0), ADDITIONAL, Scaled(1073741823))?;
                self.memory.set_shift_amount(x, shift_down);
            };
        };
        if self.memory.new_hlist(q) == 0 {
            self.memory.set_new_hlist(q, x);
        } else {
            p = self.memory.new_hlist(q);
            while self.memory.link(p) != 0 {
                p = self.memory.link(p);
            }
            self.memory.set_link(p, x);
        };
        Ok(())
    }

    /// The `make_left_right` function constructs a left or right delimiter of
    /// the required size and returns the value [`open_noad`] or [`close_noad`]. The
    /// [`right_noad`] and [`left_noad`] will both be based on the original `style`,
    /// so they will have consistent sizes.
    ///
    /// We use the fact that `right_noad-left_noad=close_noad-open_noad`.
    ///
    /// §945
    ///
    /// [`close_noad`]: crate::math::CLOSE_NOAD
    /// [`left_noad`]: crate::math::LEFT_NOAD
    /// [`open_noad`]: crate::math::OPEN_NOAD
    /// [`right_noad`]: crate::math::RIGHT_NOAD
    pub fn make_left_right(
        &mut self,
        mut q: Pointer,
        mut style: CurStyle,
        mut max_d: Scaled,
        mut max_h: Scaled,
    ) -> Result<Type, Exit> {
        let mut ret: Type = Type(0);
        let mut delta: Scaled = Scaled(0);
        let mut delta1: Scaled = Scaled(0);
        let mut delta2: Scaled = Scaled(0);
        self.math.cur_style = style;
        if self.math.cur_style < SCRIPT_STYLE {
            self.math.cur_size = TEXT_SIZE;
        } else {
            self.math.cur_size = 16 * ((self.math.cur_style.0 - TEXT_STYLE.0) / 2);
        };
        self.math.cur_mu = self
            .arith
            .x_over_n(
                Scaled(
                    self
                        .fonts
                        .font_info[(6
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                ),
                18,
            );
        delta2 = max_d
            + Scaled(
                self
                    .fonts
                    .font_info[(22
                        + self
                            .fonts
                            .param_base[self
                            .equivalents
                            .fam_fnt(2 + self.math.cur_size)
                            .index()]) as usize]
                    .int(),
            );
        delta1 = max_h + max_d - delta2;
        if delta2 > delta1 {
            delta1 = delta2;
        }
        delta = delta1 / 500 * self.equivalents.delimiter_factor();
        delta2 = delta1 + delta1 - self.equivalents.delimiter_shortfall();
        if delta < delta2 {
            delta = delta2;
        }
        let t0 = self.var_delimiter(q + 1, self.math.cur_size, delta)?;
        self.memory.set_new_hlist(q, t0);
        ret = Type(self.memory.type_(q).0 - 10);
        Ok(ret)
    }

    /// Here is the overall plan of `mlist_to_hlist`, and the list of its
    /// local variables.
    ///
    /// §909
    pub fn mlist_to_hlist(&mut self) -> Result<(), Exit> {
        let mut mlist: Pointer = Pointer(0);
        let mut penalties: bool = false;
        let mut style: CurStyle = CurStyle(0);
        let mut save_style: CurStyle = CurStyle(0);
        let mut q: Pointer = Pointer(0);
        let mut r: Pointer = Pointer(0);
        let mut r_type: Type = Type(0);
        let mut t: Type = Type(0);
        let mut p: Pointer = Pointer(0);
        let mut x: Pointer = Pointer(0);
        let mut y: Pointer = Pointer(0);
        let mut z: Pointer = Pointer(0);
        let mut pen: i32 = 0;
        let mut s: i32 = 0;
        let mut max_h: Scaled = Scaled(0);
        let mut max_d: Scaled = Scaled(0);
        let mut delta: Scaled = Scaled(0);
        mlist = self.math.cur_mlist;
        penalties = self.math.mlist_penalties;
        style = self.math.cur_style;
        q = mlist;
        r = Pointer(0);
        r_type = OP_NOAD;
        max_h = Scaled(0);
        max_d = Scaled(0);
        if self.math.cur_style < SCRIPT_STYLE {
            self.math.cur_size = TEXT_SIZE;
        } else {
            self.math.cur_size = 16 * ((self.math.cur_style.0 - TEXT_STYLE.0) / 2);
        };
        self.math.cur_mu = self
            .arith
            .x_over_n(
                Scaled(
                    self
                        .fonts
                        .font_info[(6
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                ),
                18,
            );
        while q != 0 {
            'l81: {
                'l80: {
                    'l82: {
                        'l21_loop: loop {
                            delta = Scaled(0);
                            match self.memory.type_(q) {
                                BIN_NOAD => {
                                    match r_type {
                                        BIN_NOAD
                                        | OP_NOAD
                                        | REL_NOAD
                                        | OPEN_NOAD
                                        | PUNCT_NOAD
                                        | LEFT_NOAD => {
                                            self.memory.set_type(q, ORD_NOAD);
                                            continue 'l21_loop;
                                        }
                                        _ => {}
                                    };
                                }
                                REL_NOAD | CLOSE_NOAD | PUNCT_NOAD | RIGHT_NOAD => {
                                    if r_type == BIN_NOAD {
                                        self.memory.set_type(r, ORD_NOAD);
                                    }
                                    if self.memory.type_(q) == RIGHT_NOAD {
                                        break 'l80;
                                    }
                                }
                                LEFT_NOAD => {
                                    break 'l80;
                                }
                                FRACTION_NOAD => {
                                    self.make_fraction(q)?;
                                    break 'l82;
                                }
                                OP_NOAD => {
                                    delta = self.make_op(q)?;
                                    if self.memory.subtype(q) == LIMITS {
                                        break 'l82;
                                    }
                                }
                                ORD_NOAD => {
                                    self.make_ord(q)?;
                                }
                                OPEN_NOAD | INNER_NOAD => {}
                                RADICAL_NOAD => {
                                    self.make_radical(q)?;
                                }
                                OVER_NOAD => {
                                    self.make_over(q)?;
                                }
                                UNDER_NOAD => {
                                    self.make_under(q)?;
                                }
                                ACCENT_NOAD => {
                                    self.make_math_accent(q)?;
                                }
                                VCENTER_NOAD => {
                                    self.make_vcenter(q)?;
                                }
                                STYLE_NODE => {
                                    self.math.cur_style = CurStyle(self.memory.subtype(q));
                                    if self.math.cur_style < SCRIPT_STYLE {
                                        self.math.cur_size = TEXT_SIZE;
                                    } else {
                                        self.math.cur_size = 16
                                            * ((self.math.cur_style.0 - TEXT_STYLE.0) / 2);
                                    };
                                    self.math.cur_mu = self
                                        .arith
                                        .x_over_n(
                                            Scaled(
                                                self
                                                    .fonts
                                                    .font_info[(6
                                                        + self
                                                            .fonts
                                                            .param_base[self
                                                            .equivalents
                                                            .fam_fnt(2 + self.math.cur_size)
                                                            .index()]) as usize]
                                                    .int(),
                                            ),
                                            18,
                                        );
                                    break 'l81;
                                }
                                CHOICE_NODE => {
                                    match self.math.cur_style.0 / 2 {
                                        0 => {
                                            p = self.memory.display_mlist(q);
                                            self.memory.set_display_mlist(q, Pointer(0));
                                        }
                                        1 => {
                                            p = self.memory.text_mlist(q);
                                            self.memory.set_text_mlist(q, Pointer(0));
                                        }
                                        2 => {
                                            p = self.memory.script_mlist(q);
                                            self.memory.set_script_mlist(q, Pointer(0));
                                        }
                                        3 => {
                                            p = self.memory.script_script_mlist(q);
                                            self.memory.set_script_script_mlist(q, Pointer(0));
                                        }
                                        _ => {}
                                    };
                                    self.memory.flush_node_list(self.memory.display_mlist(q))?;
                                    self.memory.flush_node_list(self.memory.text_mlist(q))?;
                                    self.memory.flush_node_list(self.memory.script_mlist(q))?;
                                    self.memory
                                        .flush_node_list(self.memory.script_script_mlist(q))?;
                                    self.memory.set_type(q, STYLE_NODE);
                                    self.memory.set_subtype(q, self.math.cur_style.0);
                                    self.memory.set_width(q, Scaled(0));
                                    self.memory.set_depth(q, Scaled(0));
                                    if p != 0 {
                                        z = self.memory.link(q);
                                        self.memory.set_link(q, p);
                                        while self.memory.link(p) != 0 {
                                            p = self.memory.link(p);
                                        }
                                        self.memory.set_link(p, z);
                                    }
                                    break 'l81;
                                }
                                INS_NODE
                                | MARK_NODE
                                | ADJUST_NODE
                                | WHATSIT_NODE
                                | PENALTY_NODE
                                | DISC_NODE => {
                                    break 'l81;
                                }
                                RULE_NODE => {
                                    if self.memory.height(q) > max_h {
                                        max_h = self.memory.height(q);
                                    }
                                    if self.memory.depth(q) > max_d {
                                        max_d = self.memory.depth(q);
                                    }
                                    break 'l81;
                                }
                                GLUE_NODE => {
                                    if self.memory.subtype(q) == MU_GLUE {
                                        x = self.memory.llink(q);
                                        y = self.math_glue(x, self.math.cur_mu)?;
                                        self.memory.delete_glue_ref(x);
                                        self.memory.set_llink(q, y);
                                        self.memory.set_subtype(q, NORMAL);
                                    } else if self.math.cur_size != TEXT_SIZE
                                        && self.memory.subtype(q) == COND_MATH_GLUE
                                    {
                                        p = self.memory.link(q);
                                        if p != 0 {
                                            if self.memory.type_(p) == GLUE_NODE
                                                || self.memory.type_(p) == KERN_NODE
                                            {
                                                self.memory.set_link(q, self.memory.link(p));
                                                self.memory.set_link(p, Pointer(0));
                                                self.memory.flush_node_list(p)?;
                                            }
                                        }
                                    }
                                    break 'l81;
                                }
                                KERN_NODE => {
                                    self.arith.math_kern(q, self.math.cur_mu, &mut self.memory);
                                    break 'l81;
                                }
                                _ => {
                                    return Err(Exit::Confusion(StrNumber(1288)));
                                }
                            };
                            match self.memory.link(q + 1) {
                                Pointer(MATH_CHAR) | Pointer(MATH_TEXT_CHAR) => {
                                    self.fetch(q + 1)?;
                                    if self.math.cur_i.b0 as i32 > MIN_QUARTERWORD {
                                        delta = Scaled(
                                            self
                                                .fonts
                                                .font_info[(self.fonts.italic_base[self.math.cur_f.index()]
                                                    + self.math.cur_i.b2 as i32 / 4) as usize]
                                                .int(),
                                        );
                                        p = self.new_character(self.math.cur_f, self.math.cur_c)?;
                                        if self.memory.link(q + 1) == MATH_TEXT_CHAR
                                            && self
                                                .fonts
                                                .font_info[(SPACE_CODE
                                                    + self.fonts.param_base[self.math.cur_f.index()]) as usize]
                                                .int() != 0
                                        {
                                            delta = Scaled(0);
                                        }
                                        if self.memory.link(q + 3) == EMPTY && delta != 0 {
                                            let t0 = self.new_kern(delta)?;
                                            self.memory.set_link(p, t0);
                                            delta = Scaled(0);
                                        }
                                    } else {
                                        p = Pointer(0);
                                    };
                                }
                                Pointer(EMPTY) => {
                                    p = Pointer(0);
                                }
                                Pointer(SUB_BOX) => {
                                    p = Pointer(self.memory.info(q + 1));
                                }
                                Pointer(SUB_MLIST) => {
                                    self.math.cur_mlist = Pointer(self.memory.info(q + 1));
                                    save_style = self.math.cur_style;
                                    self.math.mlist_penalties = false;
                                    self.mlist_to_hlist()?;
                                    self.math.cur_style = save_style;
                                    if self.math.cur_style < SCRIPT_STYLE {
                                        self.math.cur_size = TEXT_SIZE;
                                    } else {
                                        self.math.cur_size = 16
                                            * ((self.math.cur_style.0 - TEXT_STYLE.0) / 2);
                                    };
                                    self.math.cur_mu = self
                                        .arith
                                        .x_over_n(
                                            Scaled(
                                                self
                                                    .fonts
                                                    .font_info[(6
                                                        + self
                                                            .fonts
                                                            .param_base[self
                                                            .equivalents
                                                            .fam_fnt(2 + self.math.cur_size)
                                                            .index()]) as usize]
                                                    .int(),
                                            ),
                                            18,
                                        );
                                    p = self
                                        .hpack(
                                            self.memory.link(Pointer(4999996)),
                                            Scaled(0),
                                            ADDITIONAL,
                                        )?;
                                }
                                _ => {
                                    return Err(Exit::Confusion(StrNumber(1289)));
                                }
                            };
                            self.memory.set_new_hlist(q, p);
                            if self.memory.link(q + 3) == EMPTY
                                && self.memory.link(q + 2) == EMPTY
                            {
                                break 'l82;
                            }
                            self.make_scripts(q, delta)?;
                            break 'l21_loop;
                        };
                    };
                    z = self.hpack(self.memory.new_hlist(q), Scaled(0), ADDITIONAL)?;
                    if self.memory.height(z) > max_h {
                        max_h = self.memory.height(z);
                    }
                    if self.memory.depth(z) > max_d {
                        max_d = self.memory.depth(z);
                    }
                    self.memory.free_node(z, BOX_NODE_SIZE);
                };
                r = q;
                r_type = self.memory.type_(r);
                if r_type == RIGHT_NOAD {
                    r_type = LEFT_NOAD;
                    self.math.cur_style = style;
                    if self.math.cur_style < SCRIPT_STYLE {
                        self.math.cur_size = TEXT_SIZE;
                    } else {
                        self.math.cur_size = 16
                            * ((self.math.cur_style.0 - TEXT_STYLE.0) / 2);
                    };
                    self.math.cur_mu = self
                        .arith
                        .x_over_n(
                            Scaled(
                                self
                                    .fonts
                                    .font_info[(6
                                        + self
                                            .fonts
                                            .param_base[self
                                            .equivalents
                                            .fam_fnt(2 + self.math.cur_size)
                                            .index()]) as usize]
                                    .int(),
                            ),
                            18,
                        );
                }
            };
            q = self.memory.link(q);
        }
        if r_type == BIN_NOAD {
            self.memory.set_type(r, ORD_NOAD);
        }
        p = Pointer(4999996);
        self.memory.set_link(p, Pointer(0));
        q = mlist;
        r_type = Type(0);
        self.math.cur_style = style;
        if self.math.cur_style < SCRIPT_STYLE {
            self.math.cur_size = TEXT_SIZE;
        } else {
            self.math.cur_size = 16 * ((self.math.cur_style.0 - TEXT_STYLE.0) / 2);
        };
        self.math.cur_mu = self
            .arith
            .x_over_n(
                Scaled(
                    self
                        .fonts
                        .font_info[(6
                            + self
                                .fonts
                                .param_base[self
                                .equivalents
                                .fam_fnt(2 + self.math.cur_size)
                                .index()]) as usize]
                        .int(),
                ),
                18,
            );
        while q != 0 {
            'l30: {
                'l83: {
                    t = ORD_NOAD;
                    s = NOAD_SIZE;
                    pen = INF_PENALTY;
                    match self.memory.type_(q) {
                        OP_NOAD | OPEN_NOAD | CLOSE_NOAD | PUNCT_NOAD | INNER_NOAD => {
                            t = self.memory.type_(q);
                        }
                        BIN_NOAD => {
                            t = BIN_NOAD;
                            pen = self.equivalents.bin_op_penalty();
                        }
                        REL_NOAD => {
                            t = REL_NOAD;
                            pen = self.equivalents.rel_penalty();
                        }
                        ORD_NOAD | VCENTER_NOAD | OVER_NOAD | UNDER_NOAD => {}
                        RADICAL_NOAD => {
                            s = RADICAL_NOAD_SIZE;
                        }
                        ACCENT_NOAD => {
                            s = ACCENT_NOAD_SIZE;
                        }
                        FRACTION_NOAD => {
                            s = FRACTION_NOAD_SIZE;
                        }
                        LEFT_NOAD | RIGHT_NOAD => {
                            t = self.make_left_right(q, style, max_d, max_h)?;
                        }
                        STYLE_NODE => {
                            self.math.cur_style = CurStyle(self.memory.subtype(q));
                            s = STYLE_NODE_SIZE;
                            if self.math.cur_style < SCRIPT_STYLE {
                                self.math.cur_size = TEXT_SIZE;
                            } else {
                                self.math.cur_size = 16
                                    * ((self.math.cur_style.0 - TEXT_STYLE.0) / 2);
                            };
                            self.math.cur_mu = self
                                .arith
                                .x_over_n(
                                    Scaled(
                                        self
                                            .fonts
                                            .font_info[(6
                                                + self
                                                    .fonts
                                                    .param_base[self
                                                    .equivalents
                                                    .fam_fnt(2 + self.math.cur_size)
                                                    .index()]) as usize]
                                            .int(),
                                    ),
                                    18,
                                );
                            break 'l83;
                        }
                        WHATSIT_NODE
                        | PENALTY_NODE
                        | RULE_NODE
                        | DISC_NODE
                        | ADJUST_NODE
                        | INS_NODE
                        | MARK_NODE
                        | GLUE_NODE
                        | KERN_NODE => {
                            self.memory.set_link(p, q);
                            p = q;
                            q = self.memory.link(q);
                            self.memory.set_link(p, Pointer(0));
                            break 'l30;
                        }
                        _ => {
                            return Err(Exit::Confusion(StrNumber(1290)));
                        }
                    };
                    if r_type > 0 {
                        match self
                            .strings
                            .str_pool[(r_type.0 * 8 + t.0 + self.math.magic_offset)
                            as usize] as i32
                        {
                            48 => {
                                x = Pointer(0);
                            }
                            49 => {
                                if self.math.cur_style < SCRIPT_STYLE {
                                    x = Pointer(THIN_MU_SKIP_CODE);
                                } else {
                                    x = Pointer(0);
                                };
                            }
                            50 => {
                                x = Pointer(THIN_MU_SKIP_CODE);
                            }
                            51 => {
                                if self.math.cur_style < SCRIPT_STYLE {
                                    x = Pointer(MED_MU_SKIP_CODE);
                                } else {
                                    x = Pointer(0);
                                };
                            }
                            52 => {
                                if self.math.cur_style < SCRIPT_STYLE {
                                    x = Pointer(THICK_MU_SKIP_CODE);
                                } else {
                                    x = Pointer(0);
                                };
                            }
                            _ => {
                                return Err(Exit::Confusion(StrNumber(1292)));
                            }
                        };
                        if x != 0 {
                            y = self
                                .math_glue(
                                    Pointer(self.equivalents.glue_par(x.0)),
                                    self.math.cur_mu,
                                )?;
                            z = self.new_glue(y)?;
                            self.memory.set_glue_ref_count(y, Pointer(0));
                            self.memory.set_link(p, z);
                            p = z;
                            self.memory.set_subtype(z, (x + 1).0);
                        }
                    }
                    if self.memory.new_hlist(q) != 0 {
                        self.memory.set_link(p, self.memory.new_hlist(q));
                        loop {
                            p = self.memory.link(p);
                            if self.memory.link(p) == 0 {
                                break;
                            }
                        };
                    }
                    if penalties {
                        if self.memory.link(q) != 0 {
                            if pen < INF_PENALTY {
                                r_type = self.memory.type_(self.memory.link(q));
                                if r_type != PENALTY_NODE {
                                    if r_type != REL_NOAD {
                                        z = self.new_penalty(pen)?;
                                        self.memory.set_link(p, z);
                                        p = z;
                                    }
                                }
                            }
                        }
                    }
                    if self.memory.type_(q) == RIGHT_NOAD {
                        t = OPEN_NOAD;
                    }
                    r_type = t;
                };
                r = q;
                q = self.memory.link(q);
                self.memory.free_node(r, s);
            };
        }
        Ok(())
    }
}
