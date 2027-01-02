//! Tokens and replacement texts.
//!
//! Methods of [`Tangle`]:
//!
//! - [`store_two_bytes`](crate::Tangle::store_two_bytes): Stores high byte, then low byte.
//!
//! # Tokens
//!
//! Part 8 of the book, §70 to §76.
//!
//! ## §70
//!
//! Replacement texts, which represent Pascal code in a compressed format,
//! appear in [`tok_mem`] as mentioned above. The codes in
//! these texts are called ‘tokens’; some tokens occupy two consecutive
//! eight-bit byte positions, and the others take just one byte.
//!
//! If `p>0` points to a replacement text, `tok_start[p]` is the [`tok_mem`] position
//! of the first eight-bit code of that text. If `text_link[p]=0`,
//! this is the replacement text for a macro, otherwise it is the replacement
//! text for a module. In the latter case `text_link[p]` is either equal to
//! `module_flag`, which means that there is no further text for this module, or
//! `text_link[p]` points to a
//! continuation of this replacement text; such links are created when
//! several modules have Pascal texts with the same name, and they also
//! tie together all the Pascal texts of unnamed modules.
//! The replacement text pointer for the first unnamed module
//! appears in `text_link[0]`, and the most recent such pointer is [`last_unnamed`].
//!
//! ## §72
//!
//! If the first byte of a token is less than 0o200, the token occupies a
//! single byte. Otherwise we make a sixteen-bit token by combining two consecutive
//! bytes `a` and `b`. If `0o200<=a<0o250`, then `(a-0o200)×2^8+b` points
//! to an identifier; if `0o250<=a<0o320`, then
//! `(a-0o250)×2^8+b` points to a module name; otherwise, i.e., if
//! `0o320<=a<0o400`, then `(a-0o320)×2^8+b` is the number of the module
//! in which the current replacement text appears.
//!
//! Codes less than 0o200 are 7-bit ASCII codes that represent themselves.
//! In particular, a single-character identifier like ‘`x`’ will be a one-byte
//! token, while all longer identifiers will occupy two bytes.
//!
//! Some of the 7-bit ASCII codes will not be present, however, so we can
//! use them for special purposes. The following symbolic names are used:
//!
//! - [`param`] denotes insertion of a parameter. This occurs only in
//! the replacement texts of parametric macros, outside of single-quoted strings
//! in those texts.
//!
//! - [`begin_comment`] denotes `@{`, which will become either
//! `{` or `[`.
//!
//! - [`end_comment`] denotes `@}`, which will become either
//! `}` or `]`.
//!
//! - [`octal`] denotes the `@'` that precedes an octal constant.
//!
//! - [`hex`] denotes the `@"` that precedes a hexadecimal constant.
//!
//! - [`check_sum`] denotes the `@$` that denotes the string pool
//! check sum.
//!
//! - [`join`] denotes the concatenation of adjacent items with no
//! space or line breaks allowed between them (the `@&` operation of `WEB`).
//!
//! - [`double_dot`] denotes ‘`..`’ in Pascal.
//!
//! - [`verbatim`] denotes the `@=` that begins a verbatim Pascal string.
//! The `@>` at the end of such a string is also denoted by [`verbatim`].
//!
//! - [`force_line`] denotes the `@\` that forces a new line in the
//! Pascal output.
//!
//! ## §74
//!
//! When `TANGLE` is being operated in debug mode, it has a procedure to display
//! a replacement text in symbolic form. This procedure has not been spruced up to
//! generate a real great format, but at least the results are not as bad as
//! a memory dump.
//!
//! [`begin_comment`]: crate::tokens::BEGIN_COMMENT
//! [`check_sum`]: crate::tokens::CHECK_SUM
//! [`double_dot`]: crate::tokens::DOUBLE_DOT
//! [`end_comment`]: crate::tokens::END_COMMENT
//! [`force_line`]: crate::tokens::FORCE_LINE
//! [`hex`]: crate::tokens::HEX
//! [`join`]: crate::tokens::JOIN
//! [`last_unnamed`]: field@crate::tokens::Tokens::last_unnamed
//! [`octal`]: crate::tokens::OCTAL
//! [`param`]: crate::tokens::PARAM
//! [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
//! [`verbatim`]: crate::tokens::VERBATIM

