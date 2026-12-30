//! Scanning a module.
//!
//! Methods of [`Tangle`]:
//!
//! - [`scan_module`](crate::Tangle::scan_module): The top level of `scan_module` is trivial.
//!
//! # Scanning a module
//!
//! Part 16 of the book, §171 to §178.
//!
//! ## §171
//!
//! The [`scan_module`] procedure starts when ‘`@`’ or ‘`@*`’ has been
//! sensed in the input, and it proceeds until the end of that module.  It
//! uses [`module_count`] to keep track of the current module number; with luck,
//! `WEAVE` and `TANGLE` will both assign the same numbers to modules.
//!
//! [`module_count`]: field@crate::input::module::Modules::module_count
//! [`scan_module`]: crate::Tangle::scan_module

use crate::Tangle;
use crate::config::MAX_TEXTS;
use crate::chars::EQUIVALENCE_SIGN;
use crate::errors::Exit;
use crate::names::{NUMERIC, NamePointer, PARAMETRIC, SIMPLE};
use crate::output::stack::IDENTIFIER;
use crate::input::{BEGIN_PASCAL, DEFINITION, FORMAT, MODULE_NAME, NEW_MODULE};

/// Scanning a module.
pub struct Modules {
    /// The current module number.
    ///
    /// §171
    pub module_count: i32,
}

impl Default for Modules {
    fn default() -> Self {
        Modules { module_count: 0 }
    }
}

/// # Scanning a module
///
/// See [`input::module`](crate::input::module).
impl Tangle {
    /// The top level of `scan_module` is trivial.
    ///
    /// §172
    pub fn scan_module(&mut self) -> Result<(), Exit> {
        let mut p: NamePointer = NamePointer(0);
        self.modules.module_count += 1;
        self.numeric.next_control = 0;
        'l30: loop {
            'l22_loop: loop {
                while self.numeric.next_control <= FORMAT {
                    self.numeric.next_control = self.skip_ahead();
                    if self.numeric.next_control == MODULE_NAME {
                        self.input.loc -= 2;
                        self.numeric.next_control = self.get_next()?;
                    }
                }
                if self.numeric.next_control != DEFINITION {
                    break 'l30;
                }
                self.numeric.next_control = self.get_next()?;
                if self.numeric.next_control != IDENTIFIER {
                    self.files.term_out.write_ln();
                    self.files
                        .term_out
                        .write_text(b"! Definition flushed, must start with ");
                    self.files.term_out.write_text(b"identifier of length > 1");
                    self.error();
                    continue 'l22_loop;
                }
                self.numeric.next_control = self.get_next()?;
                if self.numeric.next_control == 61 {
                    let t0 = self.id_lookup(NUMERIC)?;
                    self.scan_numeric(t0)?;
                    continue 'l22_loop;
                } else if self.numeric.next_control == EQUIVALENCE_SIGN {
                    self.define_macro(SIMPLE)?;
                    continue 'l22_loop;
                } else if self.numeric.next_control == 40 {
                    self.numeric.next_control = self.get_next()?;
                    if self.numeric.next_control == 35 {
                        self.numeric.next_control = self.get_next()?;
                        if self.numeric.next_control == 41 {
                            self.numeric.next_control = self.get_next()?;
                            if self.numeric.next_control == 61 {
                                self.files.term_out.write_ln();
                                self.files.term_out.write_text(b"! Use == for macros");
                                self.error();
                                self.numeric.next_control = EQUIVALENCE_SIGN;
                            }
                            if self.numeric.next_control == EQUIVALENCE_SIGN {
                                self.define_macro(PARAMETRIC)?;
                                continue 'l22_loop;
                            }
                        }
                    }
                }
                self.files.term_out.write_ln();
                self.files
                    .term_out
                    .write_text(b"! Definition flushed since it starts badly");
                self.error();
                break 'l22_loop;
            };
        };
        match self.numeric.next_control {
            BEGIN_PASCAL => {
                p = NamePointer(0);
            }
            MODULE_NAME => {
                p = self.lexer.cur_module;
                loop {
                    self.numeric.next_control = self.get_next()?;
                    if self.numeric.next_control != 43 {
                        break;
                    }
                };
                if self.numeric.next_control != 61
                    && self.numeric.next_control != EQUIVALENCE_SIGN
                {
                    self.files.term_out.write_ln();
                    self.files
                        .term_out
                        .write_text(b"! Pascal text flushed, = sign is missing");
                    self.error();
                    loop {
                        self.numeric.next_control = self.skip_ahead();
                        if self.numeric.next_control == NEW_MODULE {
                            break;
                        }
                    };
                    return Ok(());
                }
            }
            _ => {
                return Ok(());
            }
        };
        self.store_two_bytes(53248 + self.modules.module_count)?;
        self.scan_repl(MODULE_NAME)?;
        if p == 0 {
            self.tokens.text_link[self.tokens.last_unnamed as usize] = self
                .macros
                .cur_repl_text as u16;
            self.tokens.last_unnamed = self.macros.cur_repl_text;
        } else if self.names.equiv[p.index()] as i32 == 0 {
            self.names.equiv[p.index()] = self.macros.cur_repl_text as u16;
        } else {
            p = NamePointer(self.names.equiv[p.index()] as i32);
            while (self.tokens.text_link[p.index()] as i32) < MAX_TEXTS {
                p = NamePointer(self.tokens.text_link[p.index()] as i32);
            }
            self.tokens.text_link[p.index()] = self.macros.cur_repl_text as u16;
        };
        self.tokens.text_link[self.macros.cur_repl_text as usize] = MAX_TEXTS as u16;
        Ok(())
    }
}
