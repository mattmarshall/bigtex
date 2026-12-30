//! Copying TeX material.
//!
//! Methods of [`Weave`]:
//!
//! - [`copy_limbo`](crate::Weave::copy_limbo): Copy TeX code until the next module begins.
//! - [`copy_tex`](crate::Weave::copy_tex): Copy pure TeX material.
//! - [`copy_comment`](crate::Weave::copy_comment): Copies TeX code in comments.
//!
//! # Routines that copy TeX material
//!
//! Part 13 of the book, §132 to §138.
//!
//! ## §135
//!
//! We don’t copy spaces or tab marks into the beginning of a line. This
//! makes the test for empty lines in [`finish_line`] work.
//!
//! ## §138
//!
//! When the comment has terminated abruptly due to an error, we output
//! enough right braces to keep TeX happy.
//!
//! [`finish_line`]: crate::Weave::finish_line

use crate::Weave;
use crate::config::{FATAL_MESSAGE, LINE_LENGTH, MAX_TOKS};
use crate::chars::TAB_MARK;
use crate::errors::jump_out;
use crate::input::NEW_MODULE;
use crate::parser::scraps::Exit;

/// # Copying TeX material
///
/// See [`output::copy`](crate::output::copy).
impl Weave {
    /// Copy TeX code until the next module begins.
    ///
    /// During phase two, we use the subroutines `copy_limbo`, `copy_TeX`, and
    /// [`copy_comment`] in place of the analogous [`skip_limbo`], `skip_TeX`, and
    /// [`skip_comment`] that were used in phase one.
    ///
    /// The `copy_limbo` routine, for example, takes TeX material that is not
    /// part of any module and transcribes it almost verbatim to the output file.
    /// No ‘`@`’ signs should occur in such material except in ‘`@@`’
    /// pairs; such pairs are replaced by singletons.
    ///
    /// §132
    ///
    /// [`copy_comment`]: crate::Weave::copy_comment
    /// [`skip_comment`]: crate::Weave::skip_comment
    /// [`skip_limbo`]: crate::Weave::skip_limbo
    pub fn copy_limbo(&mut self) {
        let mut c: i32 = 0;
        loop {
            if self.input.loc > self.input.limit {
                self.finish_line();
                self.get_line();
                if self.input.input_has_ended {
                    return;
                }
            } else {
                self.files.buffer[(self.input.limit + 1) as usize] = 64;
                while self.files.buffer[self.input.loc as usize] as i32 != 64 {
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = self
                        .files
                        .buffer[self.input.loc as usize] as i32 as u8;
                    self.input.loc += 1;
                }
                if self.input.loc <= self.input.limit {
                    self.input.loc += 2;
                    c = self.files.buffer[(self.input.loc - 1) as usize] as i32;
                    if c == 32 || c == TAB_MARK || c == 42 {
                        return;
                    }
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = 64;
                    if c != 64 {
                        if !self.errors.phase_one {
                            self.files.term_out.write_ln();
                            self.files
                                .term_out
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
            if self.input.loc > self.input.limit {
                self.finish_line();
                self.get_line();
                if self.input.input_has_ended {
                    c = NEW_MODULE;
                    break 'l30;
                }
            }
            self.files.buffer[(self.input.limit + 1) as usize] = 64;
            loop {
                c = self.files.buffer[self.input.loc as usize] as i32;
                self.input.loc += 1;
                if c == 124 {
                    break 'l30;
                }
                if c != 64 {
                    if self.output.out_ptr == LINE_LENGTH {
                        self.break_out();
                    }
                    self.output.out_ptr += 1;
                    self.output.out_buf[self.output.out_ptr as usize] = c as u8;
                    if self.output.out_ptr == 1 && (c == 32 || c == TAB_MARK) {
                        self.output.out_ptr -= 1;
                    }
                }
                if c == 64 {
                    break;
                }
            };
            if self.input.loc <= self.input.limit {
                c = self
                    .control_code(self.files.buffer[self.input.loc as usize] as i32)
                    .0;
                self.input.loc += 1;
                break 'l30;
            }
        };
        ret = c;
        ret
    }

    /// Copies TeX code in comments.
    ///
    /// The `copy_comment` uses and returns a brace-balance value, following the
    /// conventions of [`skip_comment`] above. Instead of copying the TeX material
    /// into the output buffer, this procedure copies it into the token memory.
    /// The abbreviation `app_tok(t)` is used to append token `t` to the current
    /// token list, and it also makes sure that it is possible to append at least
    /// one further token without overflow.
    ///
    /// §136
    ///
    /// [`skip_comment`]: crate::Weave::skip_comment
    pub fn copy_comment(&mut self, mut bal: i32) -> Result<i32, Exit> {
        let mut ret: i32 = 0;
        let mut c: i32 = 0;
        'l30: loop {
            if self.input.loc > self.input.limit {
                self.get_line();
                if self.input.input_has_ended {
                    if !self.errors.phase_one {
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"! Input ended in mid-comment");
                        self.error();
                    }
                    self.input.loc = 1;
                    if self.names.tok_ptr + 2 > MAX_TOKS {
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"! Sorry, ");
                        self.files.term_out.write_text(b"token");
                        self.files.term_out.write_text(b" capacity exceeded");
                        self.error();
                        self.errors.history = FATAL_MESSAGE;
                        jump_out()?;
                    }
                    self.names.tok_mem[self.names.tok_ptr as usize] = 32;
                    self.names.tok_ptr += 1;
                    loop {
                        if self.names.tok_ptr + 2 > MAX_TOKS {
                            self.files.term_out.write_ln();
                            self.files.term_out.write_text(b"! Sorry, ");
                            self.files.term_out.write_text(b"token");
                            self.files.term_out.write_text(b" capacity exceeded");
                            self.error();
                            self.errors.history = FATAL_MESSAGE;
                            jump_out()?;
                        }
                        self.names.tok_mem[self.names.tok_ptr as usize] = 125;
                        self.names.tok_ptr += 1;
                        bal -= 1;
                        if bal == 0 {
                            break;
                        }
                    };
                    break 'l30;
                }
            }
            c = self.files.buffer[self.input.loc as usize] as i32;
            self.input.loc += 1;
            if c == 124 {
                break 'l30;
            }
            if self.names.tok_ptr + 2 > MAX_TOKS {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Sorry, ");
                self.files.term_out.write_text(b"token");
                self.files.term_out.write_text(b" capacity exceeded");
                self.error();
                self.errors.history = FATAL_MESSAGE;
                jump_out()?;
            }
            self.names.tok_mem[self.names.tok_ptr as usize] = c as u16;
            self.names.tok_ptr += 1;
            if c == 64 {
                self.input.loc += 1;
                if self.files.buffer[(self.input.loc - 1) as usize] as i32 != 64 {
                    if !self.errors.phase_one {
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"! Illegal use of @ in comment");
                        self.error();
                    }
                    self.input.loc -= 2;
                    self.names.tok_ptr -= 1;
                    if self.names.tok_ptr + 2 > MAX_TOKS {
                        self.files.term_out.write_ln();
                        self.files.term_out.write_text(b"! Sorry, ");
                        self.files.term_out.write_text(b"token");
                        self.files.term_out.write_text(b" capacity exceeded");
                        self.error();
                        self.errors.history = FATAL_MESSAGE;
                        jump_out()?;
                    }
                    self.names.tok_mem[self.names.tok_ptr as usize] = 32;
                    self.names.tok_ptr += 1;
                    loop {
                        if self.names.tok_ptr + 2 > MAX_TOKS {
                            self.files.term_out.write_ln();
                            self.files.term_out.write_text(b"! Sorry, ");
                            self.files.term_out.write_text(b"token");
                            self.files.term_out.write_text(b" capacity exceeded");
                            self.error();
                            self.errors.history = FATAL_MESSAGE;
                            jump_out()?;
                        }
                        self.names.tok_mem[self.names.tok_ptr as usize] = 125;
                        self.names.tok_ptr += 1;
                        bal -= 1;
                        if bal == 0 {
                            break;
                        }
                    };
                    break 'l30;
                }
            } else if c == 92 && self.files.buffer[self.input.loc as usize] as i32 != 64
            {
                if self.names.tok_ptr + 2 > MAX_TOKS {
                    self.files.term_out.write_ln();
                    self.files.term_out.write_text(b"! Sorry, ");
                    self.files.term_out.write_text(b"token");
                    self.files.term_out.write_text(b" capacity exceeded");
                    self.error();
                    self.errors.history = FATAL_MESSAGE;
                    jump_out()?;
                }
                self.names.tok_mem[self.names.tok_ptr as usize] = self
                    .files
                    .buffer[self.input.loc as usize] as i32 as u16;
                self.names.tok_ptr += 1;
                self.input.loc += 1;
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
        Ok(ret)
    }
}
