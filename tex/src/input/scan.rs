//! Scanning numbers, dimensions, glue and keywords.
//!
//! Methods of [`Tex`]:
//!
//! - [`scan_left_brace`](crate::Tex::scan_left_brace): Reads a mandatory `left_brace`.
//! - [`scan_optional_equals`](crate::Tex::scan_optional_equals): The `scan_optional_equals` routine looks for an optional ‘`=`’ sign preceded by optional spaces; ‘`\relax`’ is not ignored here.
//! - [`scan_keyword`](crate::Tex::scan_keyword): Look for a given string.
//! - [`mu_error`](crate::Tex::mu_error): Here is a procedure that sounds an alarm when mu and non-mu units are being switched.
//! - [`scan_eight_bit_int`](crate::Tex::scan_eight_bit_int)
//! - [`scan_char_num`](crate::Tex::scan_char_num)
//! - [`scan_four_bit_int`](crate::Tex::scan_four_bit_int): While we’re at it, we might as well deal with similar routines that will be needed later.
//! - [`scan_fifteen_bit_int`](crate::Tex::scan_fifteen_bit_int)
//! - [`scan_twenty_seven_bit_int`](crate::Tex::scan_twenty_seven_bit_int)
//! - [`scan_something_internal`](crate::Tex::scan_something_internal): Fetch an internal parameter.
//! - [`scan_int`](crate::Tex::scan_int): Sets `cur_val` to an integer.
//! - [`scan_dimen`](crate::Tex::scan_dimen): Sets `cur_val` to a dimension.
//! - [`scan_glue`](crate::Tex::scan_glue): Sets `cur_val` to a glue spec pointer.
//! - [`scan_rule_spec`](crate::Tex::scan_rule_spec): Here’s a similar procedure that returns a pointer to a rule node.
//!
//! # Basic scanning subroutines
//!
//! Part 26 of the book, §405 to §466.
//!
//! ## §405
//!
//! Let’s turn now to some procedures that TeX calls upon frequently to digest
//! certain kinds of patterns in the input. Most of these are quite simple;
//! some are quite elaborate. Almost all of the routines call [`get_x_token`],
//! which can cause them to be invoked recursively.
//!
//! ## §412
//!
//! The next routine ‘[`scan_something_internal`]’ is used to fetch internal
//! numeric quantities like ‘`\hsize`’, and also to handle the ‘`\the`’
//! when expanding constructions like ‘`\the\toks0`’ and
//! ‘`\the\baselineskip`’. Soon we will be considering the [`scan_int`]
//! procedure, which calls [`scan_something_internal`]; on the other hand,
//! [`scan_something_internal`] also calls [`scan_int`], for constructions like
//! ‘`` \catcode`\$ ``’ or ‘`\fontdimen` `3` `\ff`’. So we
//! have to declare [`scan_int`] as a `forward` procedure. A few other
//! procedures are also declared at this point.
//!
//! ## §413
//!
//! TeX doesn’t know exactly what to expect when [`scan_something_internal`]
//! begins.  For example, an integer or dimension or glue value could occur
//! immediately after ‘`\hskip`’; and one can even say `\the` with
//! respect to token lists in constructions like
//! ‘`\xdef\o{\the\output}`’.  On the other hand, only integers are
//! allowed after a construction like ‘`\count`’. To handle the various
//! possibilities, [`scan_something_internal`] has a `level` parameter, which
//! tells the “highest” kind of quantity that [`scan_something_internal`] is
//! allowed to produce. Six levels are distinguished, namely [`int_val`],
//! [`dimen_val`], [`glue_val`], [`mu_val`], [`ident_val`], and [`tok_val`].
//!
//! The output of [`scan_something_internal`] (and of the other routines
//! [`scan_int`], [`scan_dimen`], and [`scan_glue`] below) is put into the global
//! variable [`cur_val`], and its level is put into [`cur_val_level`]. The highest
//! values of [`cur_val_level`] are special: [`mu_val`] is used only when
//! [`cur_val`] points to something in a “muskip” register, or to one of the
//! three parameters `\thinmuskip`, `\medmuskip`, `\thickmuskip`;
//! [`ident_val`] is used only when [`cur_val`] points to a font identifier;
//! [`tok_val`] is used only when [`cur_val`] points to `null` or to the reference
//! count of a token list. The last two cases are allowed only when
//! [`scan_something_internal`] is called with `level=tok_val`.
//!
//! If the output is glue, [`cur_val`] will point to a glue specification, and
//! the reference count of that glue will have been updated to reflect this
//! reference; if the output is a nonempty token list, [`cur_val`] will point to
//! its reference count, but in this case the count will not have been updated.
//! Otherwise [`cur_val`] will contain the integer or scaled value in question.
//!
//! ## §414
//!
//! The hash table is initialized with ‘`\count`’, ‘`\dimen`’, ‘`\skip`’,
//! and ‘`\muskip`’ all having [`register`] as their command code; they are
//! distinguished by the `chr_code`, which is either [`int_val`], [`dimen_val`],
//! [`glue_val`], or [`mu_val`].
//!
//! ## §419
//!
//! Users refer to ‘`\the\spacefactor`’ only in horizontal
//! mode, and to ‘`\the\prevdepth`’ only in vertical mode; so we put the
//! associated mode in the modifier part of the [`set_aux`] command.
//! The [`set_page_int`] command has modifier 0 or 1, for ‘`\deadcycles`’ and
//! ‘`\insertpenalties`’, respectively. The [`set_box_dimen`] command is
//! modified by either [`width_offset`], [`height_offset`], or [`depth_offset`].
//! And the [`last_item`] command is modified by either [`int_val`], [`dimen_val`],
//! [`glue_val`], [`input_line_no_code`], or [`badness_code`].
//!
//! ## §424
//!
//! Inside an `\output` routine, a user may wish to look at the page totals
//! that were present at the moment when output was triggered.
//!
//! ## §427
//!
//! Here is where `\lastpenalty`, `\lastkern`, and `\lastskip` are
//! implemented. The reference count for `\lastskip` will be updated later.
//!
//! We also handle `\inputlineno` and `\badness` here, because they are
//! legal in similar contexts.
//!
//! ## §432
//!
//! When a [`glue_val`] changes to a [`dimen_val`], we use the width component
//! of the glue; there is no need to decrease the reference count, since it
//! has not yet been increased.  When a [`dimen_val`] changes to an [`int_val`],
//! we use scaled points so that the value doesn’t actually change. And when a
//! [`mu_val`] changes to a [`glue_val`], the value doesn’t change either.
//!
//! ## §433
//!
//! If [`cur_val`] points to a glue specification at this point, the reference
//! count for the glue does not yet include the reference by [`cur_val`].
//! If `negative` is `true`, [`cur_val_level`] is known to be `<=mu_val`.
//!
//! ## §435
//!
//! Our next goal is to write the [`scan_int`] procedure, which scans anything that
//! TeX treats as an integer. But first we might as well look at some simple
//! applications of [`scan_int`] that have already been made inside of
//! [`scan_something_internal`].
//!
//! ## §441
//!
//! An integer number can be preceded by any number of spaces and ‘`+`’ or
//! ‘`-`’ signs. Then comes either a decimal constant (i.e., radix 10), an
//! octal constant (i.e., radix 8, preceded by `'`), a hexadecimal constant
//! (radix 16, preceded by `"`), an alphabetic constant (preceded by `` ` ``), or
//! an internal variable. After scanning is complete,
//! [`cur_val`] will contain the answer, which must be at most
//! `2^31-1=2147483647` in absolute value. The value of [`radix`] is set to
//! 10, 8, or 16 in the cases of decimal, octal, or hexadecimal constants,
//! otherwise [`radix`] is set to zero. An optional space follows a constant.
//!
//! ## §442
//!
//! We initialize the following global variables just in case [`expand`]
//! comes into action before any of the basic scanning routines has assigned
//! them a value.
//!
//! ## §445
//!
//! A space is ignored after an alphabetic character constant, so that
//! such constants behave like numeric ones.
//!
//! ## §450
//!
//! The [`scan_dimen`] routine is similar to [`scan_int`], but it sets [`cur_val`] to
//! a [`scaled`] value, i.e., an integral number of sp. One of its main tasks
//! is therefore to interpret the abbreviations for various kinds of units and
//! to convert measurements to scaled points.
//!
//! There are three parameters: `mu` is `true` if the finite units must be
//! ‘`mu`’, while `mu` is `false` if ‘`mu`’ units are disallowed;
//! `inf` is `true` if the infinite units ‘[`fil`]’, ‘[`fill`]’, ‘[`filll`]’
//! are permitted; and `shortcut` is `true` if [`cur_val`] already contains
//! an integer and only the units need to be considered.
//!
//! The order of infinity that was found in the case of infinite glue is returned
//! in the global variable [`cur_order`].
//!
//! ## §454
//!
//! The following code is executed when [`scan_something_internal`] was
//! called asking for [`mu_val`], when we really wanted a “mudimen” instead
//! of “muglue.”
//!
//! ## §455
//!
//! When the following code is executed, we have `cur_tok=point_token`, but this
//! token has been backed up using [`back_input`]; we must first discard it.
//!
//! It turns out that a decimal point all by itself is equivalent to ‘`0.0`’.
//! Let’s hope people don’t use that fact.
//!
//! ## §456
//!
//! Now comes the harder part: At this point in the program, [`cur_val`] is a
//! nonnegative integer and `f/2^16` is a nonnegative fraction less than 1;
//! we want to multiply the sum of these two quantities by the appropriate
//! factor, based on the specified units, in order to produce a [`scaled`]
//! result, and we want to do the calculation with fixed point arithmetic that
//! does not overflow.
//!
//! ## §457
//!
//! A specification like ‘`filllll`’ or ‘`fill L L L`’ will lead to two
//! error messages (one for each additional keyword `"l"`).
//!
//! ## §461
//!
//! The necessary conversion factors can all be specified exactly as
//! fractions whose numerator and denominator sum to 32768 or less.
//! According to the definitions here, `2660 dd≈1000.33297 mm`;
//! this agrees well with the value `1000.333 mm` cited by Bosshard
//! in *Technische Grundlagen zur Satzherstellung* (Bern, 1980).
//!
//! [`back_input`]: crate::Tex::back_input
//! [`badness_code`]: crate::input::scan::BADNESS_CODE
//! [`cur_order`]: field@crate::input::scan::Scanner::cur_order
//! [`cur_val`]: field@crate::input::scan::Scanner::cur_val
//! [`cur_val_level`]: field@crate::input::scan::Scanner::cur_val_level
//! [`depth_offset`]: crate::memory::nodes::DEPTH_OFFSET
//! [`dimen_val`]: crate::input::scan::DIMEN_VAL
//! [`expand`]: crate::Tex::expand
//! [`fil`]: crate::memory::nodes::FIL
//! [`fill`]: crate::memory::nodes::FILL
//! [`filll`]: crate::memory::nodes::FILLL
//! [`get_x_token`]: crate::Tex::get_x_token
//! [`glue_val`]: crate::input::scan::GLUE_VAL
//! [`height_offset`]: crate::memory::nodes::HEIGHT_OFFSET
//! [`ident_val`]: crate::input::scan::IDENT_VAL
//! [`input_line_no_code`]: crate::input::scan::INPUT_LINE_NO_CODE
//! [`int_val`]: crate::input::scan::INT_VAL
//! [`last_item`]: crate::commands::LAST_ITEM
//! [`mu_val`]: crate::input::scan::MU_VAL
//! [`radix`]: field@crate::input::scan::Scanner::radix
//! [`register`]: crate::commands::REGISTER
//! [`scaled`]: crate::arith::Scaled
//! [`scan_dimen`]: crate::Tex::scan_dimen
//! [`scan_glue`]: crate::Tex::scan_glue
//! [`scan_int`]: crate::Tex::scan_int
//! [`scan_something_internal`]: crate::Tex::scan_something_internal
//! [`set_aux`]: crate::commands::SET_AUX
//! [`set_box_dimen`]: crate::commands::SET_BOX_DIMEN
//! [`set_page_int`]: crate::commands::SET_PAGE_INT
//! [`tok_val`]: crate::input::scan::TOK_VAL
//! [`width_offset`]: crate::memory::nodes::WIDTH_OFFSET

