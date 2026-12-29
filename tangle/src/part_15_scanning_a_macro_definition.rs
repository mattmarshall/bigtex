//! Part 15: Scanning a macro definition
//!
//! # §163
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
//! # §164
//!
//! Therefore there is a procedure `scan_repl` whose parameter `t` specifies
//! either `simple` or `parametric` or `module_name`. After `scan_repl` has
//! acted, `cur_repl_text` will point to the replacement text just generated, and
//! `next_control` will contain the control code that terminated the activity.
use super::*;
impl Tangle {
    /// Creates a replacement text.
    ///
    /// §165
    pub fn scan_repl(&mut self, mut t: i32) {
        let mut a: i32 = 0;
        let mut b: i32 = 0;
        let mut bal: i32 = 0;
        bal = 0;
        'l30: loop {
            'l22_loop: loop {
                a = self.get_next();
                match a {
                    40 => {
                        bal += 1;
                    }
                    41 => {
                        if bal == 0 {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Extra )");
                            self.error();
                        } else {
                            bal -= 1;
                        };
                    }
                    39 => {
                        b = 39;
                        'l31: loop {
                            if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! Sorry, ");
                                self.term_out.write_text(b"token");
                                self.term_out.write_text(b" capacity exceeded");
                                self.error();
                                self.history = FATAL_MESSAGE;
                                self.jump_out();
                            }
                            self
                                .tok_mem[self.z
                                as usize][self.tok_ptr[self.z as usize] as i32 as usize] = b
                                as u8;
                            self.tok_ptr[self.z as usize] = (self
                                .tok_ptr[self.z as usize] as i32 + 1) as u16;
                            if b == 64 {
                                if self.buffer[self.loc as usize] as i32 == 64 {
                                    self.loc += 1;
                                } else {
                                    self.term_out.write_ln();
                                    self.term_out
                                        .write_text(b"! You should double @ signs in strings");
                                    self.error();
                                };
                            }
                            if self.loc == self.limit {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! String didn't end");
                                self.error();
                                self.buffer[self.loc as usize] = 39;
                                self.buffer[(self.loc + 1) as usize] = 0;
                            }
                            b = self.buffer[self.loc as usize] as i32;
                            self.loc += 1;
                            if b == 39 {
                                if self.buffer[self.loc as usize] as i32 != 39 {
                                    break 'l31;
                                } else {
                                    self.loc += 1;
                                    if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                                        self.term_out.write_ln();
                                        self.term_out.write_text(b"! Sorry, ");
                                        self.term_out.write_text(b"token");
                                        self.term_out.write_text(b" capacity exceeded");
                                        self.error();
                                        self.history = FATAL_MESSAGE;
                                        self.jump_out();
                                    }
                                    self
                                        .tok_mem[self.z
                                        as usize][self.tok_ptr[self.z as usize] as i32 as usize] = 39;
                                    self.tok_ptr[self.z as usize] = (self
                                        .tok_ptr[self.z as usize] as i32 + 1) as u16;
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
                        a = self.id_lookup(NORMAL);
                        if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Sorry, ");
                            self.term_out.write_text(b"token");
                            self.term_out.write_text(b" capacity exceeded");
                            self.error();
                            self.history = FATAL_MESSAGE;
                            self.jump_out();
                        }
                        self
                            .tok_mem[self.z
                            as usize][self.tok_ptr[self.z as usize] as i32 as usize] = (a
                            / 256 + 128) as u8;
                        self.tok_ptr[self.z as usize] = (self
                            .tok_ptr[self.z as usize] as i32 + 1) as u16;
                        a = a % 256;
                    }
                    MODULE_NAME => {
                        if t != MODULE_NAME {
                            break 'l30;
                        } else {
                            if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! Sorry, ");
                                self.term_out.write_text(b"token");
                                self.term_out.write_text(b" capacity exceeded");
                                self.error();
                                self.history = FATAL_MESSAGE;
                                self.jump_out();
                            }
                            self
                                .tok_mem[self.z
                                as usize][self.tok_ptr[self.z as usize] as i32 as usize] = (self
                                .cur_module / 256 + 168) as u8;
                            self.tok_ptr[self.z as usize] = (self
                                .tok_ptr[self.z as usize] as i32 + 1) as u16;
                            a = self.cur_module % 256;
                        };
                    }
                    VERBATIM => {
                        if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! Sorry, ");
                            self.term_out.write_text(b"token");
                            self.term_out.write_text(b" capacity exceeded");
                            self.error();
                            self.history = FATAL_MESSAGE;
                            self.jump_out();
                        }
                        self
                            .tok_mem[self.z
                            as usize][self.tok_ptr[self.z as usize] as i32 as usize] = VERBATIM
                            as u8;
                        self.tok_ptr[self.z as usize] = (self
                            .tok_ptr[self.z as usize] as i32 + 1) as u16;
                        self.buffer[(self.limit + 1) as usize] = 64;
                        'l21_loop: loop {
                            if self.buffer[self.loc as usize] as i32 == 64 {
                                if self.loc < self.limit {
                                    if self.buffer[(self.loc + 1) as usize] as i32 == 64 {
                                        if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                                            self.term_out.write_ln();
                                            self.term_out.write_text(b"! Sorry, ");
                                            self.term_out.write_text(b"token");
                                            self.term_out.write_text(b" capacity exceeded");
                                            self.error();
                                            self.history = FATAL_MESSAGE;
                                            self.jump_out();
                                        }
                                        self
                                            .tok_mem[self.z
                                            as usize][self.tok_ptr[self.z as usize] as i32 as usize] = 64;
                                        self.tok_ptr[self.z as usize] = (self
                                            .tok_ptr[self.z as usize] as i32 + 1) as u16;
                                        self.loc += 2;
                                        continue 'l21_loop;
                                    }
                                }
                            } else {
                                if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                                    self.term_out.write_ln();
                                    self.term_out.write_text(b"! Sorry, ");
                                    self.term_out.write_text(b"token");
                                    self.term_out.write_text(b" capacity exceeded");
                                    self.error();
                                    self.history = FATAL_MESSAGE;
                                    self.jump_out();
                                }
                                self
                                    .tok_mem[self.z
                                    as usize][self.tok_ptr[self.z as usize] as i32 as usize] = self
                                    .buffer[self.loc as usize] as i32 as u8;
                                self.tok_ptr[self.z as usize] = (self
                                    .tok_ptr[self.z as usize] as i32 + 1) as u16;
                                self.loc += 1;
                                continue 'l21_loop;
                            };
                            if self.loc >= self.limit {
                                self.term_out.write_ln();
                                self.term_out.write_text(b"! Verbatim string didn't end");
                                self.error();
                            } else if self.buffer[(self.loc + 1) as usize] as i32 != 62
                            {
                                self.term_out.write_ln();
                                self.term_out
                                    .write_text(
                                        b"! You should double @ signs in verbatim strings",
                                    );
                                self.error();
                            }
                            self.loc += 2;
                            break 'l21_loop;
                        };
                    }
                    DEFINITION | FORMAT | BEGIN_PASCAL => {
                        if t != MODULE_NAME {
                            break 'l30;
                        } else {
                            self.term_out.write_ln();
                            self.term_out.write_text(b"! @");
                            self.term_out
                                .write_char(
                                    self
                                        .xchr[self.buffer[(self.loc - 1) as usize] as i32 as usize],
                                );
                            self.term_out.write_text(b" is ignored in Pascal text");
                            self.error();
                            continue 'l22_loop;
                        };
                    }
                    NEW_MODULE => {
                        break 'l30;
                    }
                    _ => {}
                };
                if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Sorry, ");
                    self.term_out.write_text(b"token");
                    self.term_out.write_text(b" capacity exceeded");
                    self.error();
                    self.history = FATAL_MESSAGE;
                    self.jump_out();
                }
                self
                    .tok_mem[self.z
                    as usize][self.tok_ptr[self.z as usize] as i32 as usize] = a
                    as u8;
                self.tok_ptr[self.z as usize] = (self.tok_ptr[self.z as usize] as i32
                    + 1) as u16;
                break 'l22_loop;
            };
        };
        self.next_control = a;
        if bal > 0 {
            if bal == 1 {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Missing )");
                self.error();
            } else {
                self.term_out.write_ln();
                self.term_out.write_text(b"! Missing ");
                self.term_out.write_int(bal, 1);
                self.term_out.write_text(b" )'s");
                self.error();
            };
            while bal > 0 {
                if self.tok_ptr[self.z as usize] as i32 == MAX_TOKS {
                    self.term_out.write_ln();
                    self.term_out.write_text(b"! Sorry, ");
                    self.term_out.write_text(b"token");
                    self.term_out.write_text(b" capacity exceeded");
                    self.error();
                    self.history = FATAL_MESSAGE;
                    self.jump_out();
                }
                self
                    .tok_mem[self.z
                    as usize][self.tok_ptr[self.z as usize] as i32 as usize] = 41;
                self.tok_ptr[self.z as usize] = (self.tok_ptr[self.z as usize] as i32
                    + 1) as u16;
                bal -= 1;
            }
        }
        if self.text_ptr > MAX_TEXTS - ZZ {
            self.term_out.write_ln();
            self.term_out.write_text(b"! Sorry, ");
            self.term_out.write_text(b"text");
            self.term_out.write_text(b" capacity exceeded");
            self.error();
            self.history = FATAL_MESSAGE;
            self.jump_out();
        }
        self.cur_repl_text = self.text_ptr;
        self.tok_start[(self.text_ptr + ZZ) as usize] = self.tok_ptr[self.z as usize]
            as i32 as u16;
        self.text_ptr += 1;
        if self.z == 2 {
            self.z = 0;
        } else {
            self.z += 1;
        };
    }
    /// The following procedure is used to define a simple or parametric macro,
    /// just after the ‘`==`’ of its definition has been scanned.
    ///
    /// §170
    pub fn define_macro(&mut self, mut t: i32) {
        let mut p: i32 = 0;
        p = self.id_lookup(t);
        self.scan_repl(t);
        self.equiv[p as usize] = self.cur_repl_text as u16;
        self.text_link[self.cur_repl_text as usize] = 0;
    }
}
