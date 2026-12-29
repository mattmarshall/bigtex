//! Part 14: Scanning a numeric definition
//!
//! # §156
//!
//! When `TANGLE` looks at the Pascal text following the ‘`=`’ of a numeric
//! macro definition, it calls on the procedure `scan_numeric(p)`, where `p`
//! points to the name that is to be defined. This procedure evaluates the
//! right-hand side, which must consist entirely of integer constants and
//! defined numeric macros connected with `+` and `-` signs (no parentheses).
//! It also sets the global variable `next_control` to the control code that
//! terminated this definition.
//!
//! A definition ends with the control codes `definition`, `format`, `module_name`,
//! `begin_Pascal`, and `new_module`, all of which can be recognized
//! by the fact that they are the largest values `get_next` can return.
use super::*;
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
    pub fn scan_numeric(&mut self, mut p: i32) {
        let mut accumulator: i32 = 0;
        let mut next_sign: i32 = 0;
        let mut q: i32 = 0;
        let mut val: i32 = 0;
        accumulator = 0;
        next_sign = 1;
        'l30: loop {
            self.next_control = self.get_next();
            'l21_loop: loop {
                match self.next_control {
                    48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 => {
                        val = 0;
                        loop {
                            val = 10 * val + self.next_control - 48;
                            self.next_control = self.get_next();
                            if self.next_control > 57 || self.next_control < 48 {
                                break;
                            }
                        };
                        accumulator += next_sign * val;
                        next_sign = 1;
                        continue 'l21_loop;
                    }
                    OCTAL => {
                        val = 0;
                        self.next_control = 48;
                        loop {
                            val = 8 * val + self.next_control - 48;
                            self.next_control = self.get_next();
                            if self.next_control > 55 || self.next_control < 48 {
                                break;
                            }
                        };
                        accumulator += next_sign * val;
                        next_sign = 1;
                        continue 'l21_loop;
                    }
                    HEX => {
                        val = 0;
                        self.next_control = 48;
                        loop {
                            if self.next_control >= 65 {
                                self.next_control -= 7;
                            }
                            val = 16 * val + self.next_control - 48;
                            self.next_control = self.get_next();
                            if self.next_control > 70 || self.next_control < 48
                                || self.next_control > 57 && self.next_control < 65
                            {
                                break;
                            }
                        };
                        accumulator += next_sign * val;
                        next_sign = 1;
                        continue 'l21_loop;
                    }
                    IDENTIFIER => {
                        q = self.id_lookup(NORMAL);
                        if self.ilk[q as usize] as i32 != NUMERIC {
                            self.next_control = 42;
                            continue 'l21_loop;
                        }
                        accumulator
                            += next_sign * (self.equiv[q as usize] as i32 - 32768);
                        next_sign = 1;
                    }
                    43 => {}
                    45 => {
                        next_sign = -next_sign;
                    }
                    FORMAT
                    | DEFINITION
                    | MODULE_NAME
                    | BEGIN_PASCAL
                    | NEW_MODULE => {
                        break 'l30;
                    }
                    59 => {
                        self.term_out.write_ln();
                        self.term_out
                            .write_text(b"! Omit semicolon in numeric definition");
                        self.error();
                    }
                    _ => {
                        self.term_out.write_ln();
                        self.term_out
                            .write_text(
                                b"! Improper numeric definition will be flushed",
                            );
                        self.error();
                        loop {
                            self.next_control = self.skip_ahead();
                            if self.next_control >= FORMAT {
                                break;
                            }
                        };
                        if self.next_control == MODULE_NAME {
                            self.loc -= 2;
                            self.next_control = self.get_next();
                        }
                        accumulator = 0;
                        break 'l30;
                    }
                };
                break 'l21_loop;
            };
        };
        if (accumulator).abs() >= 32768 {
            self.term_out.write_ln();
            self.term_out.write_text(b"! Value too big: ");
            self.term_out.write_int(accumulator, 1);
            self.error();
            accumulator = 0;
        }
        self.equiv[p as usize] = (accumulator + 32768) as u16;
    }
}
