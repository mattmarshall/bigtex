//! The nodes of formulas.
//!
//! Methods of [`Tex`]:
//!
//! - [`print_fam_and_char`](crate::Tex::print_fam_and_char): Prints family and character.
//! - [`print_delimiter`](crate::Tex::print_delimiter): Prints a delimiter as 24-bit hex value.
//! - [`print_subsidiary_data`](crate::Tex::print_subsidiary_data): Display a noad field.
//! - [`new_noad`](crate::Tex::new_noad): The `new_noad` function creates an `ord_noad` that is completely null.
//! - [`new_style`](crate::Tex::new_style): Create a style node.
//! - [`new_choice`](crate::Tex::new_choice): Create a choice node.
//! - [`show_info`](crate::Tex::show_info): The reader will kindly forgive this.
//!
//! # Data structures for math mode
//!
//! Part 34 of the book, §863 to §881.
//!
//! ## §863
//!
//! When TeX reads a formula that is enclosed between `$`’s, it constructs an
//! *mlist*, which is essentially a tree structure representing that
//! formula.  An mlist is a linear sequence of items, but we can regard it as
//! a tree structure because mlists can appear within mlists. For example, many
//! of the entries can be subscripted or superscripted, and such “scripts”
//! are mlists in their own right.
//!
//! An entire formula is parsed into such a tree before any of the actual
//! typesetting is done, because the current style of type is usually not
//! known until the formula has been fully scanned. For example, when the
//! formula ‘`$a+b \over c+d$`’ is being read, there is no way to tell
//! that ‘`a+b`’ will be in script size until ‘`\over`’ has appeared.
//!
//! During the scanning process, each element of the mlist being built is
//! classified as a relation, a binary operator, an open parenthesis, etc.,
//! or as a construct like ‘`\sqrt`’ that must be built up. This classification
//! appears in the mlist data structure.
//!
//! After a formula has been fully scanned, the mlist is converted to an hlist
//! so that it can be incorporated into the surrounding text. This conversion is
//! controlled by a recursive procedure that decides all of the appropriate
//! styles by a “top-down” process starting at the outermost level and working
//! in towards the subformulas. The formula is ultimately pasted together using
//! combinations of horizontal and vertical boxes, with glue and penalty nodes
//! inserted as necessary.
//!
//! An mlist is represented internally as a linked list consisting chiefly
//! of “noads” (pronounced “no-adds”), to distinguish them from the somewhat
//! similar “nodes” in hlists and vlists. Certain kinds of ordinary nodes are
//! allowed to appear in mlists together with the noads; TeX tells the difference
//! by means of the [`type`] field, since a noad’s [`type`] is always greater than
//! that of a node. An mlist does not contain character nodes, hlist nodes, vlist
//! nodes, math nodes, ligature nodes,
//! or unset nodes; in particular, each mlist item appears in the
//! variable-size part of [`mem`], so the [`type`] field is always present.
//!
//! ## §864
//!
//! Each noad is four or more words long. The first word contains the [`type`]
//! and [`subtype`] and [`link`] fields that are already so familiar to us; the
//! second, third, and fourth words are called the noad’s `nucleus`, `subscr`,
//! and `supscr` fields.
//!
//! Consider, for example, the simple formula ‘`$x^2$`’, which would be
//! parsed into an mlist containing a single element called an [`ord_noad`].
//! The `nucleus` of this noad is a representation of ‘`x`’, the `subscr` is
//! empty, and the `supscr` is a representation of ‘`2`’.
//!
//! The `nucleus`, `subscr`, and `supscr` fields are further broken into
//! subfields. If `p` points to a noad, and if `q` is one of its principal
//! fields (e.g., `q=subscr(p)`), there are several possibilities for the
//! subfields, depending on the `math_type` of `q`.
//!
//! - `math_type(q)=math_char` means that `fam(q)` refers to one of
//! the sixteen font families, and `character(q)` is the number of a character
//! within a font of that family, as in a character node.
//!
//! - `math_type(q)=math_text_char` is similar, but the character is
//! unsubscripted and unsuperscripted and it is followed immediately by another
//! character from the same font. (This `math_type` setting appears only
//! briefly during the processing; it is used to suppress unwanted italic
//! corrections.)
//!
//! - `math_type(q)=empty` indicates a field with no value (the
//! corresponding attribute of noad `p` is not present).
//!
//! - `math_type(q)=sub_box` means that [`info(q)`] points to a box
//! node (either an [`hlist_node`] or a [`vlist_node`]) that should be used as the
//! value of the field.  The [`shift_amount`] in the subsidiary box node is the
//! amount by which that box will be shifted downward.
//!
//! - `math_type(q)=sub_mlist` means that [`info(q)`] points to
//! an mlist; the mlist must be converted to an hlist in order to obtain
//! the value of this field.
//!
//! In the latter case, we might have `info(q)=null`. This
//! is not the same as `math_type(q)=empty`; for example, ‘`$P_{}$`’
//! and ‘`$P$`’ produce different results (the former will not have the
//! “italic correction” added to the width of `P`, but the “script skip”
//! will be added).
//!
//! The definitions of subfields given here are evidently wasteful of space,
//! since a halfword is being used for the `math_type` although only three
//! bits would be needed. However, there are hardly ever many noads present at
//! once, since they are soon converted to nodes that take up even more space,
//! so we can afford to represent them in whatever way simplifies the
//! programming.
//!
//! ## §865
//!
//! Each portion of a formula is classified as Ord, Op, Bin, Rel, Open,
//! Close, Punct, or Inner, for purposes of spacing and line breaking. An
//! [`ord_noad`], [`op_noad`], [`bin_noad`], [`rel_noad`], [`open_noad`], [`close_noad`],
//! [`punct_noad`], or [`inner_noad`] is used to represent portions of the various
//! types. For example, an ‘`=`’ sign in a formula leads to the creation of a
//! [`rel_noad`] whose `nucleus` field is a representation of an equals sign
//! (usually `fam=0`, `character=0o75`).  A formula preceded by `\mathrel`
//! also results in a [`rel_noad`].  When a [`rel_noad`] is followed by an
//! [`op_noad`], say, and possibly separated by one or more ordinary nodes (not
//! noads), TeX will insert a penalty node (with the current [`rel_penalty`])
//! just after the formula that corresponds to the [`rel_noad`], unless there
//! already was a penalty immediately following; and a “thick space” will be
//! inserted just before the formula that corresponds to the [`op_noad`].
//!
//! A noad of type [`ord_noad`], [`op_noad`], …, [`inner_noad`] usually
//! has a `subtype=normal`. The only exception is that an [`op_noad`] might
//! have `subtype=limits` or [`no_limits`], if the normal positioning of
//! limits has been overridden for this operator.
//!
//! ## §866
//!
//! A [`radical_noad`] is five words long; the fifth word is the `left_delimiter`
//! field, which usually represents a square root sign.
//!
//! A [`fraction_noad`] is six words long; it has a `right_delimiter` field
//! as well as a `left_delimiter`.
//!
//! Delimiter fields are of type `four_quarters`, and they have four subfields
//! called [`small_fam`], [`small_char`], [`large_fam`], [`large_char`]. These subfields
//! represent variable-size delimiters by giving the “small” and “large”
//! starting characters, as explained in Chapter 17 of *The TeXbook*.
//!
//! A [`fraction_noad`] is actually quite different from all other noads. Not
//! only does it have six words, it has `thickness`, `denominator`, and
//! `numerator` fields instead of `nucleus`, `subscr`, and `supscr`. The
//! `thickness` is a scaled value that tells how thick to make a fraction
//! rule; however, the special value `default_code` is used to stand for the
//! [`default_rule_thickness`] of the current size. The `numerator` and
//! `denominator` point to mlists that define a fraction; we always have
//!
//! ~~~text
//! math_type(numerator)=math_type(denominator)=sub_mlist.
//! ~~~
//!
//! The
//! `left_delimiter` and `right_delimiter` fields specify delimiters that will
//! be placed at the left and right of the fraction. In this way, a
//! [`fraction_noad`] is able to represent all of TeX’s operators `\over`,
//! `\atop`, `\above`, `\overwithdelims`, `\atopwithdelims`, and
//! `\abovewithdelims`.
//!
//! ## §867
//!
//! The global variable [`empty_field`] is set up for initialization of empty
//! fields in new noads. Similarly, [`null_delimiter`] is for the initialization
//! of delimiter fields.
//!
//! ## §870
//!
//! A few more kinds of noads will complete the set: An [`under_noad`] has its
//! nucleus underlined; an [`over_noad`] has it overlined. An [`accent_noad`] places
//! an accent over its nucleus; the accent character appears as
//! `fam(accent_chr(p))` and `character(accent_chr(p))`. A [`vcenter_noad`]
//! centers its nucleus vertically with respect to the axis of the formula;
//! in such noads we always have `math_type(nucleus(p))=sub_box`.
//!
//! And finally, we have [`left_noad`] and [`right_noad`] types, to implement
//! TeX’s `\left` and `\right` as well as e-TeX’s `\middle`.
//! The `nucleus` of such noads is
//! replaced by a `delimiter` field; thus, for example, ‘`\left(`’ produces
//! a [`left_noad`] such that `delimiter(p)` holds the family and character
//! codes for all left parentheses. A [`left_noad`] never appears in an mlist
//! except as the first element, and a [`right_noad`] never appears in an mlist
//! except as the last element; furthermore, we either have both a [`left_noad`]
//! and a [`right_noad`], or neither one is present. The `subscr` and `supscr`
//! fields are always [`empty`] in a [`left_noad`] and a [`right_noad`].
//!
//! ## §873
//!
//! Let’s consider now the previously unwritten part of [`show_node_list`]
//! that displays the things that can only be present in mlists; this
//! program illustrates how to access the data structures just defined.
//!
//! In the context of the following program, `p` points to a node or noad that
//! should be displayed, and the current string contains the “recursion history”
//! that leads to this point. The recursion history consists of a dot for each
//! outer level in which `p` is subsidiary to some node, or in which `p` is
//! subsidiary to the `nucleus` field of some noad; the dot is replaced by
//! ‘`_`’ or ‘`^`’ or ‘`/`’ or ‘`\`’ if `p` is descended from the `subscr`
//! or `supscr` or `denominator` or `numerator` fields of noads. For example,
//! the current string would be ‘`.^._/`’ if `p` points to the [`ord_noad`] for
//! `x` in the (ridiculous) formula
//! ‘`$\sqrt{a^{\mathinner{b_{c\over x+y}}}}$`’.
//!
//! ## §881
//!
//! That which can be displayed can also be destroyed.
//!
//! [`accent_noad`]: crate::math::ACCENT_NOAD
//! [`bin_noad`]: crate::math::BIN_NOAD
//! [`close_noad`]: crate::math::CLOSE_NOAD
//! [`default_rule_thickness`]: crate::equivalents::Equivalents::default_rule_thickness
//! [`empty`]: crate::config::EMPTY
//! [`empty_field`]: field@crate::math::typeset::MathStyle::empty_field
//! [`fraction_noad`]: crate::math::FRACTION_NOAD
//! [`hlist_node`]: crate::memory::nodes::HLIST_NODE
//! [`info(q)`]: crate::memory::Memory::info
//! [`inner_noad`]: crate::math::INNER_NOAD
//! [`large_char`]: crate::memory::Memory::large_char
//! [`large_fam`]: crate::memory::Memory::large_fam
//! [`left_noad`]: crate::math::LEFT_NOAD
//! [`link`]: crate::memory::Memory::link
//! [`mem`]: field@crate::memory::Memory::mem
//! [`no_limits`]: crate::math::NO_LIMITS
//! [`null_delimiter`]: field@crate::math::typeset::MathStyle::null_delimiter
//! [`op_noad`]: crate::math::OP_NOAD
//! [`open_noad`]: crate::math::OPEN_NOAD
//! [`ord_noad`]: crate::math::ORD_NOAD
//! [`over_noad`]: crate::math::OVER_NOAD
//! [`punct_noad`]: crate::math::PUNCT_NOAD
//! [`radical_noad`]: crate::math::RADICAL_NOAD
//! [`rel_noad`]: crate::math::REL_NOAD
//! [`rel_penalty`]: crate::equivalents::Equivalents::rel_penalty
//! [`right_noad`]: crate::math::RIGHT_NOAD
//! [`shift_amount`]: crate::memory::Memory::shift_amount
//! [`show_node_list`]: crate::Tex::show_node_list
//! [`small_char`]: crate::memory::Memory::small_char
//! [`small_fam`]: crate::memory::Memory::small_fam
//! [`subtype`]: crate::memory::Memory::subtype
//! [`type`]: crate::memory::Memory::type_
//! [`under_noad`]: crate::math::UNDER_NOAD
//! [`vcenter_noad`]: crate::math::VCENTER_NOAD
//! [`vlist_node`]: crate::memory::nodes::VLIST_NODE

