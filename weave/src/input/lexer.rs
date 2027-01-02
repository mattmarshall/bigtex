//! Getting the next token.
//!
//! Methods of [`Weave`]:
//!
//! - [`get_next`](crate::Weave::get_next): Produces the next input token.
//!
//! # Inputting the next token
//!
//! Part 10 of the book, §93 to §107.
//!
//! ## §93
//!
//! As stated above, `WEAVE`’s most interesting lexical scanning routine is the
//! [`get_next`] function that inputs the next token of Pascal input. However,
//! [`get_next`] is not especially complicated.
//!
//! The result of [`get_next`] is either an ASCII code for some special character,
//! or it is a special code representing a pair of characters (e.g., ‘`:=`’
//! or ‘`..`’), or it is the numeric value computed by the [`control_code`]
//! procedure, or it is one of the following special codes:
//!
//! - [`exponent`]: The ‘`E`’ in a real constant.
//!
//! - [`identifier`]: In this case the global variables [`id_first`]
//! and [`id_loc`] will have been set to the appropriate values needed by the
//! [`id_lookup`] routine.
//!
//! - [`string`]: In this case the global variables [`id_first`] and
//! [`id_loc`] will have been set to the beginning and ending-plus-one locations
//! in the buffer.  The string ends with the first reappearance of its initial
//! delimiter; thus, for example,
//!
//! ~~~text
//! 'This isn''t a single string'
//! ~~~
//!
//! will be treated as two consecutive strings, the first being `'This isn'`.
//!
//! Furthermore, some of the control codes cause
//! [`get_next`] to take additional actions:
//!
//! - [`xref_roman`], [`xref_wildcard`],
//! [`xref_typewriter`], `TeX_string`: The values of
//! [`id_first`] and [`id_loc`] will be set so that the string in question appears
//! in `buffer[id_first..(id_loc-1)]`.
//!
//! - [`module_name`]: In this case the global variable [`cur_module`] will
//! point to the [`byte_start`] entry for the module name that has just been scanned.
//!
//! If [`get_next`] sees ‘`@!`’ or ‘`@?`’,
//! it sets [`xref_switch`] to [`def_flag`] or zero and goes on to the next token.
//!
//! A global variable called [`scanning_hex`] is set `true` during the time that
//! the letters `A` through `F` should be treated as if they were digits.
//!
//! ## §97
//!
//! Note that the following code substitutes `@{` and `@}` for the
//! respective combinations ‘`(*`’ and ‘`*)`’. Explicit braces should be used
//! for TeX comments in Pascal text.
//!
//! ## §99
//!
//! A string that starts and ends with single or double quote marks is
//! scanned by the following piece of the program.
//!
//! ## §100
//!
//! After an `@` sign has been scanned, the next character tells us
//! whether there is more work to do.
//!
//! ## §101
//!
//! The occurrence of a module name sets [`xref_switch`] to zero,
//! because the module name might (for example) follow `var`.
//!
//! ## §102
//!
//! Module names are placed into the [`mod_text`] array with consecutive spaces,
//! tabs, and carriage-returns replaced by single spaces. There will be no
//! spaces at the beginning or the end. (We set `mod_text[0]:=" "` to facilitate
//! this, since the [`mod_lookup`] routine uses `mod_text[1]` as the first
//! character of the name.)
//!
//! ## §107
//!
//! A verbatim Pascal string will be treated like ordinary strings, but
//! with no surrounding delimiters.  At the present point in the program we
//! have `buffer[loc-1]=verbatim`; we must set [`id_first`] to the beginning
//! of the string itself, and [`id_loc`] to its ending-plus-one location in the
//! buffer.  We also set [`loc`] to the position just after the ending delimiter.
//!
//! [`byte_start`]: field@crate::names::Names::byte_start
//! [`control_code`]: crate::Weave::control_code
//! [`cur_module`]: field@crate::input::lexer::Lexer::cur_module
//! [`def_flag`]: crate::names::DEF_FLAG
//! [`exponent`]: crate::input::lexer::EXPONENT
//! [`get_next`]: crate::Weave::get_next
//! [`id_first`]: field@crate::names::identifiers::Identifiers::id_first
//! [`id_loc`]: field@crate::names::identifiers::Identifiers::id_loc
//! [`id_lookup`]: crate::Weave::id_lookup
//! [`identifier`]: crate::input::lexer::IDENTIFIER
//! [`loc`]: field@crate::input::Input::loc
//! [`mod_lookup`]: crate::Weave::mod_lookup
//! [`mod_text`]: field@crate::names::modules::ModuleNames::mod_text
//! [`module_name`]: crate::input::MODULE_NAME
//! [`scanning_hex`]: field@crate::input::lexer::Lexer::scanning_hex
//! [`string`]: crate::input::lexer::STRING
//! [`xref_roman`]: crate::input::XREF_ROMAN
//! [`xref_switch`]: field@crate::names::Names::xref_switch
//! [`xref_typewriter`]: crate::input::XREF_TYPEWRITER
//! [`xref_wildcard`]: crate::input::XREF_WILDCARD

