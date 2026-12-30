//! Scanning a macro definition.
//!
//! Methods of [`Tangle`]:
//!
//! - [`scan_repl`](crate::Tangle::scan_repl): Creates a replacement text.
//! - [`define_macro`](crate::Tangle::define_macro): The following procedure is used to define a simple or parametric macro, just after the ‘`==`’ of its definition has been scanned.
//!
//! # Scanning a macro definition
//!
//! Part 15 of the book, §163 to §170.
//!
//! ## §163
//!
//! The rules for generating the replacement texts corresponding to simple
//! macros, parametric macros, and Pascal texts of a module are almost
//! identical, so a single procedure is used for all three cases. The
//! differences are that
//!
//! - a) The sign `#` denotes a parameter only when it appears
//! outside of strings in a parametric macro; otherwise it stands for the
//! ASCII character `#`. (This is not used in standard Pascal, but some
//! Pascals allow, for example, ‘`/#`’ after a certain kind of file name.)
//!
//! - b)Module names are not allowed in simple macros or parametric macros;
//! in fact, the appearance of a module name terminates such macros and denotes
//! the name of the current module.
//!
//! - c)The symbols `@d` and `@f` and `@p` are not allowed after
//! module names, while they terminate macro definitions.
//!
//! ## §164
//!
//! Therefore there is a procedure [`scan_repl`] whose parameter `t` specifies
//! either [`simple`] or [`parametric`] or [`module_name`]. After [`scan_repl`] has
//! acted, [`cur_repl_text`] will point to the replacement text just generated, and
//! [`next_control`] will contain the control code that terminated the activity.
//!
//! [`cur_repl_text`]: field@crate::input::macros::Macros::cur_repl_text
//! [`module_name`]: crate::input::MODULE_NAME
//! [`next_control`]: field@crate::input::numeric::Numeric::next_control
//! [`parametric`]: crate::names::PARAMETRIC
//! [`scan_repl`]: crate::Tangle::scan_repl
//! [`simple`]: crate::names::SIMPLE

use crate::Tangle;
use crate::config::{FATAL_MESSAGE, MAX_TEXTS, MAX_TOKS};
use crate::errors::{Exit, jump_out};
use crate::names::{NORMAL, NamePointer, PARAMETRIC, ZZ};
use crate::tokens::{PARAM, VERBATIM};
use crate::output::stack::IDENTIFIER;
use crate::input::{BEGIN_PASCAL, DEFINITION, FORMAT, MODULE_NAME, NEW_MODULE};

/// Scanning a macro definition.
pub struct Macros {
    /// Replacement text formed by [`scan_repl`].
    ///
    /// §164
    ///
    /// [`scan_repl`]: crate::Tangle::scan_repl
    pub cur_repl_text: i32,
}

impl Default for Macros {
    fn default() -> Self {
        Macros { cur_repl_text: 0 }
    }
}