use crate::Tex;
use crate::config::EMPTY;
use crate::strings::{StrNumber, StringPool};
use crate::arith::Scaled;
use crate::print::Printer;
use crate::errors::Exit;
use crate::memory::{Memory, Pointer};
use crate::memory::nodes::{NORMAL, Type};
use crate::equivalents::Equivalents;
use crate::math::typeset::CurStyle;

pub mod build;
pub mod params;
pub mod typeset;

/// [`type`] of a noad for accented subformulas.
///
/// §870
///
/// [`type`]: crate::memory::Memory::type_
pub const ACCENT_NOAD: Type = Type(28);

/// Number of [`mem`] words in an accent noad.
///
/// §870
///
/// [`mem`]: field@crate::memory::Memory::mem
pub const ACCENT_NOAD_SIZE: i32 = 5;

/// [`type`] of a noad classified Bin.
///
/// §865
///
/// [`type`]: crate::memory::Memory::type_
pub const BIN_NOAD: Type = Type(18);

/// [`type`] of a choice node.
///
/// §872
///
/// [`type`]: crate::memory::Memory::type_
pub const CHOICE_NODE: Type = Type(15);

/// [`type`] of a noad classified Close.
///
/// §865
///
/// [`type`]: crate::memory::Memory::type_
pub const CLOSE_NOAD: Type = Type(21);