use crate::Weave;
use crate::config::{HARMLESS_MESSAGE, LONGEST_NAME, SPOTLESS};
use crate::chars::{
    EQUIVALENCE_SIGN, GREATER_OR_EQUAL, LEFT_ARROW, LESS_OR_EQUAL, NOT_EQUAL, TAB_MARK,
};
use crate::names::{DEF_FLAG, NamePointer};
use crate::input::{
    BEGIN_COMMENT, DOUBLE_DOT, END_COMMENT, HEX, MODULE_NAME, NEW_MODULE, NO_UNDERLINE, TEX_STRING,
    UNDERLINE, VERBATIM, XREF_ROMAN,
};
use crate::phases::one::NextControl;
use crate::parser::scraps::Exit;

/// `E` or `e` following a digit.
///
/// §93
pub const EXPONENT: NextControl = NextControl(128);

/// Pascal identifier or reserved word.
///
/// §93
pub const IDENTIFIER: NextControl = NextControl(130);

/// Pascal string or `WEB` precomputed string.
///
/// §93
pub const STRING: NextControl = NextControl(129);

/// Getting the next token.
pub struct Lexer {
    /// Name of module just scanned.
    ///
    /// §93
    pub cur_module: NamePointer,
    /// Are we scanning a hexadecimal constant?
    ///
    /// §93
    pub scanning_hex: bool,
}

impl Default for Lexer {
    fn default() -> Self {
        Lexer {
            cur_module: NamePointer(0),
            scanning_hex: false,
        }
    }
}

