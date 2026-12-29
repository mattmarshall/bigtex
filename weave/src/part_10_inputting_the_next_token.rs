//! Part 10: Inputting the next token
//!
//! # §93
//!
//! As stated above, `WEAVE`’s most interesting lexical scanning routine is the
//! `get_next` function that inputs the next token of Pascal input. However,
//! `get_next` is not especially complicated.
//!
//! The result of `get_next` is either an ASCII code for some special character,
//! or it is a special code representing a pair of characters (e.g., ‘`:=`’
//! or ‘`..`’), or it is the numeric value computed by the `control_code`
//! procedure, or it is one of the following special codes:
//!
//! - `exponent`: The ‘`E`’ in a real constant.
//!
//! - `identifier`: In this case the global variables `id_first`
//! and `id_loc` will have been set to the appropriate values needed by the
//! `id_lookup` routine.
//!
//! - `string`: In this case the global variables `id_first` and
//! `id_loc` will have been set to the beginning and ending-plus-one locations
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
//! `get_next` to take additional actions:
//!
//! - `xref_roman`, `xref_wildcard`,
//! `xref_typewriter`, `TeX_string`: The values of
//! `id_first` and `id_loc` will be set so that the string in question appears
//! in `buffer[id_first..(id_loc-1)]`.
//!
//! - `module_name`: In this case the global variable `cur_module` will
//! point to the `byte_start` entry for the module name that has just been scanned.
//!
//! If `get_next` sees ‘`@!`’ or ‘`@?`’,
//! it sets `xref_switch` to `def_flag` or zero and goes on to the next token.
//!
//! A global variable called `scanning_hex` is set `true` during the time that
//! the letters `A` through `F` should be treated as if they were digits.
//!
//! # §97
//!
//! Note that the following code substitutes `@{` and `@}` for the
//! respective combinations ‘`(*`’ and ‘`*)`’. Explicit braces should be used
//! for TeX comments in Pascal text.
//!
//! # §99
//!
//! A string that starts and ends with single or double quote marks is
//! scanned by the following piece of the program.
//!
//! # §100
//!
//! After an `@` sign has been scanned, the next character tells us
//! whether there is more work to do.
//!
//! # §101
//!
//! The occurrence of a module name sets `xref_switch` to zero,
//! because the module name might (for example) follow `var`.
//!
//! # §102
//!
//! Module names are placed into the `mod_text` array with consecutive spaces,
//! tabs, and carriage-returns replaced by single spaces. There will be no
//! spaces at the beginning or the end. (We set `mod_text[0]:=" "` to facilitate
//! this, since the `mod_lookup` routine uses `mod_text[1]` as the first
//! character of the name.)
//!
//! # §107
//!
//! A verbatim Pascal string will be treated like ordinary strings, but
//! with no surrounding delimiters.  At the present point in the program we
//! have `buffer[loc-1]=verbatim`; we must set `id_first` to the beginning
//! of the string itself, and `id_loc` to its ending-plus-one location in the
//! buffer.  We also set `loc` to the position just after the ending delimiter.
use super::*;
/// `E` or `e` following a digit.
///
/// §93
pub const EXPONENT: i32 = 128;
/// Pascal identifier or reserved word.
///
/// §93
pub const IDENTIFIER: i32 = 130;
/// Pascal string or `WEB` precomputed string.
///
/// §93
pub const STRING: i32 = 129;
impl Weave {
    /// Produces the next input token.
    ///
    /// As one might expect, `get_next` consists mostly of a big switch
    /// that branches to the various special cases that can arise.
    ///
    /// §95
    pub fn get_next(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        let mut d: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        'l31: {
            'l20_loop: loop {
                if self.loc > self.limit {
                    self.get_line();
                    if self.input_has_ended {
                        c = NEW_MODULE;
                        break 'l31;
                    }
                }
                c = self.buffer[self.loc as usize] as i32;
                self.loc += 1;
                if self.scanning_hex {
                    if c >= 48 && c <= 57 || c >= 65 && c <= 70 {
                        break 'l31;
                    } else {
                        self.scanning_hex = false;
                    };
                }
                match c {
                    65 | 66 | 67 | 68 | 69 | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77
                    | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90
                    | 97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107
                    | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118
                    | 119 | 120 | 121 | 122 => {
                        if (c == 69 || c == 101) && self.loc > 1 {
                            if self.buffer[(self.loc - 2) as usize] as i32 <= 57
                                && self.buffer[(self.loc - 2) as usize] as i32 >= 48
                            {
                                c = EXPONENT;
                            }
                        }
                        if c != EXPONENT {
                            self.loc -= 1;
                            self.id_first = self.loc;
                            loop {
                                self.loc += 1;
                                d = self.buffer[self.loc as usize] as i32;
                                if (d < 48 || d > 57 && d < 65 || d > 90 && d < 97
                                    || d > 122) && d != 95
                                {
                                    break;
                                }
                            };
                            c = IDENTIFIER;
                            self.id_loc = self.loc;
                        }
                    }
                    39 | 34 => {
                        self.id_first = self.loc - 1;
                        loop {
                            d = self.buffer[self.loc as usize] as i32;
                            self.loc += 1;
                            if self.loc > self.limit {
                                if !self.phase_one {
                                    self.term_out.write_ln();
                                    self.term_out.write_text(b"! String constant didn't end");
                                    self.error();
                                }
                                self.loc = self.limit;
                                d = c;
                            }
                            if d == c {
                                break;
                            }
                        };
                        self.id_loc = self.loc;
                        c = STRING;
                    }
                    64 => {
                        c = self.control_code(self.buffer[self.loc as usize] as i32);
                        self.loc += 1;
                        if c == UNDERLINE {
                            self.xref_switch = DEF_FLAG;
                            continue 'l20_loop;
                        } else if c == NO_UNDERLINE {
                            self.xref_switch = 0;
                            continue 'l20_loop;
                        } else if c <= TEX_STRING && c >= XREF_ROMAN {
                            self.id_first = self.loc;
                            self.buffer[(self.limit + 1) as usize] = 64;
                            while self.buffer[self.loc as usize] as i32 != 64 {
                                self.loc += 1;
                            }
                            self.id_loc = self.loc;
                            if self.loc > self.limit {
                                if !self.phase_one {
                                    self.term_out.write_ln();
                                    self.term_out.write_text(b"! Control text didn't end");
                                    self.error();
                                }
                                self.loc = self.limit;
                            } else {
                                self.loc += 2;
                                if self.buffer[(self.loc - 1) as usize] as i32 != 62 {
                                    if !self.phase_one {
                                        self.term_out.write_ln();
                                        self.term_out
                                            .write_text(
                                                b"! Control codes are forbidden in control text",
                                            );
                                        self.error();
                                    }
                                }
                            };
                        } else if c == HEX {
                            self.scanning_hex = true;
                        } else if c == MODULE_NAME {
                            k = 0;
                            'l30: loop {
                                if self.loc > self.limit {
                                    self.get_line();
                                    if self.input_has_ended {
                                        if !self.phase_one {
                                            self.term_out.write_ln();
                                            self.term_out.write_text(b"! Input ended in section name");
                                            self.error();
                                        }
                                        self.loc = 1;
                                        break 'l30;
                                    }
                                }
                                d = self.buffer[self.loc as usize] as i32;
                                if d == 64 {
                                    d = self.buffer[(self.loc + 1) as usize] as i32;
                                    if d == 62 {
                                        self.loc += 2;
                                        break 'l30;
                                    }
                                    if d == 32 || d == TAB_MARK || d == 42 {
                                        if !self.phase_one {
                                            self.term_out.write_ln();
                                            self.term_out.write_text(b"! Section name didn't end");
                                            self.error();
                                        }
                                        break 'l30;
                                    }
                                    k += 1;
                                    self.mod_text[k as usize] = 64;
                                    self.loc += 1;
                                }
                                self.loc += 1;
                                if k < LONGEST_NAME - 1 {
                                    k += 1;
                                }
                                if d == 32 || d == TAB_MARK {
                                    d = 32;
                                    if self.mod_text[(k - 1) as usize] as i32 == 32 {
                                        k -= 1;
                                    }
                                }
                                self.mod_text[k as usize] = d as u8;
                            };
                            if k >= LONGEST_NAME - 2 {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! Section name too long: ");
                                for i0 in 1..=25 {
                                    j = i0;
                                    self.term_out
                                        .write_char(
                                            self.xchr[self.mod_text[j as usize] as i32 as usize],
                                        );
                                }
                                self.term_out.write_text(b"...");
                                if self.history == SPOTLESS {
                                    self.history = HARMLESS_MESSAGE;
                                }
                            }
                            if self.mod_text[k as usize] as i32 == 32 && k > 0 {
                                k -= 1;
                            }
                            if k > 3 {
                                if self.mod_text[k as usize] as i32 == 46
                                    && self.mod_text[(k - 1) as usize] as i32 == 46
                                    && self.mod_text[(k - 2) as usize] as i32 == 46
                                {
                                    self.cur_module = self.prefix_lookup(k - 3);
                                } else {
                                    self.cur_module = self.mod_lookup(k);
                                };
                            } else {
                                self.cur_module = self.mod_lookup(k);
                            };
                            self.xref_switch = 0;
                        } else if c == VERBATIM {
                            self.id_first = self.loc;
                            self.loc += 1;
                            self.buffer[(self.limit + 1) as usize] = 64;
                            self.buffer[(self.limit + 2) as usize] = 62;
                            while self.buffer[self.loc as usize] as i32 != 64
                                || self.buffer[(self.loc + 1) as usize] as i32 != 62
                            {
                                self.loc += 1;
                            }
                            if self.loc >= self.limit {
                                if !self.phase_one {
                                    self.term_out.write_ln();
                                    self.term_out.write_text(b"! Verbatim string didn't end");
                                    self.error();
                                }
                            }
                            self.id_loc = self.loc;
                            self.loc += 2;
                        }
                    }
                    46 => {
                        if self.buffer[self.loc as usize] as i32 == 46 {
                            if self.loc <= self.limit {
                                c = DOUBLE_DOT;
                                self.loc += 1;
                            }
                        } else if self.buffer[self.loc as usize] as i32 == 41 {
                            if self.loc <= self.limit {
                                c = 93;
                                self.loc += 1;
                            }
                        }
                    }
                    58 => {
                        if self.buffer[self.loc as usize] as i32 == 61 {
                            if self.loc <= self.limit {
                                c = LEFT_ARROW;
                                self.loc += 1;
                            }
                        }
                    }
                    61 => {
                        if self.buffer[self.loc as usize] as i32 == 61 {
                            if self.loc <= self.limit {
                                c = EQUIVALENCE_SIGN;
                                self.loc += 1;
                            }
                        }
                    }
                    62 => {
                        if self.buffer[self.loc as usize] as i32 == 61 {
                            if self.loc <= self.limit {
                                c = GREATER_OR_EQUAL;
                                self.loc += 1;
                            }
                        }
                    }
                    60 => {
                        if self.buffer[self.loc as usize] as i32 == 61 {
                            if self.loc <= self.limit {
                                c = LESS_OR_EQUAL;
                                self.loc += 1;
                            }
                        } else if self.buffer[self.loc as usize] as i32 == 62 {
                            if self.loc <= self.limit {
                                c = NOT_EQUAL;
                                self.loc += 1;
                            }
                        }
                    }
                    40 => {
                        if self.buffer[self.loc as usize] as i32 == 42 {
                            if self.loc <= self.limit {
                                c = BEGIN_COMMENT;
                                self.loc += 1;
                            }
                        } else if self.buffer[self.loc as usize] as i32 == 46 {
                            if self.loc <= self.limit {
                                c = 91;
                                self.loc += 1;
                            }
                        }
                    }
                    42 => {
                        if self.buffer[self.loc as usize] as i32 == 41 {
                            if self.loc <= self.limit {
                                c = END_COMMENT;
                                self.loc += 1;
                            }
                        }
                    }
                    32 | TAB_MARK => {
                        continue 'l20_loop;
                    }
                    125 => {
                        if !self.phase_one {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Extra }");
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
        ret
    }
}