/// # Scanning a macro definition
///
/// See [`input::macros`](crate::input::macros).
impl Tangle {
    /// Creates a replacement text.
    ///
    /// §165
    pub fn scan_repl(&mut self, mut t: i32) -> Result<(), Exit> {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut bal: i32 = 0;
        bal = 0;
        'l30: loop {
            'l22_loop: loop {
                a = self.get_next()?;
                match a {
                    40 => {
                        bal += 1;
                    }
                    41 => {
                        if bal == 0 {
                            self.files.term_out.write_ln();
                            self.files.term_out.write_text(b"! Extra )");
                            self.error();
                        } else {
                            bal -= 1;
                        };
                    }
                    39 => {
                        b = 39;
                        'l31: loop {
                            if self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                == MAX_TOKS
                            {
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
                                as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                as usize] = b as u8;
                            self.tokens.tok_ptr[self.tokens.z as usize] = (self
                                .tokens
                                .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                            if b == 64 {
                                if self.files.buffer[self.input.loc as usize] as i32 == 64 {
                                    self.input.loc += 1;
                                } else {
                                    self.files.term_out.write_ln();
                                    self.files
                                        .term_out
                                        .write_text(b"! You should double @ signs in strings");
                                    self.error();
                                };
                            }
                            if self.input.loc == self.input.limit {
                                self.files.term_out.write_ln();
                                self.files.term_out.write_text(b"! String didn't end");
                                self.error();
                                self.files.buffer[self.input.loc as usize] = 39;
                                self.files.buffer[(self.input.loc + 1) as usize] = 0;
                            }
                            b = self.files.buffer[self.input.loc as usize] as i32;
                            self.input.loc += 1;
                            if b == 39 {
                                if self.files.buffer[self.input.loc as usize] as i32 != 39 {
                                    break 'l31;
                                } else {
                                    self.input.loc += 1;
                                    if self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                        == MAX_TOKS
                                    {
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
                                        as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                        as usize] = 39;
                                    self.tokens.tok_ptr[self.tokens.z as usize] = (self
                                        .tokens
                                        .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                                };
                            }
                        };
                    }
                    35 => {
                        if t == PARAMETRIC {
                            a = PARAM;
                        }
                    }
                    IDENTIFIER => {
                        a = self.id_lookup(NORMAL)?.0;
                        if self.tokens.tok_ptr[self.tokens.z as usize] as i32 == MAX_TOKS
                        {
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
                            as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                            as usize] = (a / 256 + 128) as u8;
                        self.tokens.tok_ptr[self.tokens.z as usize] = (self
                            .tokens
                            .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                        a = a % 256;
                    }
                    MODULE_NAME => {
                        if t != MODULE_NAME {
                            break 'l30;
                        } else {
                            if self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                == MAX_TOKS
                            {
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
                                as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                as usize] = (self.lexer.cur_module.0 / 256 + 168) as u8;
                            self.tokens.tok_ptr[self.tokens.z as usize] = (self
                                .tokens
                                .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                            a = self.lexer.cur_module.0 % 256;
                        };
                    }
                    VERBATIM => {
                        if self.tokens.tok_ptr[self.tokens.z as usize] as i32 == MAX_TOKS
                        {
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
                            as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                            as usize] = VERBATIM as u8;
                        self.tokens.tok_ptr[self.tokens.z as usize] = (self
                            .tokens
                            .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                        self.files.buffer[(self.input.limit + 1) as usize] = 64;
                        'l21_loop: loop {
                            if self.files.buffer[self.input.loc as usize] as i32 == 64 {
                                if self.input.loc < self.input.limit {
                                    if self.files.buffer[(self.input.loc + 1) as usize] as i32
                                        == 64
                                    {
                                        if self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                            == MAX_TOKS
                                        {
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
                                            as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                            as usize] = 64;
                                        self.tokens.tok_ptr[self.tokens.z as usize] = (self
                                            .tokens
                                            .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                                        self.input.loc += 2;
                                        continue 'l21_loop;
                                    }
                                }
                            } else {
                                if self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                    == MAX_TOKS
                                {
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
                                    as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                                    as usize] = self.files.buffer[self.input.loc as usize]
                                    as i32 as u8;
                                self.tokens.tok_ptr[self.tokens.z as usize] = (self
                                    .tokens
                                    .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                                self.input.loc += 1;
                                continue 'l21_loop;
                            };
                            if self.input.loc >= self.input.limit {
                                self.files.term_out.write_ln();
                                self.files
                                    .term_out
                                    .write_text(b"! Verbatim string didn't end");
                                self.error();
                            } else if self.files.buffer[(self.input.loc + 1) as usize]
                                as i32 != 62
                            {
                                self.files.term_out.write_ln();
                                self.files
                                    .term_out
                                    .write_text(
                                        b"! You should double @ signs in verbatim strings",
                                    );
                                self.error();
                            }
                            self.input.loc += 2;
                            break 'l21_loop;
                        };
                    }
                    DEFINITION | FORMAT | BEGIN_PASCAL => {
                        if t != MODULE_NAME {
                            break 'l30;
                        } else {
                            self.files.term_out.write_ln();
                            self.files.term_out.write_text(b"! @");
                            self.files
                                .term_out
                                .write_char(
                                    self
                                        .chars
                                        .xchr[self.files.buffer[(self.input.loc - 1) as usize]
                                        as i32 as usize],
                                );
                            self.files
                                .term_out
                                .write_text(b" is ignored in Pascal text");
                            self.error();
                            continue 'l22_loop;
                        };
                    }
                    NEW_MODULE => {
                        break 'l30;
                    }
                    _ => {}
                };
                if self.tokens.tok_ptr[self.tokens.z as usize] as i32 == MAX_TOKS {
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
                    as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                    as usize] = a as u8;
                self.tokens.tok_ptr[self.tokens.z as usize] = (self
                    .tokens
                    .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                break 'l22_loop;
            };
        };
        self.numeric.next_control = a;
        if bal > 0 {
            if bal == 1 {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Missing )");
                self.error();
            } else {
                self.files.term_out.write_ln();
                self.files.term_out.write_text(b"! Missing ");
                self.files.term_out.write_int(bal, 1);
                self.files.term_out.write_text(b" )'s");
                self.error();
            };
            while bal > 0 {
                if self.tokens.tok_ptr[self.tokens.z as usize] as i32 == MAX_TOKS {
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
                    as usize][self.tokens.tok_ptr[self.tokens.z as usize] as i32
                    as usize] = 41;
                self.tokens.tok_ptr[self.tokens.z as usize] = (self
                    .tokens
                    .tok_ptr[self.tokens.z as usize] as i32 + 1) as u16;
                bal -= 1;
            }
        }
        if self.tokens.text_ptr > MAX_TEXTS - ZZ {
            self.files.term_out.write_ln();
            self.files.term_out.write_text(b"! Sorry, ");
            self.files.term_out.write_text(b"text");
            self.files.term_out.write_text(b" capacity exceeded");
            self.error();
            self.errors.history = FATAL_MESSAGE;
            jump_out()?;
        }
        self.macros.cur_repl_text = self.tokens.text_ptr;
        self.tokens.tok_start[(self.tokens.text_ptr + ZZ) as usize] = self
            .tokens
            .tok_ptr[self.tokens.z as usize] as i32 as u16;
        self.tokens.text_ptr += 1;
        if self.tokens.z == 2 {
            self.tokens.z = 0;
        } else {
            self.tokens.z += 1;
        };
        Ok(())
    }

    /// The following procedure is used to define a simple or parametric macro,
    /// just after the ‘`==`’ of its definition has been scanned.
    ///
    /// §170
    pub fn define_macro(&mut self, mut t: i32) -> Result<(), Exit> {
        let mut p: NamePointer = NamePointer(0);
        p = self.id_lookup(t)?;
        self.scan_repl(t)?;
        self.names.equiv[p.index()] = self.macros.cur_repl_text as u16;
        self.tokens.text_link[self.macros.cur_repl_text as usize] = 0;
        Ok(())
    }
}