use crate::Tex;
use crate::config::{EMPTY, MEM_BOT};
use crate::strings::{PoolPointer, StrNumber};
use crate::arith::Scaled;
use crate::errors::{ERROR_STOP_MODE, Exit};
use crate::memory::Pointer;
use crate::memory::nodes::{FIL, FILLL, GLUE_NODE, KERN_NODE, MU_GLUE, NORMAL, PENALTY_NODE, Type};
use crate::commands::*;
use crate::modes::VMODE;
use crate::equivalents::{FONT_ID_BASE, MATH_CODE_BASE, TOKS_BASE};
use crate::input::BACKED_UP;
use crate::fonts::{QUAD_CODE, X_HEIGHT_CODE};
use pascal_rt::code;

/// Reverse apostrophe, precedes alpha constants.
///
/// §441
pub const ALPHA_TOKEN: i32 = 3168;

/// The smallest special hex digit.
///
/// §448
pub const A_TOKEN: i32 = 2881;

/// Code for `\badness`.
///
/// §419
pub const BADNESS_CODE: i32 = 4;

/// Decimal point, Eurostyle.
///
/// §441
pub const CONTINENTAL_POINT_TOKEN: i32 = 3116;

/// 0.4 pt.
///
/// §466
pub const DEFAULT_RULE: Scaled = Scaled(26214);

/// Dimension values.
///
/// §413
pub const DIMEN_VAL: CurValLevel = CurValLevel(1);

/// Glue specifications.
///
/// §413
pub const GLUE_VAL: CurValLevel = CurValLevel(2);

/// Double quote, indicates a hex constant.
///
/// §441
pub const HEX_TOKEN: i32 = 3106;

/// Font identifier.
///
/// §413
pub const IDENT_VAL: CurValLevel = CurValLevel(4);

/// Code for `\inputlineno`.
///
/// §419
pub const INPUT_LINE_NO_CODE: i32 = 3;

/// Integer values.
///
/// §413
pub const INT_VAL: CurValLevel = CurValLevel(0);

/// Math glue specifications.
///
/// §413
pub const MU_VAL: CurValLevel = CurValLevel(3);

