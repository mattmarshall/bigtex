//! Part 13: Routines that copy TeX material
//!
//! # §135
//!
//! We don’t copy spaces or tab marks into the beginning of a line. This
//! makes the test for empty lines in `finish_line` work.
//!
//! # §138
//!
//! When the comment has terminated abruptly due to an error, we output
//! enough right braces to keep TeX happy.
use super::*;
impl Weave {
    /// Copy TeX code until the next module begins.
    ///
    /// During phase two, we use the subroutines `copy_limbo`, `copy_TeX`, and
    /// `copy_comment` in place of the analogous `skip_limbo`, `skip_TeX`, and
    /// `skip_comment` that were used in phase one.
    ///
    /// The `copy_limbo` routine, for example, takes TeX material that is not
    /// part of any module and transcribes it almost verbatim to the output file.
    /// No ‘`@`’ signs should occur in such material except in ‘`@@`’
    /// pairs; such pairs are replaced by singletons.
    ///
    /// §132
    pub fn copy_limbo(&mut self) {
        let mut c: i32 = 0;
        loop {
            if self.loc > self.limit {
                self.finish_line();
                self.get_line();
                if self.input_has_ended {
                    return;
                }
            } else {
                self.buffer[(self.limit + 1) as usize] = 64;
                while self.buffer[self.loc as usize] as i32 != 64 {
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = self
                        .buffer[self.loc as usize] as i32 as u8;
                    self.loc += 1;
                }
                if self.loc <= self.limit {
                    self.loc += 2;
                    c = self.buffer[(self.loc - 1) as usize] as i32;
                    if c == 32 || c == TAB_MARK || c == 42 {
                        return;
                    }
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = 64;
                    if c != 64 {
                        if !self.phase_one {
                            self.term_out.write_ln();
                            self.term_out
                                .write_text(b"! Double @ required outside of sections");
                            self.error();
                        }
                    }
                }
            };
        };
    }
    /// Copy pure TeX material.
    ///
    /// The `copy_TeX` routine processes the TeX code at the beginning of a
    /// module; for example, the words you are now reading were copied in this
    /// way. It returns the next control code or ‘`|`’ found in the input.
    ///
    /// §134
    pub fn copy_tex(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        'l30: loop {
            if self.loc > self.limit {
                self.finish_line();
                self.get_line();
                if self.input_has_ended {
                    c = NEW_MODULE;
                    break 'l30;
                }
            }
            self.buffer[(self.limit + 1) as usize] = 64;
            loop {
                c = self.buffer[self.loc as usize] as i32;
                self.loc += 1;
                if c == 124 {
                    break 'l30;
                }
                if c != 64 {
                    if self.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.out_ptr += 1;
                    self.out_buf[self.out_ptr as usize] = c as u8;
                    if self.out_ptr == 1 && (c == 32 || c == TAB_MARK) {
                        self.out_ptr -= 1;
                    }
                }
                if c == 64 {
                    break;
                }
            };
            if self.loc <= self.limit {
                c = self.control_code(self.buffer[self.loc as usize] as i32);
                self.loc += 1;
                break 'l30;
            }
        };
        ret = c;
        ret
    }
    /// Copies TeX code in comments.
    ///
    /// The `copy_comment` uses and returns a brace-balance value, following the
    /// conventions of `skip_comment` above. Instead of copying the TeX material
    /// into the output buffer, this procedure copies it into the token memory.
    /// The abbreviation `app_tok(t)` is used to append token `t` to the current
    /// token list, and it also makes sure that it is possible to append at least
    /// one further token without overflow.
    ///
    /// §136
    pub fn copy_comment(&mut self, mut bal: i32) -> i32 {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        'l30: loop {
            if self.loc > self.limit {
                self.get_line();
                if self.input_has_ended {
                    if !self.phase_one {
                        self.term_out.write_ln();
                        self.term_out.write_text(b"! Input ended in mid-comment");
                        self.error();
                    }
                    self.loc = 1;
                    if self.tok_ptr + 2 > MAX_TOKS {
                        self.term_out.write_ln();
                        self.term_out.write_text(b"! Sorry, ");
                        self.term_out.write_text(b"token");
                        self.term_out.write_text(b" capacity exceeded");
                        self.error();
                        self.history = FATAL_MESSAGE;
                        self.jump_out();
                    }
                    self.tok_mem[self.tok_ptr as usize] = 32;
                    self.tok_ptr += 1;
                    loop {
                        if self.tok_ptr + 2 > MAX_TOKS {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Sorry, ");
                            self.term_out.write_text(b"token");
                            self.term_out.write_text(b" capacity exceeded");
                            self.error();
                            self.history = FATAL_MESSAGE;
                            self.jump_out();
                        }
                        self.tok_mem[self.tok_ptr as usize] = 125;
                        self.tok_ptr += 1;
                        bal -= 1;
                        if bal == 0 {
                            break;
                        }
                    };
                    break 'l30;
                }
            }
            c = self.buffer[self.loc as usize] as i32;
            self.loc += 1;
            if c == 124 {
                break 'l30;
            }
            if self.tok_ptr + 2 > MAX_TOKS {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Sorry, ");
                self.term_out.write_text(b"token");
                self.term_out.write_text(b" capacity exceeded");
                self.error();
                self.history = FATAL_MESSAGE;
                self.jump_out();
            }
            self.tok_mem[self.tok_ptr as usize] = c as u16;
            self.tok_ptr += 1;
            if c == 64 {
                self.loc += 1;
                if self.buffer[(self.loc - 1) as usize] as i32 != 64 {
                    if !self.phase_one {
                        self.term_out.write_ln();
                        self.term_out.write_text(b"! Illegal use of @ in comment");
                        self.error();
                    }
                    self.loc -= 2;
                    self.tok_ptr -= 1;
                    if self.tok_ptr + 2 > MAX_TOKS {
                        self.term_out.write_ln();
                        self.term_out.write_text(b"! Sorry, ");
                        self.term_out.write_text(b"token");
                        self.term_out.write_text(b" capacity exceeded");
                        self.error();
                        self.history = FATAL_MESSAGE;
                        self.jump_out();
                    }
                    self.tok_mem[self.tok_ptr as usize] = 32;
                    self.tok_ptr += 1;
                    loop {
                        if self.tok_ptr + 2 > MAX_TOKS {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Sorry, ");
                            self.term_out.write_text(b"token");
                            self.term_out.write_text(b" capacity exceeded");
                            self.error();
                            self.history = FATAL_MESSAGE;
                            self.jump_out();
                        }
                        self.tok_mem[self.tok_ptr as usize] = 125;
                        self.tok_ptr += 1;
                        bal -= 1;
                        if bal == 0 {
                            break;
                        }
                    };
                    break 'l30;
                }
            } else if c == 92 && self.buffer[self.loc as usize] as i32 != 64 {
                if self.tok_ptr + 2 > MAX_TOKS {
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Sorry, ");
                    self.term_out.write_text(b"token");
                    self.term_out.write_text(b" capacity exceeded");
                    self.error();
                    self.history = FATAL_MESSAGE;
                    self.jump_out();
                }
                self.tok_mem[self.tok_ptr as usize] = self.buffer[self.loc as usize]
                    as i32 as u16;
                self.tok_ptr += 1;
                self.loc += 1;
            } else if c == 123 {
                bal += 1;
            } else if c == 125 {
                bal -= 1;
                if bal == 0 {
                    break 'l30;
                }
            }
        };
        ret = bal;
        ret
    }
}
