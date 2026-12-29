//! Part 13: Inputting the next token
//!
//! # §143
//!
//! As stated above, `TANGLE`’s most interesting input procedure is the
//! `get_next` routine that inputs the next token. However, the procedure
//! isn’t especially difficult.
//!
//! In most cases the tokens output by `get_next` have the form used in
//! replacement texts, except that two-byte tokens are not produced.
//! An identifier that isn’t one letter long is represented by the
//! output ‘`identifier`’, and in such a case the global variables
//! `id_first` and `id_loc` will have been set to the appropriate values
//! needed by the `id_lookup` procedure. A string that begins with a
//! double-quote is also considered an `identifier`, and in such a case
//! the global variable `double_chars` will also have been set appropriately.
//! Control codes produce the corresponding output of the `control_code`
//! function above; and if that code is `module_name`, the value of `cur_module`
//! will point to the `byte_start` entry for that module name.
//!
//! Another global variable, `scanning_hex`, is `true` during the time that
//! the letters `A` through `F` should be treated as if they were digits.
//!
//! # §147
//!
//! Note that the following code substitutes `@{` and `@}` for the
//! respective combinations ‘`(*`’ and ‘`*)`’. Explicit braces should be used
//! for TeX comments in Pascal text.
//!
//! # §148
//!
//! We have to look at the preceding character to make sure this isn’t part
//! of a real constant, before trying to find an identifier starting with
//! ‘`e`’ or ‘`E`’.
//!
//! # §149
//!
//! A string that starts and ends with double-quote marks is converted into
//! an identifier that behaves like a numeric macro by means of the following
//! piece of the program.
//!
//! # §150
//!
//! After an `@` sign has been scanned, the next character tells us
//! whether there is more work to do.
//!
//! # §152
//!
//! Module names are placed into the `mod_text` array with consecutive spaces,
//! tabs, and carriage-returns replaced by single spaces. There will be no
//! spaces at the beginning or the end. (We set `mod_text[0]:=" "` to facilitate
//! this, since the `mod_lookup` routine uses `mod_text[1]` as the first
//! character of the name.)
use super::*;
impl Tangle {
    /// Produces the next input token.
    ///
    /// At the top level, `get_next` is a multi-way switch based on the next
    /// character in the input buffer. A `new_module` code is inserted at the
    /// very end of the input file.
    ///
    /// §145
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
                        if (c == 101 || c == 69) && self.loc > 1 {
                            if self.buffer[(self.loc - 2) as usize] as i32 <= 57
                                && self.buffer[(self.loc - 2) as usize] as i32 >= 48
                            {
                                c = 0;
                            }
                        }
                        if c != 0 {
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
                            if self.loc > self.id_first + 1 {
                                c = IDENTIFIER;
                                self.id_loc = self.loc;
                            }
                        } else {
                            c = 69;
                        };
                    }
                    34 => {
                        self.double_chars = 0;
                        self.id_first = self.loc - 1;
                        loop {
                            d = self.buffer[self.loc as usize] as i32;
                            self.loc += 1;
                            if d == 34 || d == 64 {
                                if self.buffer[self.loc as usize] as i32 == d {
                                    self.loc += 1;
                                    d = 0;
                                    self.double_chars += 1;
                                } else if d == 64 {
                                    self.term_out.write_ln();
                                    self.term_out.write_text(b"! Double @ sign missing");
                                    self.error();
                                }
                            } else if self.loc > self.limit {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! String constant didn't end");
                                self.error();
                                d = 34;
                            }
                            if d == 34 {
                                break;
                            }
                        };
                        self.id_loc = self.loc - 1;
                        c = IDENTIFIER;
                    }
                    64 => {
                        c = self.control_code(self.buffer[self.loc as usize] as i32);
                        self.loc += 1;
                        if c == IGNORE {
                            continue 'l20_loop;
                        } else if c == HEX {
                            self.scanning_hex = true;
                        } else if c == MODULE_NAME {
                            k = 0;
                            'l30: loop {
                                if self.loc > self.limit {
                                    self.get_line();
                                    if self.input_has_ended {
                                        self.term_out.write_ln();
                                        self.term_out.write_text(b"! Input ended in section name");
                                        self.error();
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
                                        self.term_out.write_ln();
                                        self.term_out.write_text(b"! Section name didn't end");
                                        self.error();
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
                        } else if c == CONTROL_TEXT {
                            loop {
                                c = self.skip_ahead();
                                if c != 64 {
                                    break;
                                }
                            };
                            if self.buffer[(self.loc - 1) as usize] as i32 != 62 {
                                self.term_out.write_ln();
                                self.term_out
                                    .write_text(b"! Improper @ within control text");
                                self.error();
                            }
                            continue 'l20_loop;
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
                    123 => {
                        self.skip_comment();
                        continue 'l20_loop;
                    }
                    125 => {
                        self.term_out.write_ln();
                        self.term_out.write_text(b"! Extra }");
                        self.error();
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
