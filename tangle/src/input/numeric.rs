//! Scanning a numeric definition.
//!
//! Methods of [`Tangle`]:
//!
//! - [`scan_numeric`](crate::Tangle::scan_numeric): Defines numeric macros.
//!
//! # Scanning a numeric definition
//!
//! Part 14 of the book, §156 to §162.
//!
//! ## §156
//!
//! When `TANGLE` looks at the Pascal text following the ‘`=`’ of a numeric
//! macro definition, it calls on the procedure [`scan_numeric(p)`], where `p`
//! points to the name that is to be defined. This procedure evaluates the
//! right-hand side, which must consist entirely of integer constants and
//! defined numeric macros connected with `+` and `-` signs (no parentheses).
//! It also sets the global variable [`next_control`] to the control code that
//! terminated this definition.
//!
//! A definition ends with the control codes [`definition`], [`format`], [`module_name`],
//! `begin_Pascal`, and [`new_module`], all of which can be recognized
//! by the fact that they are the largest values [`get_next`] can return.
//!
//! [`definition`]: crate::input::DEFINITION
//! [`format`]: crate::input::FORMAT
//! [`get_next`]: crate::Tangle::get_next
//! [`module_name`]: crate::input::MODULE_NAME
//! [`new_module`]: crate::input::NEW_MODULE
//! [`next_control`]: field@crate::input::numeric::Numeric::next_control
//! [`scan_numeric(p)`]: crate::Tangle::scan_numeric

use crate::Tangle;
use crate::errors::Exit;
use crate::names::{NORMAL, NUMERIC, NamePointer};
use crate::tokens::{HEX, OCTAL};
use crate::output::stack::IDENTIFIER;
use crate::input::{BEGIN_PASCAL, DEFINITION, FORMAT, MODULE_NAME, NEW_MODULE};

/// Scanning a numeric definition.
pub struct Numeric {
    /// Control code waiting to be acted upon.
    ///
    /// §156
    pub next_control: i32,
}

impl Default for Numeric {
    fn default() -> Self {
        Numeric { next_control: 0 }
    }
}

/// # Scanning a numeric definition
///
/// See [`input::numeric`](crate::input::numeric).
impl Tangle {
    /// Defines numeric macros.
    ///
    /// The evaluation of a numeric expression makes use of two variables called the
    /// `accumulator` and the `next_sign`. At the beginning, `accumulator` is zero and
    /// `next_sign` is `+1`. When a `+` or `-` is scanned, `next_sign` is multiplied
    /// by the value of that sign. When a numeric value is scanned, it is multiplied by
    /// `next_sign` and added to the `accumulator`, then `next_sign` is reset to `+1`.
    ///
    /// §157
    pub fn scan_numeric(&mut self, mut p: NamePointer) -> Result<(), Exit> {
        let mut accumulator: i32 = 0;
        let mut next_sign: i32 = 0;
        let mut q: NamePointer = NamePointer(0);
        let mut val: i32 = 0;
        accumulator = 0;
        next_sign = 1;
        'l30: loop {
            self.numeric.next_control = self.get_next()?;
            'l21_loop: loop {
                match self.numeric.next_control {
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                        val = 0;
                        loop {
                            val = 10 * val + self.numeric.next_control - 48;
                            self.numeric.next_control = self.get_next()?;
                            if self.numeric.next_control > 57
                                || self.numeric.next_control < 48
                            {
                                break;
                            }
                        };
                        accumulator += next_sign * val;
                        next_sign = 1;
                        continue 'l21_loop;
                    }
                    OCTAL => {
                        val = 0;
                        self.numeric.next_control = 48;
                        loop {
                            val = 8 * val + self.numeric.next_control - 48;
                            self.numeric.next_control = self.get_next()?;
                            if self.numeric.next_control > 55
                                || self.numeric.next_control < 48
                            {
                                break;
                            }
                        };
                        accumulator += next_sign * val;
                        next_sign = 1;
                        continue 'l21_loop;
                    }
                    HEX => {
                        val = 0;
                        self.numeric.next_control = 48;
                        loop {
                            if self.numeric.next_control >= 65 {
                                self.numeric.next_control -= 7;
                            }
                            val = 16 * val + self.numeric.next_control - 48;
                            self.numeric.next_control = self.get_next()?;
                            if self.numeric.next_control > 70
                                || self.numeric.next_control < 48
                                || self.numeric.next_control > 57
                                    && self.numeric.next_control < 65
                            {
                                break;
                            }
                        };
                        accumulator += next_sign * val;
                        next_sign = 1;
                        continue 'l21_loop;
                    }
                    IDENTIFIER => {
                        q = self.id_lookup(NORMAL)?;
                        if self.names.ilk[q.index()] as i32 != NUMERIC {
                            self.numeric.next_control = 42;
                            continue 'l21_loop;
                        }
                        accumulator
                            += next_sign * (self.names.equiv[q.index()] as i32 - 32768);
                        next_sign = 1;
                    }
                    43 => {}
                    45 => {
                        next_sign = -next_sign;
                    }
                    FORMAT | DEFINITION | MODULE_NAME | BEGIN_PASCAL | NEW_MODULE => {
                        break 'l30;
                    }
                    59 => {
                        self.files.term_out.write_ln();
                        self.files
                            .term_out
                            .write_text(b"! Omit semicolon in numeric definition");
                        self.error();
                    }
                    _ => {
                        self.files.term_out.write_ln();
                        self.files
                            .term_out
                            .write_text(
                                b"! Improper numeric definition will be flushed",
                            );
                        self.error();
                        loop {
                            self.numeric.next_control = self.skip_ahead();
                            if self.numeric.next_control >= FORMAT {
                                break;
                            }
                        };
                        if self.numeric.next_control == MODULE_NAME {
                            self.input.loc -= 2;
                            self.numeric.next_control = self.get_next()?;
                        }
                        accumulator = 0;
                        break 'l30;
                    }
                };
                break 'l21_loop;
            };
        };
        if (accumulator).abs() >= 32768 {
            self.files.term_out.write_ln();
            self.files.term_out.write_text(b"! Value too big: ");
            self.files.term_out.write_int(accumulator, 1);
            self.error();
            accumulator = 0;
        }
        self.names.equiv[p.index()] = (accumulator + 32768) as u16;
        Ok(())
    }
}