/// Add this to an uncramped style if you want to cramp it.
///
/// §871
pub const CRAMPED: i32 = 1;

/// [`subtype`] for `\displaystyle`.
///
/// §871
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const DISPLAY_STYLE: i32 = 0;

/// [`type`] of a noad for generalized fractions.
///
/// §866
///
/// [`type`]: crate::memory::Memory::type_
pub const FRACTION_NOAD: Type = Type(25);

/// Number of [`mem`] words in a fraction noad.
///
/// §866
///
/// [`mem`]: field@crate::memory::Memory::mem
pub const FRACTION_NOAD_SIZE: i32 = 6;

/// [`type`] of a noad classified Inner.
///
/// §865
///
/// [`type`]: crate::memory::Memory::type_
pub const INNER_NOAD: Type = Type(23);

/// [`type`] of a noad for `\left`.
///
/// §870
///
/// [`type`]: crate::memory::Memory::type_
pub const LEFT_NOAD: Type = Type(30);

/// [`subtype`] of [`op_noad`] whose scripts are to be above, below.
///
/// §865
///
/// [`op_noad`]: crate::math::OP_NOAD
/// [`subtype`]: crate::memory::Memory::subtype
pub const LIMITS: i32 = 1;

/// `math_type` when the attribute is simple.
///
/// §864
pub const MATH_CHAR: i32 = 1;