use crate::Tangle;
use crate::config::{FATAL_MESSAGE, MAX_TOKS};
use crate::errors::{Exit, jump_out};
use pascal_rt::boxed;

/// ASCII tab mark will not appear.
///
/// §72
pub const BEGIN_COMMENT: i32 = 9;

/// Will not be confused with right brace.
///
/// §72
pub const CHECK_SUM: i32 = 125;

/// ASCII space will not appear except in strings.
///
/// §72
pub const DOUBLE_DOT: i32 = 32;

/// ASCII line feed will not appear.
///
/// §72
pub const END_COMMENT: i32 = 10;

/// Extended ASCII beta should not appear.
///
/// §72
pub const FORCE_LINE: i32 = 3;

/// ASCII carriage return will not appear.
///
/// §72
pub const HEX: i32 = 13;

/// ASCII delete will not appear.
///
/// §72
pub const JOIN: i32 = 127;

/// ASCII form feed will not appear.
///
/// §72
pub const OCTAL: i32 = 12;

/// ASCII null code will not appear.
///
/// §72
pub const PARAM: i32 = 0;

/// Extended ASCII alpha should not appear.
///
/// §72
pub const VERBATIM: i32 = 2;

/// Tokens and replacement texts.
pub struct Tokens {
    /// Tokens.
    ///
    /// §38
    pub tok_mem: Box<[[u8; 65001]]>,
    /// Directory into [`tok_mem`].
    ///
    /// §38
    ///
    /// [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
    pub tok_start: Box<[u16]>,
    /// Relates replacement texts.
    ///
    /// §38
    pub text_link: Box<[u16]>,
    /// First unused position in [`tok_start`].
    ///
    /// §44
    ///
    /// [`tok_start`]: field@crate::tokens::Tokens::tok_start
    pub text_ptr: i32,
    /// First unused position in a given segment of [`tok_mem`].
    ///
    /// §44
    ///
    /// [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
    pub tok_ptr: Box<[u16]>,
    /// Current segment of [`tok_mem`].
    ///
    /// §44
    ///
    /// [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
    pub z: i32,
    /// Most recent replacement text of unnamed module.
    ///
    /// §70
    pub last_unnamed: i32,
}

impl Default for Tokens {
    fn default() -> Self {
        Tokens {
            tok_mem: boxed(3),
            tok_start: boxed(2001),
            text_link: boxed(2001),
            text_ptr: 0,
            tok_ptr: boxed(3),
            z: 0,
            last_unnamed: 0,
        }
    }
}

/// # Tokens and replacement texts
///
/// See [`tokens`](crate::tokens).
impl Tangle {
    /// Stores high byte, then low byte.
    ///
    /// The following procedure is used to enter a two-byte value into
    /// [`tok_mem`] when a replacement text is being generated.
    ///
    /// §73
    ///
    /// [`tok_mem`]: field@crate::tokens::Tokens::tok_mem
    pub fn store_two_bytes(&mut self, mut x: i32) -> Result<(), Exit> {
        if self.tokens.tok_ptr[self.tokens.z as usize] as i32 + 2 > MAX_TOKS {
            self.files.term_out.write_ln();
            self.files.term_out.write_text(b"! Sorry, ");
            self.files.term_out.write_text(b"token");
            self.files.term_out.write_text(b" capacity exceeded");
            self.error();
            self.errors.history = FATAL_MESSAGE;
            jump_out()?;
        }
        self
            .tokens
            .tok_mem[self.tokens.z
            as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32 as usize] = (x
            / 256) as u8;
        self
            .tokens
            .tok_mem[self.tokens.z
            as usize][(self.tokens.tok_ptr[self.tokens.z as usize] as i32 + 1)
            as usize] = (x % 256) as u8;
        self.tokens.tok_ptr[self.tokens.z as usize] = (self
            .tokens
            .tok_ptr[self.tokens.z as usize] as i32 + 2) as u16;
        Ok(())
    }
}