/// # Getting the next token
///
/// See [`input::lexer`](crate::input::lexer).
impl Weave {
    /// Produces the next input token.
    ///
    /// As one might expect, `get_next` consists mostly of a big switch
    /// that branches to the various special cases that can arise.
    ///
    /// §95
    pub fn get_next(&mut self) -> Result<NextControl, Exit> {
        let mut ret: NextControl = NextControl(0);
        let mut c: NextControl = NextControl(0);
        let mut d: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        'l31: {
            'l20_loop: loop {
                if self.input.loc > self.input.limit {
                    self.get_line();
                    if self.input.input_has_ended {
                        c = NextControl(NEW_MODULE);
                        break 'l31;
                    }
                }
                c = NextControl(self.files.buffer[self.input.loc as usize] as i32);
                self.input.loc += 1;
                if self.lexer.scanning_hex {
                    if c >= 48 && c <= 57 || c >= 65 && c <= 70 {
                        break 'l31;
                    } else {
                        self.lexer.scanning_hex = false;
                    };
                }
                match c {
                    NextControl(65)
                    | NextControl(66)
                    | NextControl(67)
                    | NextControl(68)
                    | NextControl(69)
                    | NextControl(70)
                    | NextControl(71)
                    | NextControl(72)
                    | NextControl(73)
                    | NextControl(74)
                    | NextControl(75)
                    | NextControl(76)
                    | NextControl(77)
                    | NextControl(78)
                    | NextControl(79)
                    | NextControl(80)
                    | NextControl(81)
                    | NextControl(82)
                    | NextControl(83)
                    | NextControl(84)
                    | NextControl(85)
                    | NextControl(86)
                    | NextControl(87)
                    | NextControl(88)
                    | NextControl(89)
                    | NextControl(90)
                    | NextControl(97)
                    | NextControl(98)
                    | NextControl(99)
                    | NextControl(100)
                    | NextControl(101)
                    | NextControl(102)
                    | NextControl(103)
                    | NextControl(104)
                    | NextControl(105)
                    | NextControl(106)
                    | NextControl(107)
                    | NextControl(108)
                    | NextControl(109)
                    | NextControl(110)
                    | NextControl(111)
                    | NextControl(112)
                    | NextControl(113)
                    | NextControl(114)
                    | NextControl(115)
                    | NextControl(116)
                    | NextControl(117)
                    | NextControl(118)
                    | NextControl(119)
                    | NextControl(120)
                    | NextControl(121)
                    | NextControl(122) => {
                        if (c == 69 || c == 101) && self.input.loc > 1 {
                            if self.files.buffer[(self.input.loc - 2) as usize] as i32
                                <= 57
                                && self.files.buffer[(self.input.loc - 2) as usize] as i32
                                    >= 48
                            {
                                c = EXPONENT;
                            }
                        }
                        if c != EXPONENT {
                            self.input.loc -= 1;
                            self.identifiers.id_first = self.input.loc;
                            loop {
                                self.input.loc += 1;
                                d = self.files.buffer[self.input.loc as usize] as i32;
                                if (d < 48 || d > 57 && d < 65 || d > 90 && d < 97
                                    || d > 122) && d != 95
                                {
                                    break;
                                }
                            };
                            c = IDENTIFIER;
                            self.identifiers.id_loc = self.input.loc;
                        }
                    }
                    NextControl(39) | NextControl(34) => {
                        self.identifiers.id_first = self.input.loc - 1;
                        loop {
                            d = self.files.buffer[self.input.loc as usize] as i32;
                            self.input.loc += 1;
                            if self.input.loc > self.input.limit {
                                if !self.errors.phase_one {
                                    self.files.term_out.write_ln();
                                    self.files
                                        .term_out
                                        .write_text(b"! String constant didn't end");
                                    self.error();
                                }
                                self.input.loc = self.input.limit;
                                d = c.0;
                            }
                            if d == c.0 {
                                break;
                            }
                        };
                        self.identifiers.id_loc = self.input.loc;
                        c = STRING;
                    }
                    NextControl(64) => {
                        c = self
                            .control_code(
                                self.files.buffer[self.input.loc as usize] as i32,
                            );
                        self.input.loc += 1;
                        if c == UNDERLINE {
                            self.names.xref_switch = DEF_FLAG;
                            continue 'l20_loop;
                        } else if c == NO_UNDERLINE {
                            self.names.xref_switch = 0;
                            continue 'l20_loop;
                        } else if c <= TEX_STRING && c >= XREF_ROMAN {
                            self.identifiers.id_first = self.input.loc;
                            self.files.buffer[(self.input.limit + 1) as usize] = 64;
                            while self.files.buffer[self.input.loc as usize] as i32 != 64
                            {
                                self.input.loc += 1;
                            }
                            self.identifiers.id_loc = self.input.loc;
                            if self.input.loc > self.input.limit {
                                if !self.errors.phase_one {
                                    self.files.term_out.write_ln();
                                    self.files
                                        .term_out
                                        .write_text(b"! Control text didn't end");
                                    self.error();
                                }
                                self.input.loc = self.input.limit;
                            } else {
                                self.input.loc += 2;
                                if self.files.buffer[(self.input.loc - 1) as usize] as i32
                                    != 62
                                {
                                    if !self.errors.phase_one {
                                        self.files.term_out.write_ln();
                                        self.files
                                            .term_out
                                            .write_text(
                                                b"! Control codes are forbidden in control text",
                                            );
                                        self.error();
                                    }
                                }
                            };
                        } else if c == HEX {
                            self.lexer.scanning_hex = true;
                        } else if c == MODULE_NAME {
                            k = 0;
                            'l30: loop {
                                if self.input.loc > self.input.limit {
                                    self.get_line();
                                    if self.input.input_has_ended {
                                        if !self.errors.phase_one {
                                            self.files.term_out.write_ln();
                                            self.files
                                                .term_out
                                                .write_text(b"! Input ended in section name");
                                            self.error();
                                        }
                                        self.input.loc = 1;
                                        break 'l30;
                                    }
                                }
                                d = self.files.buffer[self.input.loc as usize] as i32;
                                if d == 64 {
                                    d = self.files.buffer[(self.input.loc + 1) as usize] as i32;
                                    if d == 62 {
                                        self.input.loc += 2;
                                        break 'l30;
                                    }
                                    if d == 32 || d == TAB_MARK || d == 42 {
                                        if !self.errors.phase_one {
                                            self.files.term_out.write_ln();
                                            self.files
                                                .term_out
                                                .write_text(b"! Section name didn't end");
                                            self.error();
                                        }
                                        break 'l30;
                                    }
                                    k += 1;
                                    self.module_names.mod_text[k as usize] = 64;
                                    self.input.loc += 1;
                                }
                                self.input.loc += 1;
                                if k < LONGEST_NAME - 1 {
                                    k += 1;
                                }
                                if d == 32 || d == TAB_MARK {
                                    d = 32;
                                    if self.module_names.mod_text[(k - 1) as usize] as i32 == 32
                                    {
                                        k -= 1;
                                    }
                                }
                                self.module_names.mod_text[k as usize] = d as u8;
                            };
                            if k >= LONGEST_NAME - 2 {
                                self.files.term_out.write_ln();
                                self.files
                                    .term_out
                                    .write_text(b"! Section name too long: ");
                                for i0 in 1..=25 {
                                    j = i0;
                                    self.files
                                        .term_out
                                        .write_char(
                                            self
                                                .chars
                                                .xchr[self.module_names.mod_text[j as usize] as i32
                                                as usize],
                                        );
                                }
                                self.files.term_out.write_text(b"...");
                                if self.errors.history == SPOTLESS {
                                    self.errors.history = HARMLESS_MESSAGE;
                                }
                            }
                            if self.module_names.mod_text[k as usize] as i32 == 32
                                && k > 0
                            {
                                k -= 1;
                            }
                            if k > 3 {
                                if self.module_names.mod_text[k as usize] as i32 == 46
                                    && self.module_names.mod_text[(k - 1) as usize] as i32 == 46
                                    && self.module_names.mod_text[(k - 2) as usize] as i32 == 46
                                {
                                    self.lexer.cur_module = self.prefix_lookup(k - 3);
                                } else {
                                    self.lexer.cur_module = self.mod_lookup(k)?;
                                };
                            } else {
                                self.lexer.cur_module = self.mod_lookup(k)?;
                            };
                            self.names.xref_switch = 0;
                        } else if c == VERBATIM {
                            self.identifiers.id_first = self.input.loc;
                            self.input.loc += 1;
                            self.files.buffer[(self.input.limit + 1) as usize] = 64;
                            self.files.buffer[(self.input.limit + 2) as usize] = 62;
                            while self.files.buffer[self.input.loc as usize] as i32 != 64
                                || self.files.buffer[(self.input.loc + 1) as usize] as i32
                                    != 62
                            {
                                self.input.loc += 1;
                            }
                            if self.input.loc >= self.input.limit {
                                if !self.errors.phase_one {
                                    self.files.term_out.write_ln();
                                    self.files
                                        .term_out
                                        .write_text(b"! Verbatim string didn't end");
                                    self.error();
                                }
                            }
                            self.identifiers.id_loc = self.input.loc;
                            self.input.loc += 2;
                        }
                    }
                    NextControl(46) => {
                        if self.files.buffer[self.input.loc as usize] as i32 == 46 {
                            if self.input.loc <= self.input.limit {
                                c = DOUBLE_DOT;
                                self.input.loc += 1;
                            }
                        } else if self.files.buffer[self.input.loc as usize] as i32 == 41
                        {
                            if self.input.loc <= self.input.limit {
                                c = NextControl(93);
                                self.input.loc += 1;
                            }
                        }
                    }
                    NextControl(58) => {
                        if self.files.buffer[self.input.loc as usize] as i32 == 61 {
                            if self.input.loc <= self.input.limit {
                                c = LEFT_ARROW;
                                self.input.loc += 1;
                            }
                        }
                    }
                    NextControl(61) => {
                        if self.files.buffer[self.input.loc as usize] as i32 == 61 {
                            if self.input.loc <= self.input.limit {
                                c = EQUIVALENCE_SIGN;
                                self.input.loc += 1;
                            }
                        }
                    }
                    NextControl(62) => {
                        if self.files.buffer[self.input.loc as usize] as i32 == 61 {
                            if self.input.loc <= self.input.limit {
                                c = GREATER_OR_EQUAL;
                                self.input.loc += 1;
                            }
                        }
                    }
                    NextControl(60) => {
                        if self.files.buffer[self.input.loc as usize] as i32 == 61 {
                            if self.input.loc <= self.input.limit {
                                c = LESS_OR_EQUAL;
                                self.input.loc += 1;
                            }
                        } else if self.files.buffer[self.input.loc as usize] as i32 == 62
                        {
                            if self.input.loc <= self.input.limit {
                                c = NOT_EQUAL;
                                self.input.loc += 1;
                            }
                        }
                    }
                    NextControl(40) => {
                        if self.files.buffer[self.input.loc as usize] as i32 == 42 {
                            if self.input.loc <= self.input.limit {
                                c = BEGIN_COMMENT;
                                self.input.loc += 1;
                            }
                        } else if self.files.buffer[self.input.loc as usize] as i32 == 46
                        {
                            if self.input.loc <= self.input.limit {
                                c = NextControl(91);
                                self.input.loc += 1;
                            }
                        }
                    }
                    NextControl(42) => {
                        if self.files.buffer[self.input.loc as usize] as i32 == 41 {
                            if self.input.loc <= self.input.limit {
                                c = END_COMMENT;
                                self.input.loc += 1;
                            }
                        }
                    }
                    NextControl(32) | NextControl(TAB_MARK) => {
                        continue 'l20_loop;
                    }
                    NextControl(125) => {
                        if !self.errors.phase_one {
                            self.files.term_out.write_ln();
                            self.files.term_out.write_text(b"! Extra }");
                            self.error();
                        }
                        continue 'l20_loop;
                    }
                    _ => {
                        if c >= 128 {
                            continue 'l20_loop;
                        }
                    }
                };
                break 'l20_loop;
            };
        };
        ret = c;
        Ok(ret)
    }
}