/// `math_type` when italic correction is dubious.
///
/// §864
pub const MATH_TEXT_CHAR: i32 = 4;

/// Number of words in a normal noad.
///
/// §864
pub const NOAD_SIZE: i32 = 4;

/// [`subtype`] of [`op_noad`] whose scripts are to be normal.
///
/// §865
///
/// [`op_noad`]: crate::math::OP_NOAD
/// [`subtype`]: crate::memory::Memory::subtype
pub const NO_LIMITS: i32 = 2;

/// [`type`] of a noad classified Open.
///
/// §865
///
/// [`type`]: crate::memory::Memory::type_
pub const OPEN_NOAD: Type = Type(20);

/// [`type`] of a noad classified Op.
///
/// §865
///
/// [`type`]: crate::memory::Memory::type_
pub const OP_NOAD: Type = Type(17);

/// [`type`] of a noad classified Ord.
///
/// §865
///
/// [`type`]: crate::memory::Memory::type_
pub const ORD_NOAD: Type = Type(16);

/// [`type`] of a noad for overlining.
///
/// §870
///
/// [`type`]: crate::memory::Memory::type_
pub const OVER_NOAD: Type = Type(27);

/// [`type`] of a noad classified Punct.
///
/// §865
///
/// [`type`]: crate::memory::Memory::type_
pub const PUNCT_NOAD: Type = Type(22);

/// [`type`] of a noad for square roots.
///
/// §866
///
/// [`type`]: crate::memory::Memory::type_
pub const RADICAL_NOAD: Type = Type(24);