/// Apostrophe, indicates an octal constant.
///
/// §441
pub const OCTAL_TOKEN: i32 = 3111;

/// Special hex digit of type [`other_char`].
///
/// §448
///
/// [`other_char`]: crate::commands::OTHER_CHAR
pub const OTHER_A_TOKEN: i32 = 3137;

/// Decimal point.
///
/// §441
pub const POINT_TOKEN: i32 = 3118;

/// Token lists.
///
/// §413
pub const TOK_VAL: CurValLevel = CurValLevel(5);

/// Zero, the smallest digit.
///
/// §448
pub const ZERO_TOKEN: i32 = 3120;

/// The “level” of this value.
///
/// §413
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurValLevel(pub i32);

code!(CurValLevel);

/// Scanning numbers, dimensions, glue and keywords.
pub struct Scanner {
    /// Value returned by numeric scanners.
    ///
    /// §413
    pub cur_val: i32,
    /// The “level” of this value.
    ///
    /// §413
    pub cur_val_level: CurValLevel,
    /// [`scan_int`] sets this to 8, 10, 16, or zero.
    ///
    /// §441
    ///
    /// [`scan_int`]: crate::Tex::scan_int
    pub radix: i32,
    /// Order of infinity found by [`scan_dimen`].
    ///
    /// §450
    ///
    /// [`scan_dimen`]: crate::Tex::scan_dimen
    pub cur_order: i32,
}

impl Default for Scanner {
    fn default() -> Self {
        Scanner {
            cur_val: 0,
            cur_val_level: CurValLevel(0),
            radix: 0,
            cur_order: 0,
        }
    }
}