/// Number of [`mem`] words in a radical noad.
///
/// §866
///
/// [`mem`]: field@crate::memory::Memory::mem
pub const RADICAL_NOAD_SIZE: i32 = 5;

/// [`type`] of a noad classified Rel.
///
/// §865
///
/// [`type`]: crate::memory::Memory::type_
pub const REL_NOAD: Type = Type(19);

/// [`type`] of a noad for `\right`.
///
/// §870
///
/// [`type`]: crate::memory::Memory::type_
pub const RIGHT_NOAD: Type = Type(31);

/// [`subtype`] for `\scriptscriptstyle`.
///
/// §871
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const SCRIPT_SCRIPT_STYLE: i32 = 6;

/// [`subtype`] for `\scriptstyle`.
///
/// §871
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const SCRIPT_STYLE: CurStyle = CurStyle(4);

/// [`type`] of a style node.
///
/// §871
///
/// [`type`]: crate::memory::Memory::type_
pub const STYLE_NODE: Type = Type(14);

/// Number of words in a style node.
///
/// §871
pub const STYLE_NODE_SIZE: i32 = 3;

/// `math_type` when the attribute is a box.
///
/// §864
pub const SUB_BOX: i32 = 2;

/// `math_type` when the attribute is a formula.
///
/// §864
pub const SUB_MLIST: i32 = 3;

/// [`subtype`] for `\textstyle`.
///
/// §871
///
/// [`subtype`]: crate::memory::Memory::subtype
pub const TEXT_STYLE: CurStyle = CurStyle(2);

/// [`type`] of a noad for underlining.
///
/// §870
///
/// [`type`]: crate::memory::Memory::type_
pub const UNDER_NOAD: Type = Type(26);

/// [`type`] of a noad for `\vcenter`.
///
/// §870
///
/// [`type`]: crate::memory::Memory::type_
pub const VCENTER_NOAD: Type = Type(29);

impl Equivalents {
    /// §877
    pub fn print_style(
        &mut self,
        mut c: i32,
        printer: &mut Printer,
        strings: &mut StringPool,
    ) {
        match c / 2 {
            0 => {
                printer.print_esc(StrNumber(1259), self, strings);
            }
            1 => {
                printer.print_esc(StrNumber(1260), self, strings);
            }
            2 => {
                printer.print_esc(StrNumber(1261), self, strings);
            }
            3 => {
                printer.print_esc(StrNumber(1262), self, strings);
            }
            _ => {
                printer.print(1263, self, strings);
            }
        };
    }
}

impl Memory {
    /// `fam` for “small” delimiter.
    ///
    /// §866
    pub fn small_fam(&self, p: Pointer) -> i32 {
        self.mem[p.index()].qqqq_b0()
    }

    /// `fam` for “small” delimiter.
    ///
    /// §866
    pub fn set_small_fam(&mut self, p: Pointer, v: i32) {
        self.mem[p.index()].set_qqqq_b0(v);
    }

    /// `character` for “small” delimiter.
    ///
    /// §866
    pub fn small_char(&self, p: Pointer) -> i32 {
        self.mem[p.index()].qqqq_b1()
    }

    /// `character` for “small” delimiter.
    ///
    /// §866
    pub fn set_small_char(&mut self, p: Pointer, v: i32) {
        self.mem[p.index()].set_qqqq_b1(v);
    }

    /// `fam` for “large” delimiter.
    ///
    /// §866
    pub fn large_fam(&self, p: Pointer) -> i32 {
        self.mem[p.index()].qqqq_b2()
    }

    /// `fam` for “large” delimiter.
    ///
    /// §866
    pub fn set_large_fam(&mut self, p: Pointer, v: i32) {
        self.mem[p.index()].set_qqqq_b2(v);
    }

    /// `character` for “large” delimiter.
    ///
    /// §866
    pub fn large_char(&self, p: Pointer) -> i32 {
        self.mem[p.index()].qqqq_b3()
    }

    /// `character` for “large” delimiter.
    ///
    /// §866
    pub fn set_large_char(&mut self, p: Pointer, v: i32) {
        self.mem[p.index()].set_qqqq_b3(v);
    }

    /// Mlist to be used in display style.
    ///
    /// §872
    pub fn display_mlist(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 1))
    }

    /// Mlist to be used in display style.
    ///
    /// §872
    pub fn set_display_mlist(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 1, v.0);
    }

    /// Mlist to be used in text style.
    ///
    /// §872
    pub fn text_mlist(&self, p: Pointer) -> Pointer {
        self.link(p + 1)
    }

    /// Mlist to be used in text style.
    ///
    /// §872
    pub fn set_text_mlist(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 1, v);
    }

    /// Mlist to be used in script style.
    ///
    /// §872
    pub fn script_mlist(&self, p: Pointer) -> Pointer {
        Pointer(self.info(p + 2))
    }

    /// Mlist to be used in script style.
    ///
    /// §872
    pub fn set_script_mlist(&mut self, p: Pointer, v: Pointer) {
        self.set_info(p + 2, v.0);
    }

    /// Mlist to be used in scriptscript style.
    ///
    /// §872
    pub fn script_script_mlist(&self, p: Pointer) -> Pointer {
        self.link(p + 2)
    }

    /// Mlist to be used in scriptscript style.
    ///
    /// §872
    pub fn set_script_script_mlist(&mut self, p: Pointer, v: Pointer) {
        self.set_link(p + 2, v);
    }
}

/// # The nodes of formulas
///
/// See [`math`](crate::math).
impl Tex {
    /// Prints family and character.
    ///
    /// Here are some simple routines used in the display of noads.
    ///
    /// §874
    pub fn print_fam_and_char(&mut self, mut p: Pointer) {
        self.printer.print_esc(StrNumber(479), &mut self.equivalents, &mut self.strings);
        self.printer
            .print_int(self.memory.type_(p).0, &mut self.equivalents, &mut self.strings);
        self.printer.print_char(32, &mut self.equivalents, &mut self.strings);
        self.printer
            .print(self.memory.subtype(p), &mut self.equivalents, &mut self.strings);
    }

    /// Prints a delimiter as 24-bit hex value.
    ///
    /// §874
    pub fn print_delimiter(&mut self, mut p: Pointer) {
        let mut a: i32 = 0;
        a = self.memory.small_fam(p) * 256 + self.memory.small_char(p);
        a = a * 4096 + self.memory.large_fam(p) * 256 + self.memory.large_char(p);
        if a < 0 {
            self.printer.print_int(a, &mut self.equivalents, &mut self.strings);
        } else {
            self.printer.print_hex(a, &mut self.equivalents, &mut self.strings);
        };
    }