/// # Scanning numbers, dimensions, glue and keywords
///
/// See [`input::scan`](crate::input::scan).
impl Tex {
    /// Reads a mandatory [`left_brace`].
    ///
    /// The `scan_left_brace` routine is called when a left brace is supposed to be
    /// the next non-blank token. (The term “left brace” means, more precisely,
    /// a character whose catcode is [`left_brace`].) TeX allows `\relax` to
    /// appear before the [`left_brace`].
    ///
    /// §406
    ///
    /// [`left_brace`]: crate::commands::LEFT_BRACE
    pub fn scan_left_brace(&mut self) -> Result<(), Exit> {
        loop {
            self.get_x_token()?;
            if self.input.cur_cmd != SPACER && self.input.cur_cmd != RELAX {
                break;
            }
        };
        if self.input.cur_cmd != LEFT_BRACE {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(656, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 4;
            self.errors.help_line[3] = StrNumber(657);
            self.errors.help_line[2] = StrNumber(658);
            self.errors.help_line[1] = StrNumber(659);
            self.errors.help_line[0] = StrNumber(660);
            self.back_error()?;
            self.input.cur_tok = 379;
            self.input.cur_cmd = LEFT_BRACE;
            self.input.cur_chr = 123;
            self.input.align_state += 1;
        }
        Ok(())
    }

    /// The `scan_optional_equals` routine looks for an optional ‘`=`’ sign preceded
    /// by optional spaces; ‘`\relax`’ is not ignored here.
    ///
    /// §408
    pub fn scan_optional_equals(&mut self) -> Result<(), Exit> {
        loop {
            self.get_x_token()?;
            if self.input.cur_cmd != SPACER {
                break;
            }
        };
        if self.input.cur_tok != 3133 {
            self.back_input()?;
        }
        Ok(())
    }

    /// Look for a given string.
    ///
    /// In case you are getting bored, here is a slightly less trivial routine:
    /// Given a string of lowercase letters, like ‘`pt`’ or ‘`plus`’ or
    /// ‘[`width`]’, the `scan_keyword` routine checks to see whether the next
    /// tokens of input match this string. The match must be exact, except that
    /// uppercase letters will match their lowercase counterparts; uppercase
    /// equivalents are determined by subtracting `"a"-"A"`, rather than using the
    /// `uc_code` table, since TeX uses this routine only for its own limited
    /// set of keywords.
    ///
    /// If a match is found, the characters are effectively removed from the input
    /// and `true` is returned. Otherwise `false` is returned, and the input
    /// is left essentially unchanged (except for the fact that some macros
    /// may have been expanded, etc.).
    ///
    /// §410
    ///
    /// [`width`]: crate::memory::Memory::width
    pub fn scan_keyword(&mut self, mut s: StrNumber) -> Result<bool, Exit> {
        let mut ret: bool = false;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut k: PoolPointer = PoolPointer(0);
        p = Pointer(4999986);
        self.memory.set_link(p, Pointer(0));
        k = self.strings.str_start[s.index()];
        while k < self.strings.str_start[(s + 1).index()] {
            self.get_x_token()?;
            if self.input.cur_cs == 0
                && (self.input.cur_chr == self.strings.str_pool[k.index()] as i32
                    || self.input.cur_chr
                        == self.strings.str_pool[k.index()] as i32 - 32)
            {
                q = self.get_avail()?;
                self.memory.set_link(p, q);
                self.memory.set_info(q, self.input.cur_tok);
                p = q;
                k += 1;
            } else if self.input.cur_cmd != SPACER || p != 4999986 {
                self.back_input()?;
                if p != 4999986 {
                    self.begin_token_list(
                        self.memory.link(Pointer(4999986)),
                        BACKED_UP,
                    )?;
                }
                ret = false;
                return Ok(ret);
            }
        }
        self.memory.flush_list(self.memory.link(Pointer(4999986)));
        ret = true;
        Ok(ret)
    }

    /// Here is a procedure that sounds an alarm when mu and non-mu units
    /// are being switched.
    ///
    /// §411
    pub fn mu_error(&mut self) -> Result<(), Exit> {
        if self.errors.interaction == ERROR_STOP_MODE {}
        self.printer.print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
        self.printer.print(661, &mut self.equivalents, &mut self.strings);
        self.errors.help_ptr = 1;
        self.errors.help_line[0] = StrNumber(662);
        self.error()?;
        Ok(())
    }

    /// §436
    pub fn scan_eight_bit_int(&mut self) -> Result<(), Exit> {
        self.scan_int()?;
        if self.scanner.cur_val < 0 || self.scanner.cur_val > 255 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(686, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(687);
            self.errors.help_line[0] = StrNumber(688);
            self.int_error(self.scanner.cur_val)?;
            self.scanner.cur_val = 0;
        }
        Ok(())
    }

    /// §437
    pub fn scan_char_num(&mut self) -> Result<(), Exit> {
        self.scan_int()?;
        if self.scanner.cur_val < 0 || self.scanner.cur_val > 255 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(689, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(690);
            self.errors.help_line[0] = StrNumber(688);
            self.int_error(self.scanner.cur_val)?;
            self.scanner.cur_val = 0;
        }
        Ok(())
    }

    /// While we’re at it, we might as well deal with similar routines that
    /// will be needed later.
    ///
    /// §438
    pub fn scan_four_bit_int(&mut self) -> Result<(), Exit> {
        self.scan_int()?;
        if self.scanner.cur_val < 0 || self.scanner.cur_val > 15 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(691, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(692);
            self.errors.help_line[0] = StrNumber(688);
            self.int_error(self.scanner.cur_val)?;
            self.scanner.cur_val = 0;
        }
        Ok(())
    }

    /// §439
    pub fn scan_fifteen_bit_int(&mut self) -> Result<(), Exit> {
        self.scan_int()?;
        if self.scanner.cur_val < 0 || self.scanner.cur_val > 32767 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(693, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(694);
            self.errors.help_line[0] = StrNumber(688);
            self.int_error(self.scanner.cur_val)?;
            self.scanner.cur_val = 0;
        }
        Ok(())
    }

    /// §440
    pub fn scan_twenty_seven_bit_int(&mut self) -> Result<(), Exit> {
        self.scan_int()?;
        if self.scanner.cur_val < 0 || self.scanner.cur_val > 134217727 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(695, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(696);
            self.errors.help_line[0] = StrNumber(688);
            self.int_error(self.scanner.cur_val)?;
            self.scanner.cur_val = 0;
        }
        Ok(())
    }

    /// Fetch an internal parameter.
    ///
    /// OK, we’re ready for `scan_something_internal` itself. A second parameter,
    /// `negative`, is set `true` if the value that is found should be negated.
    /// It is assumed that [`cur_cmd`] and [`cur_chr`] represent the first token of
    /// the internal quantity to be scanned; an error will be signalled if
    /// `cur_cmd<min_internal` or `cur_cmd>max_internal`.
    ///
    /// §416
    ///
    /// [`cur_chr`]: field@crate::input::Input::cur_chr
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    pub fn scan_something_internal(
        &mut self,
        mut level: CurValLevel,
        mut negative: bool,
    ) -> Result<(), Exit> {
        let mut m: i32 = 0;
        let mut p: i32 = 0;
        m = self.input.cur_chr;
        match self.input.cur_cmd {
            DEF_CODE => {
                self.scan_char_num()?;
                if m == MATH_CODE_BASE {
                    self.scanner.cur_val = self
                        .equivalents
                        .math_code(self.scanner.cur_val);
                    self.scanner.cur_val_level = INT_VAL;
                } else if m < MATH_CODE_BASE {
                    self.scanner.cur_val = self
                        .equivalents
                        .equiv(m + self.scanner.cur_val);
                    self.scanner.cur_val_level = INT_VAL;
                } else {
                    self.scanner.cur_val = self
                        .equivalents
                        .eqtb[(m + self.scanner.cur_val - 1) as usize]
                        .int();
                    self.scanner.cur_val_level = INT_VAL;
                };
            }
            TOKS_REGISTER | ASSIGN_TOKS | DEF_FAMILY | SET_FONT | DEF_FONT => {
                if level != TOK_VAL {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(262),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(663, &mut self.equivalents, &mut self.strings);
                    self.errors.help_ptr = 3;
                    self.errors.help_line[2] = StrNumber(664);
                    self.errors.help_line[1] = StrNumber(665);
                    self.errors.help_line[0] = StrNumber(666);
                    self.back_error()?;
                    self.scanner.cur_val = 0;
                    self.scanner.cur_val_level = DIMEN_VAL;
                } else if self.input.cur_cmd <= ASSIGN_TOKS {
                    if self.input.cur_cmd < ASSIGN_TOKS {
                        self.scan_eight_bit_int()?;
                        m = TOKS_BASE + self.scanner.cur_val;
                    }
                    self.scanner.cur_val = self.equivalents.equiv(m);
                    self.scanner.cur_val_level = TOK_VAL;
                } else {
                    self.back_input()?;
                    self.scan_font_ident()?;
                    self.scanner.cur_val = FONT_ID_BASE + self.scanner.cur_val;
                    self.scanner.cur_val_level = IDENT_VAL;
                };
            }
            ASSIGN_INT => {
                self.scanner.cur_val = self.equivalents.eqtb[(m - 1) as usize].int();
                self.scanner.cur_val_level = INT_VAL;
            }
            ASSIGN_DIMEN => {
                self.scanner.cur_val = self.equivalents.eqtb[(m - 1) as usize].int();
                self.scanner.cur_val_level = DIMEN_VAL;
            }
            ASSIGN_GLUE => {
                self.scanner.cur_val = self.equivalents.equiv(m);
                self.scanner.cur_val_level = GLUE_VAL;
            }
            ASSIGN_MU_GLUE => {
                self.scanner.cur_val = self.equivalents.equiv(m);
                self.scanner.cur_val_level = MU_VAL;
            }
            SET_AUX => {
                if (self.modes.mode()).abs() != m {
                    if self.errors.interaction == ERROR_STOP_MODE {}
                    self.printer
                        .print_nl(
                            StrNumber(262),
                            &mut self.equivalents,
                            &mut self.strings,
                        );
                    self.printer.print(679, &mut self.equivalents, &mut self.strings);
                    self.print_cmd_chr(SET_AUX, m);
                    self.errors.help_ptr = 4;
                    self.errors.help_line[3] = StrNumber(680);
                    self.errors.help_line[2] = StrNumber(681);
                    self.errors.help_line[1] = StrNumber(682);
                    self.errors.help_line[0] = StrNumber(683);
                    self.error()?;
                    if level != TOK_VAL {
                        self.scanner.cur_val = 0;
                        self.scanner.cur_val_level = DIMEN_VAL;
                    } else {
                        self.scanner.cur_val = 0;
                        self.scanner.cur_val_level = INT_VAL;
                    };
                } else if m == VMODE {
                    self.scanner.cur_val = self.modes.prev_depth();
                    self.scanner.cur_val_level = DIMEN_VAL;
                } else {
                    self.scanner.cur_val = self.modes.space_factor();
                    self.scanner.cur_val_level = INT_VAL;
                };
            }
            SET_PREV_GRAF => {
                if self.modes.mode() == 0 {
                    self.scanner.cur_val = 0;
                    self.scanner.cur_val_level = INT_VAL;
                } else {
                    self.modes.nest[self.modes.nest_ptr as usize] = self.modes.cur_list;
                    p = self.modes.nest_ptr;
                    while (self.modes.nest[p as usize].mode_field).abs() != VMODE {
                        p -= 1;
                    }
                    self.scanner.cur_val = self.modes.nest[p as usize].pg_field;
                    self.scanner.cur_val_level = INT_VAL;
                };
            }
            SET_PAGE_INT => {
                if m == 0 {
                    self.scanner.cur_val = self.dvi.dead_cycles;
                } else {
                    self.scanner.cur_val = self.page.insert_penalties;
                };
                self.scanner.cur_val_level = INT_VAL;
            }
            SET_PAGE_DIMEN => {
                if self.page.page_contents == EMPTY && !self.page.output_active {
                    if m == 0 {
                        self.scanner.cur_val = 1073741823;
                    } else {
                        self.scanner.cur_val = 0;
                    };
                } else {
                    self.scanner.cur_val = self.page.page_so_far[m as usize].0;
                };
                self.scanner.cur_val_level = DIMEN_VAL;
            }
            SET_SHAPE => {
                if self.equivalents.par_shape_ptr() == 0 {
                    self.scanner.cur_val = 0;
                } else {
                    self.scanner.cur_val = self
                        .memory
                        .info(self.equivalents.par_shape_ptr());
                };
                self.scanner.cur_val_level = INT_VAL;
            }
            SET_BOX_DIMEN => {
                self.scan_eight_bit_int()?;
                if self.equivalents.box_(self.scanner.cur_val) == 0 {
                    self.scanner.cur_val = 0;
                } else {
                    self.scanner.cur_val = self
                        .memory
                        .mem[(self.equivalents.box_(self.scanner.cur_val) + m).index()]
                        .int();
                };
                self.scanner.cur_val_level = DIMEN_VAL;
            }
            CHAR_GIVEN | MATH_GIVEN => {
                self.scanner.cur_val = self.input.cur_chr;
                self.scanner.cur_val_level = INT_VAL;
            }
            ASSIGN_FONT_DIMEN => {
                self.find_font_dimen(false)?;
                self.fonts.font_info[self.fonts.fmem_ptr as usize].set_int(0);
                self.scanner.cur_val = self
                    .fonts
                    .font_info[self.scanner.cur_val as usize]
                    .int();
                self.scanner.cur_val_level = DIMEN_VAL;
            }
            ASSIGN_FONT_INT => {
                self.scan_font_ident()?;
                if m == 0 {
                    self.scanner.cur_val = self
                        .fonts
                        .hyphen_char[self.scanner.cur_val as usize];
                    self.scanner.cur_val_level = INT_VAL;
                } else {
                    self.scanner.cur_val = self
                        .fonts
                        .skew_char[self.scanner.cur_val as usize];
                    self.scanner.cur_val_level = INT_VAL;
                };
            }
            REGISTER => {
                self.scan_eight_bit_int()?;
                match CurValLevel(m) {
                    INT_VAL => {
                        self.scanner.cur_val = self
                            .equivalents
                            .count(self.scanner.cur_val);
                    }
                    DIMEN_VAL => {
                        self.scanner.cur_val = self
                            .equivalents
                            .dimen(self.scanner.cur_val);
                    }
                    GLUE_VAL => {
                        self.scanner.cur_val = self
                            .equivalents
                            .skip(self.scanner.cur_val);
                    }
                    MU_VAL => {
                        self.scanner.cur_val = self
                            .equivalents
                            .mu_skip(self.scanner.cur_val);
                    }
                    _ => {}
                };
                self.scanner.cur_val_level = CurValLevel(m);
            }
            LAST_ITEM => {
                if self.input.cur_chr > GLUE_VAL.0 {
                    if self.input.cur_chr == INPUT_LINE_NO_CODE {
                        self.scanner.cur_val = self.input.line;
                    } else {
                        self.scanner.cur_val = self.packing.last_badness;
                    };
                    self.scanner.cur_val_level = INT_VAL;
                } else {
                    if self.input.cur_chr == GLUE_VAL.0 {
                        self.scanner.cur_val = MEM_BOT;
                    } else {
                        self.scanner.cur_val = 0;
                    };
                    self.scanner.cur_val_level = CurValLevel(self.input.cur_chr);
                    if !self.memory.is_char_node(self.modes.tail())
                        && self.modes.mode() != 0
                    {
                        match CurValLevel(self.input.cur_chr) {
                            INT_VAL => {
                                if self.memory.type_(self.modes.tail()) == PENALTY_NODE {
                                    self.scanner.cur_val = self
                                        .memory
                                        .penalty(self.modes.tail());
                                }
                            }
                            DIMEN_VAL => {
                                if self.memory.type_(self.modes.tail()) == KERN_NODE {
                                    self.scanner.cur_val = self
                                        .memory
                                        .width(self.modes.tail())
                                        .0;
                                }
                            }
                            GLUE_VAL => {
                                if self.memory.type_(self.modes.tail()) == GLUE_NODE {
                                    self.scanner.cur_val = self
                                        .memory
                                        .llink(self.modes.tail())
                                        .0;
                                    if self.memory.subtype(self.modes.tail()) == MU_GLUE {
                                        self.scanner.cur_val_level = MU_VAL;
                                    }
                                }
                            }
                            _ => {}
                        };
                    } else if self.modes.mode() == VMODE
                        && self.modes.tail() == self.modes.head()
                    {
                        match CurValLevel(self.input.cur_chr) {
                            INT_VAL => {
                                self.scanner.cur_val = self.page.last_penalty;
                            }
                            DIMEN_VAL => {
                                self.scanner.cur_val = self.page.last_kern.0;
                            }
                            GLUE_VAL => {
                                if self.page.last_glue != 268435455 {
                                    self.scanner.cur_val = self.page.last_glue.0;
                                }
                            }
                            _ => {}
                        };
                    }
                };
            }
            _ => {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
                self.printer.print(684, &mut self.equivalents, &mut self.strings);
                self.print_cmd_chr(self.input.cur_cmd, self.input.cur_chr);
                self.printer.print(685, &mut self.equivalents, &mut self.strings);
                self.printer
                    .print_esc(StrNumber(536), &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 1;
                self.errors.help_line[0] = StrNumber(683);
                self.error()?;
                if level != TOK_VAL {
                    self.scanner.cur_val = 0;
                    self.scanner.cur_val_level = DIMEN_VAL;
                } else {
                    self.scanner.cur_val = 0;
                    self.scanner.cur_val_level = INT_VAL;
                };
            }
        };
        while self.scanner.cur_val_level > level {
            if self.scanner.cur_val_level == GLUE_VAL {
                self.scanner.cur_val = self
                    .memory
                    .width(Pointer(self.scanner.cur_val))
                    .0;
            } else if self.scanner.cur_val_level == MU_VAL {
                self.mu_error()?;
            }
            self.scanner.cur_val_level = CurValLevel(self.scanner.cur_val_level.0 - 1);
        }
        if negative {
            if self.scanner.cur_val_level >= GLUE_VAL {
                self.scanner.cur_val = self.new_spec(Pointer(self.scanner.cur_val))?.0;
                self.memory
                    .set_width(
                        Pointer(self.scanner.cur_val),
                        -self.memory.width(Pointer(self.scanner.cur_val)),
                    );
                self.memory
                    .set_stretch(
                        Pointer(self.scanner.cur_val),
                        -self.memory.stretch(Pointer(self.scanner.cur_val)),
                    );
                self.memory
                    .set_shrink(
                        Pointer(self.scanner.cur_val),
                        -self.memory.shrink(Pointer(self.scanner.cur_val)),
                    );
            } else {
                self.scanner.cur_val = -self.scanner.cur_val;
            };
        } else if self.scanner.cur_val_level >= GLUE_VAL
            && self.scanner.cur_val_level <= MU_VAL
        {
            self.memory
                .set_glue_ref_count(
                    Pointer(self.scanner.cur_val),
                    self.memory.glue_ref_count(Pointer(self.scanner.cur_val)) + 1,
                );
        }
        Ok(())
    }

    /// Sets [`cur_val`] to an integer.
    ///
    /// The `scan_int` routine is used also to scan the integer part of a
    /// fraction; for example, the ‘`3`’ in ‘`3.14159`’ will be found by
    /// `scan_int`. The [`scan_dimen`] routine assumes that `cur_tok=point_token`
    /// after the integer part of such a fraction has been scanned by `scan_int`,
    /// and that the decimal point has been backed up to be scanned again.
    ///
    /// §443
    ///
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    /// [`scan_dimen`]: crate::Tex::scan_dimen
    pub fn scan_int(&mut self) -> Result<(), Exit> {
        let mut negative: bool = false;
        let mut m: i32 = 0;
        let mut d: i32 = 0;
        let mut vacuous: bool = false;
        let mut ok_so_far: bool = false;
        self.scanner.radix = 0;
        ok_so_far = true;
        negative = false;
        loop {
            loop {
                self.get_x_token()?;
                if self.input.cur_cmd != SPACER {
                    break;
                }
            };
            if self.input.cur_tok == 3117 {
                negative = !negative;
                self.input.cur_tok = 3115;
            }
            if self.input.cur_tok != 3115 {
                break;
            }
        };
        if self.input.cur_tok == ALPHA_TOKEN {
            self.get_token()?;
            if self.input.cur_tok < 4095 {
                self.scanner.cur_val = self.input.cur_chr;
                if self.input.cur_cmd <= RIGHT_BRACE {
                    if self.input.cur_cmd == RIGHT_BRACE {
                        self.input.align_state += 1;
                    } else {
                        self.input.align_state -= 1;
                    };
                }
            } else if self.input.cur_tok < 4352 {
                self.scanner.cur_val = self.input.cur_tok - 4096;
            } else {
                self.scanner.cur_val = self.input.cur_tok - 4352;
            };
            if self.scanner.cur_val > 255 {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
                self.printer.print(697, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 2;
                self.errors.help_line[1] = StrNumber(698);
                self.errors.help_line[0] = StrNumber(699);
                self.scanner.cur_val = 48;
                self.back_error()?;
            } else {
                self.get_x_token()?;
                if self.input.cur_cmd != SPACER {
                    self.back_input()?;
                }
            };
        } else if self.input.cur_cmd >= MIN_INTERNAL
            && self.input.cur_cmd <= MAX_INTERNAL
        {
            self.scan_something_internal(INT_VAL, false)?;
        } else {
            self.scanner.radix = 10;
            m = 214748364;
            if self.input.cur_tok == OCTAL_TOKEN {
                self.scanner.radix = 8;
                m = 268435456;
                self.get_x_token()?;
            } else if self.input.cur_tok == HEX_TOKEN {
                self.scanner.radix = 16;
                m = 134217728;
                self.get_x_token()?;
            }
            vacuous = true;
            self.scanner.cur_val = 0;
            'l30: loop {
                if self.input.cur_tok < ZERO_TOKEN + self.scanner.radix
                    && self.input.cur_tok >= ZERO_TOKEN && self.input.cur_tok <= 3129
                {
                    d = self.input.cur_tok - ZERO_TOKEN;
                } else if self.scanner.radix == 16 {
                    if self.input.cur_tok <= 2886 && self.input.cur_tok >= A_TOKEN {
                        d = self.input.cur_tok - 2871;
                    } else if self.input.cur_tok <= 3142
                        && self.input.cur_tok >= OTHER_A_TOKEN
                    {
                        d = self.input.cur_tok - 3127;
                    } else {
                        break 'l30;
                    };
                } else {
                    break 'l30;
                };
                vacuous = false;
                if self.scanner.cur_val >= m
                    && (self.scanner.cur_val > m || d > 7 || self.scanner.radix != 10)
                {
                    if ok_so_far {
                        if self.errors.interaction == ERROR_STOP_MODE {}
                        self.printer
                            .print_nl(
                                StrNumber(262),
                                &mut self.equivalents,
                                &mut self.strings,
                            );
                        self.printer
                            .print(700, &mut self.equivalents, &mut self.strings);
                        self.errors.help_ptr = 2;
                        self.errors.help_line[1] = StrNumber(701);
                        self.errors.help_line[0] = StrNumber(702);
                        self.error()?;
                        self.scanner.cur_val = 2147483647;
                        ok_so_far = false;
                    }
                } else {
                    self.scanner.cur_val = self.scanner.cur_val * self.scanner.radix + d;
                };
                self.get_x_token()?;
            };
            if vacuous {
                if self.errors.interaction == ERROR_STOP_MODE {}
                self.printer
                    .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
                self.printer.print(663, &mut self.equivalents, &mut self.strings);
                self.errors.help_ptr = 3;
                self.errors.help_line[2] = StrNumber(664);
                self.errors.help_line[1] = StrNumber(665);
                self.errors.help_line[0] = StrNumber(666);
                self.back_error()?;
            } else if self.input.cur_cmd != SPACER {
                self.back_input()?;
            }
        };
        if negative {
            self.scanner.cur_val = -self.scanner.cur_val;
        }
        Ok(())
    }

    /// Sets [`cur_val`] to a dimension.
    ///
    /// Constructions like ‘`-'77 pt`’ are legal dimensions, so `scan_dimen`
    /// may begin with [`scan_int`]. This explains why it is convenient to use
    /// [`scan_int`] also for the integer part of a decimal fraction.
    ///
    /// Several branches of `scan_dimen` work with [`cur_val`] as an integer and
    /// with an auxiliary fraction `f`, so that the actual quantity of interest is
    /// `cur_val+f/2^16`. At the end of the routine, this “unpacked”
    /// representation is put into the single word [`cur_val`], which suddenly
    /// switches significance from `integer` to [`scaled`].
    ///
    /// §451
    ///
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    /// [`scaled`]: crate::arith::Scaled
    /// [`scan_int`]: crate::Tex::scan_int
    pub fn scan_dimen(
        &mut self,
        mut mu: bool,
        mut inf: bool,
        mut shortcut: bool,
    ) -> Result<(), Exit> {
        let mut negative: bool = false;
        let mut f: i32 = 0;
        let mut num: i32 = 0;
        let mut denom: i32 = 0;
        let mut k: i32 = 0;
        let mut kk: i32 = 0;
        let mut p: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        let mut v: Scaled = Scaled(0);
        let mut save_cur_val: i32 = 0;
        'l89: {
            'l30: {
                'l88: {
                    'l32: {
                        'l45: {
                            'l40: {
                                f = 0;
                                self.arith.arith_error = false;
                                self.scanner.cur_order = NORMAL;
                                negative = false;
                                if !shortcut {
                                    negative = false;
                                    loop {
                                        loop {
                                            self.get_x_token()?;
                                            if self.input.cur_cmd != SPACER {
                                                break;
                                            }
                                        };
                                        if self.input.cur_tok == 3117 {
                                            negative = !negative;
                                            self.input.cur_tok = 3115;
                                        }
                                        if self.input.cur_tok != 3115 {
                                            break;
                                        }
                                    };
                                    if self.input.cur_cmd >= MIN_INTERNAL
                                        && self.input.cur_cmd <= MAX_INTERNAL
                                    {
                                        if mu {
                                            self.scan_something_internal(MU_VAL, false)?;
                                            if self.scanner.cur_val_level >= GLUE_VAL {
                                                v = self.memory.width(Pointer(self.scanner.cur_val));
                                                self.memory.delete_glue_ref(Pointer(self.scanner.cur_val));
                                                self.scanner.cur_val = v.0;
                                            }
                                            if self.scanner.cur_val_level == MU_VAL {
                                                break 'l89;
                                            }
                                            if self.scanner.cur_val_level != INT_VAL {
                                                self.mu_error()?;
                                            }
                                        } else {
                                            self.scan_something_internal(DIMEN_VAL, false)?;
                                            if self.scanner.cur_val_level == DIMEN_VAL {
                                                break 'l89;
                                            }
                                        };
                                    } else {
                                        self.back_input()?;
                                        if self.input.cur_tok == CONTINENTAL_POINT_TOKEN {
                                            self.input.cur_tok = POINT_TOKEN;
                                        }
                                        if self.input.cur_tok != POINT_TOKEN {
                                            self.scan_int()?;
                                        } else {
                                            self.scanner.radix = 10;
                                            self.scanner.cur_val = 0;
                                        };
                                        if self.input.cur_tok == CONTINENTAL_POINT_TOKEN {
                                            self.input.cur_tok = POINT_TOKEN;
                                        }
                                        if self.scanner.radix == 10
                                            && self.input.cur_tok == POINT_TOKEN
                                        {
                                            k = 0;
                                            p = Pointer(0);
                                            self.get_token()?;
                                            'l31: loop {
                                                self.get_x_token()?;
                                                if self.input.cur_tok > 3129
                                                    || self.input.cur_tok < ZERO_TOKEN
                                                {
                                                    break 'l31;
                                                }
                                                if k < 17 {
                                                    q = self.get_avail()?;
                                                    self.memory.set_link(q, p);
                                                    self.memory.set_info(q, self.input.cur_tok - ZERO_TOKEN);
                                                    p = q;
                                                    k += 1;
                                                }
                                            };
                                            for i3 in (1..=k).rev() {
                                                kk = i3;
                                                self.printer.dig[(kk - 1) as usize] = self.memory.info(p)
                                                    as u8;
                                                q = p;
                                                p = self.memory.link(p);
                                                self.memory.set_link(q, self.memory.avail);
                                                self.memory.avail = q;
                                                self.memory.dyn_used -= 1;
                                            }
                                            f = self.printer.round_decimals(k).0;
                                            if self.input.cur_cmd != SPACER {
                                                self.back_input()?;
                                            }
                                        }
                                    };
                                }
                                if self.scanner.cur_val < 0 {
                                    negative = !negative;
                                    self.scanner.cur_val = -self.scanner.cur_val;
                                }
                                if inf {
                                    if self.scan_keyword(StrNumber(311))? {
                                        self.scanner.cur_order = FIL;
                                        while self.scan_keyword(StrNumber(108))? {
                                            if self.scanner.cur_order == FILLL {
                                                if self.errors.interaction == ERROR_STOP_MODE {}
                                                self.printer
                                                    .print_nl(
                                                        StrNumber(262),
                                                        &mut self.equivalents,
                                                        &mut self.strings,
                                                    );
                                                self.printer
                                                    .print(704, &mut self.equivalents, &mut self.strings);
                                                self.printer
                                                    .print(705, &mut self.equivalents, &mut self.strings);
                                                self.errors.help_ptr = 1;
                                                self.errors.help_line[0] = StrNumber(706);
                                                self.error()?;
                                            } else {
                                                self.scanner.cur_order += 1;
                                            };
                                        }
                                        break 'l88;
                                    }
                                }
                                save_cur_val = self.scanner.cur_val;
                                loop {
                                    self.get_x_token()?;
                                    if self.input.cur_cmd != SPACER {
                                        break;
                                    }
                                };
                                if self.input.cur_cmd < MIN_INTERNAL
                                    || self.input.cur_cmd > MAX_INTERNAL
                                {
                                    self.back_input()?;
                                } else {
                                    if mu {
                                        self.scan_something_internal(MU_VAL, false)?;
                                        if self.scanner.cur_val_level >= GLUE_VAL {
                                            v = self.memory.width(Pointer(self.scanner.cur_val));
                                            self.memory.delete_glue_ref(Pointer(self.scanner.cur_val));
                                            self.scanner.cur_val = v.0;
                                        }
                                        if self.scanner.cur_val_level != MU_VAL {
                                            self.mu_error()?;
                                        }
                                    } else {
                                        self.scan_something_internal(DIMEN_VAL, false)?;
                                    };
                                    v = Scaled(self.scanner.cur_val);
                                    break 'l40;
                                };
                                if mu {
                                    break 'l45;
                                }
                                if self.scan_keyword(StrNumber(707))? {
                                    v = Scaled(
                                        self
                                            .fonts
                                            .font_info[(QUAD_CODE
                                                + self
                                                    .fonts
                                                    .param_base[self.equivalents.cur_font().index()]) as usize]
                                            .int(),
                                    );
                                } else if self.scan_keyword(StrNumber(708))? {
                                    v = Scaled(
                                        self
                                            .fonts
                                            .font_info[(X_HEIGHT_CODE
                                                + self
                                                    .fonts
                                                    .param_base[self.equivalents.cur_font().index()]) as usize]
                                            .int(),
                                    );
                                } else {
                                    break 'l45;
                                };
                                self.get_x_token()?;
                                if self.input.cur_cmd != SPACER {
                                    self.back_input()?;
                                }
                            };
                            self.scanner.cur_val = {
                                let t0 = save_cur_val;
                                let t1 = v;
                                let t2 = self.arith.xn_over_d(v, f, 65536);
                                self.arith.mult_and_add(t0, t1, t2, Scaled(1073741823))
                            }
                                .0;
                            break 'l89;
                        };
                        if mu {
                            if self.scan_keyword(StrNumber(336))? {
                                break 'l88;
                            } else {
                                if self.errors.interaction == ERROR_STOP_MODE {}
                                self.printer
                                    .print_nl(
                                        StrNumber(262),
                                        &mut self.equivalents,
                                        &mut self.strings,
                                    );
                                self.printer
                                    .print(704, &mut self.equivalents, &mut self.strings);
                                self.printer
                                    .print(709, &mut self.equivalents, &mut self.strings);
                                self.errors.help_ptr = 4;
                                self.errors.help_line[3] = StrNumber(710);
                                self.errors.help_line[2] = StrNumber(711);
                                self.errors.help_line[1] = StrNumber(712);
                                self.errors.help_line[0] = StrNumber(713);
                                self.error()?;
                                break 'l88;
                            };
                        }
                        if self.scan_keyword(StrNumber(703))? {
                            self.prepare_mag()?;
                            if self.equivalents.mag() != 1000 {
                                self.scanner.cur_val = self
                                    .arith
                                    .xn_over_d(
                                        Scaled(self.scanner.cur_val),
                                        1000,
                                        self.equivalents.mag(),
                                    )
                                    .0;
                                f = ((Scaled(1000 * f) + 65536 * self.arith.remainder)
                                    / self.equivalents.mag())
                                    .0;
                                self.scanner.cur_val += f / 65536;
                                f = f % 65536;
                            }
                        }
                        if self.scan_keyword(StrNumber(396))? {
                            break 'l88;
                        }
                        if self.scan_keyword(StrNumber(714))? {
                            num = 7227;
                            denom = 100;
                        } else if self.scan_keyword(StrNumber(715))? {
                            num = 12;
                            denom = 1;
                        } else if self.scan_keyword(StrNumber(716))? {
                            num = 7227;
                            denom = 254;
                        } else if self.scan_keyword(StrNumber(717))? {
                            num = 7227;
                            denom = 2540;
                        } else if self.scan_keyword(StrNumber(718))? {
                            num = 7227;
                            denom = 7200;
                        } else if self.scan_keyword(StrNumber(719))? {
                            num = 1238;
                            denom = 1157;
                        } else if self.scan_keyword(StrNumber(720))? {
                            num = 14856;
                            denom = 1157;
                        } else if self.scan_keyword(StrNumber(721))? {
                            break 'l30;
                        } else {
                            if self.errors.interaction == ERROR_STOP_MODE {}
                            self.printer
                                .print_nl(
                                    StrNumber(262),
                                    &mut self.equivalents,
                                    &mut self.strings,
                                );
                            self.printer
                                .print(704, &mut self.equivalents, &mut self.strings);
                            self.printer
                                .print(722, &mut self.equivalents, &mut self.strings);
                            self.errors.help_ptr = 6;
                            self.errors.help_line[5] = StrNumber(723);
                            self.errors.help_line[4] = StrNumber(724);
                            self.errors.help_line[3] = StrNumber(725);
                            self.errors.help_line[2] = StrNumber(711);
                            self.errors.help_line[1] = StrNumber(712);
                            self.errors.help_line[0] = StrNumber(713);
                            self.error()?;
                            break 'l32;
                        };
                        self.scanner.cur_val = self
                            .arith
                            .xn_over_d(Scaled(self.scanner.cur_val), num, denom)
                            .0;
                        f = ((Scaled(num * f) + 65536 * self.arith.remainder) / denom).0;
                        self.scanner.cur_val += f / 65536;
                        f = f % 65536;
                    };
                };
                if self.scanner.cur_val >= 16384 {
                    self.arith.arith_error = true;
                } else {
                    self.scanner.cur_val = self.scanner.cur_val * 65536 + f;
                };
            };
            self.get_x_token()?;
            if self.input.cur_cmd != SPACER {
                self.back_input()?;
            }
        };
        if self.arith.arith_error || (self.scanner.cur_val).abs() >= 1073741824 {
            if self.errors.interaction == ERROR_STOP_MODE {}
            self.printer
                .print_nl(StrNumber(262), &mut self.equivalents, &mut self.strings);
            self.printer.print(726, &mut self.equivalents, &mut self.strings);
            self.errors.help_ptr = 2;
            self.errors.help_line[1] = StrNumber(727);
            self.errors.help_line[0] = StrNumber(728);
            self.error()?;
            self.scanner.cur_val = 1073741823;
            self.arith.arith_error = false;
        }
        if negative {
            self.scanner.cur_val = -self.scanner.cur_val;
        }
        Ok(())
    }

    /// Sets [`cur_val`] to a glue spec pointer.
    ///
    /// The final member of TeX’s value-scanning trio is `scan_glue`, which
    /// makes [`cur_val`] point to a glue specification. The reference count of that
    /// glue spec will take account of the fact that [`cur_val`] is pointing to it.
    ///
    /// The `level` parameter should be either [`glue_val`] or [`mu_val`].
    ///
    /// Since [`scan_dimen`] was so much more complex than [`scan_int`], we might expect
    /// `scan_glue` to be even worse. But fortunately, it is very simple, since
    /// most of the work has already been done.
    ///
    /// §464
    ///
    /// [`cur_val`]: field@crate::input::scan::Scanner::cur_val
    /// [`glue_val`]: crate::input::scan::GLUE_VAL
    /// [`mu_val`]: crate::input::scan::MU_VAL
    /// [`scan_dimen`]: crate::Tex::scan_dimen
    /// [`scan_int`]: crate::Tex::scan_int
    pub fn scan_glue(&mut self, mut level: CurValLevel) -> Result<(), Exit> {
        let mut negative: bool = false;
        let mut q: Pointer = Pointer(0);
        let mut mu: bool = false;
        mu = level == MU_VAL;
        negative = false;
        loop {
            loop {
                self.get_x_token()?;
                if self.input.cur_cmd != SPACER {
                    break;
                }
            };
            if self.input.cur_tok == 3117 {
                negative = !negative;
                self.input.cur_tok = 3115;
            }
            if self.input.cur_tok != 3115 {
                break;
            }
        };
        if self.input.cur_cmd >= MIN_INTERNAL && self.input.cur_cmd <= MAX_INTERNAL {
            self.scan_something_internal(level, negative)?;
            if self.scanner.cur_val_level >= GLUE_VAL {
                if self.scanner.cur_val_level != level {
                    self.mu_error()?;
                }
                return Ok(());
            }
            if self.scanner.cur_val_level == INT_VAL {
                self.scan_dimen(mu, false, true)?;
            } else if level == MU_VAL {
                self.mu_error()?;
            }
        } else {
            self.back_input()?;
            self.scan_dimen(mu, false, false)?;
            if negative {
                self.scanner.cur_val = -self.scanner.cur_val;
            }
        };
        q = self.new_spec(Pointer(MEM_BOT))?;
        self.memory.set_width(q, Scaled(self.scanner.cur_val));
        if self.scan_keyword(StrNumber(729))? {
            self.scan_dimen(mu, true, false)?;
            self.memory.set_stretch(q, Scaled(self.scanner.cur_val));
            self.memory.set_type(q, Type(self.scanner.cur_order));
        }
        if self.scan_keyword(StrNumber(730))? {
            self.scan_dimen(mu, true, false)?;
            self.memory.set_shrink(q, Scaled(self.scanner.cur_val));
            self.memory.set_subtype(q, self.scanner.cur_order);
        }
        self.scanner.cur_val = q.0;
        Ok(())
    }

    /// Here’s a similar procedure that returns a pointer to a rule node. This
    /// routine is called just after TeX has seen `\hrule` or `\vrule`;
    /// therefore [`cur_cmd`] will be either [`hrule`] or [`vrule`]. The idea is to store
    /// the default rule dimensions in the node, then to override them if
    /// ‘[`height`]’ or ‘[`width`]’ or ‘[`depth`]’ specifications are
    /// found (in any order).
    ///
    /// §466
    ///
    /// [`cur_cmd`]: field@crate::input::Input::cur_cmd
    /// [`depth`]: crate::memory::Memory::depth
    /// [`height`]: crate::memory::Memory::height
    /// [`hrule`]: crate::commands::HRULE
    /// [`vrule`]: crate::commands::VRULE
    /// [`width`]: crate::memory::Memory::width
    pub fn scan_rule_spec(&mut self) -> Result<Pointer, Exit> {
        let mut ret: Pointer = Pointer(0);
        let mut q: Pointer = Pointer(0);
        q = self.new_rule()?;
        if self.input.cur_cmd == VRULE {
            self.memory.set_width(q, DEFAULT_RULE);
        } else {
            self.memory.set_height(q, DEFAULT_RULE);
            self.memory.set_depth(q, Scaled(0));
        };
        'l21_loop: loop {
            if self.scan_keyword(StrNumber(731))? {
                self.scan_dimen(false, false, false)?;
                self.memory.set_width(q, Scaled(self.scanner.cur_val));
                continue 'l21_loop;
            }
            if self.scan_keyword(StrNumber(732))? {
                self.scan_dimen(false, false, false)?;
                self.memory.set_height(q, Scaled(self.scanner.cur_val));
                continue 'l21_loop;
            }
            if self.scan_keyword(StrNumber(733))? {
                self.scan_dimen(false, false, false)?;
                self.memory.set_depth(q, Scaled(self.scanner.cur_val));
                continue 'l21_loop;
            }
            ret = q;
            break 'l21_loop;
        };
        Ok(ret)
    }
}