    /// Display a noad field.
    ///
    /// The next subroutine will descend to another level of recursion when a
    /// subsidiary mlist needs to be displayed. The parameter `c` indicates what
    /// character is to become part of the recursion history. An empty mlist is
    /// distinguished from a field with `math_type(p)=empty`, because these are
    /// not equivalent (as explained above).
    ///
    /// §875
    pub fn print_subsidiary_data(
        &mut self,
        mut p: Pointer,
        mut c: i32,
    ) -> Result<(), Exit> {
        if self.strings.cur_length() >= self.display.depth_threshold {
            if self.memory.link(p) != EMPTY {
                self.printer.print(321, &mut self.equivalents, &mut self.strings);
            }
        } else {
            self.strings.str_pool[self.strings.pool_ptr.index()] = c as u8;
            self.strings.pool_ptr += 1;
            self.memory.temp_ptr = p;
            match self.memory.link(p) {
                Pointer(MATH_CHAR) => {
                    self.printer.print_ln();
                    self.printer
                        .print_current_string(&mut self.equivalents, &mut self.strings);
                    self.print_fam_and_char(p);
                }
                Pointer(SUB_BOX) => {
                    self.show_info()?;
                }
                Pointer(SUB_MLIST) => {
                    if self.memory.info(p) == 0 {
                        self.printer.print_ln();
                        self.printer
                            .print_current_string(
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(1258, &mut self.equivalents, &mut self.strings);
                    } else {
                        self.show_info()?;
                    };
                }
                _ => {}
            };
            self.strings.pool_ptr -= 1;
        };
        Ok(())
    }

    /// The `new_noad` function creates an [`ord_noad`] that is completely null.
    ///
    /// §869
    ///
    /// [`ord_noad`]: crate::math::ORD_NOAD
    pub fn new_noad(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(NOAD_SIZE)?;
        self.memory.set_type(p, ORD_NOAD);
        self.memory.set_subtype(p, NORMAL);
        self.memory.mem[(p + 1).index()].set_hh(self.math.empty_field);
        self.memory.mem[(p + 3).index()].set_hh(self.math.empty_field);
        self.memory.mem[(p + 2).index()].set_hh(self.math.empty_field);
        ret = p;
        Ok(ret)
    }

    /// Create a style node.
    ///
    /// Math formulas can also contain instructions like `\textstyle` that
    /// override TeX’s normal style rules. A [`style_node`] is inserted into the
    /// data structure to record such instructions; it is three words long, so it
    /// is considered a node instead of a noad. The [`subtype`] is either [`display_style`]
    /// or [`text_style`] or [`script_style`] or [`script_script_style`]. The
    /// second and third words of a [`style_node`] are not used, but they are
    /// present because a [`choice_node`] is converted to a [`style_node`].
    ///
    /// TeX uses even numbers 0, 2, 4, 6 to encode the basic styles
    /// [`display_style`], …, [`script_script_style`], and adds 1 to get the
    /// “cramped” versions of these styles. This gives a numerical order that
    /// is backwards from the convention of Appendix G in *The TeXbook*;
    /// i.e., a smaller style has a larger numerical value.
    ///
    /// §871
    ///
    /// [`choice_node`]: crate::math::CHOICE_NODE
    /// [`display_style`]: crate::math::DISPLAY_STYLE
    /// [`script_script_style`]: crate::math::SCRIPT_SCRIPT_STYLE
    /// [`script_style`]: crate::math::SCRIPT_STYLE
    /// [`style_node`]: crate::math::STYLE_NODE
    /// [`subtype`]: crate::memory::Memory::subtype
    /// [`text_style`]: crate::math::TEXT_STYLE
    pub fn new_style(&mut self, mut s: i32) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(STYLE_NODE_SIZE)?;
        self.memory.set_type(p, STYLE_NODE);
        self.memory.set_subtype(p, s);
        self.memory.set_width(p, Scaled(0));
        self.memory.set_depth(p, Scaled(0));
        ret = p;
        Ok(ret)
    }

    /// Create a choice node.
    ///
    /// Finally, the `\mathchoice` primitive creates a [`choice_node`], which
    /// has special subfields [`display_mlist`], [`text_mlist`], [`script_mlist`],
    /// and [`script_script_mlist`] pointing to the mlists for each style.
    ///
    /// §872
    ///
    /// [`choice_node`]: crate::math::CHOICE_NODE
    /// [`display_mlist`]: crate::memory::Memory::display_mlist
    /// [`script_mlist`]: crate::memory::Memory::script_mlist
    /// [`script_script_mlist`]: crate::memory::Memory::script_script_mlist
    /// [`text_mlist`]: crate::memory::Memory::text_mlist
    pub fn new_choice(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut p: Pointer = Pointer(0);
        p = self.get_node(STYLE_NODE_SIZE)?;
        self.memory.set_type(p, CHOICE_NODE);
        self.memory.set_subtype(p, 0);
        self.memory.set_display_mlist(p, Pointer(0));
        self.memory.set_text_mlist(p, Pointer(0));
        self.memory.set_script_mlist(p, Pointer(0));
        self.memory.set_script_script_mlist(p, Pointer(0));
        ret = p;
        Ok(ret)
    }

    /// The reader will kindly forgive this.
    ///
    /// The inelegant introduction of `show_info` in the code above seems better
    /// than the alternative of using Pascal’s strange `forward` declaration for a
    /// procedure with parameters. The Pascal convention about dropping parameters
    /// from a post-`forward` procedure is, frankly, so intolerable to the author
    /// of TeX that he would rather stoop to communication via a global temporary
    /// variable. (A similar stupidity occurred with respect to [`hlist_out`] and
    /// [`vlist_out`] above, and it will occur with respect to [`mlist_to_hlist`] below.)
    ///
    /// §876
    ///
    /// [`hlist_out`]: crate::Tex::hlist_out
    /// [`mlist_to_hlist`]: crate::Tex::mlist_to_hlist
    /// [`vlist_out`]: crate::Tex::vlist_out
    pub fn show_info(&mut self) -> Result<(), Exit> {
        self.show_node_list(self.memory.info(self.memory.temp_ptr))?;
        Ok(())
    }
}
