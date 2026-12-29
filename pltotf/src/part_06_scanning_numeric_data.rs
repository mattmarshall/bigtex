//! Part 6: Scanning numeric data
//!
//! # §50
//!
//! The next thing we need is a trio of subroutines to read the one-byte,
//! four-byte, and real numbers that may appear as property values.
//! These subroutines are careful to stick to numbers between `-2^31`
//! and `2^31-1`, inclusive, so that a computer with two’s complement
//! 32-bit arithmetic will not be interrupted by overflow.
//!
//! # §52
//!
//! The `get_next` routine converts lower case to upper case, but it leaves
//! the character in the buffer, so we can unconvert it.
//!
//! # §57
//!
//! The routine that scans a four-byte value puts its output into `cur_bytes`,
//! which is a record containing (yes, you guessed it) four bytes.
//!
//! # §61
//!
//! The remaining scanning routine is the most interesting. It scans a real
//! constant and returns the nearest `fix_word` approximation to that constant.
//! A `fix_word` is a 32-bit integer that represents a real value that
//! has been multiplied by `2^20`. Since `PLtoTF` restricts the magnitude
//! of reals to 2048, the `fix_word` will have a magnitude less than `2^31`.
//!
//! # §65
//!
//! To scan the fraction `.d_1d_2…`, we keep track of up to seven
//! of the digits `d_j`. A correct result is obtained if we first compute
//! `f^′=⌊2^21(d_1…d_j)/10^j⌋`, after which
//! `f=⌊(f^′+1)/2⌋`. It is possible to have `f=1.0`.
use super::*;
impl Pltotf {
    /// §58
    pub fn c0(&self) -> i32 {
        self.cur_bytes.b0
    }
    /// §58
    pub fn set_c0(&mut self, v: i32) {
        self.cur_bytes.b0 = v;
    }
    /// §58
    pub fn c1(&self) -> i32 {
        self.cur_bytes.b1
    }
    /// §58
    pub fn set_c1(&mut self, v: i32) {
        self.cur_bytes.b1 = v;
    }
    /// §58
    pub fn c2(&self) -> i32 {
        self.cur_bytes.b2
    }
    /// §58
    pub fn set_c2(&mut self, v: i32) {
        self.cur_bytes.b2 = v;
    }
    /// §58
    pub fn c3(&self) -> i32 {
        self.cur_bytes.b3
    }
    /// §58
    pub fn set_c3(&mut self, v: i32) {
        self.cur_bytes.b3 = v;
    }
    /// Scans a one-byte property value.
    ///
    /// The first number scanner, which returns a one-byte value, surely has
    /// no problems of arithmetic overflow.
    ///
    /// §51
    pub fn get_byte(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut acc: i32 = 0;
        let mut t: i32 = 0;
        loop {
            self.get_next();
            if self.cur_char != 32 {
                break;
            }
        };
        t = self.cur_char;
        acc = 0;
        loop {
            self.get_next();
            if self.cur_char != 32 {
                break;
            }
        };
        if t == 67 {
            if self.cur_char >= 33 && self.cur_char <= 126
                && (self.cur_char < 40 || self.cur_char > 41)
            {
                acc = self.xord[self.buffer[(self.loc - 1) as usize] as usize]
                    as i32;
            } else {
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.output
                    .write_text(
                        b"\"C\" value must be standard ASCII and not a paren",
                    );
                self.show_error_context();
                loop {
                    self.get_next();
                    if self.cur_char == 40 || self.cur_char == 41 {
                        break;
                    }
                };
            };
        } else if t == 68 {
            while self.cur_char >= 48 && self.cur_char <= 57 {
                acc = acc * 10 + self.cur_char - 48;
                if acc > 255 {
                    if self.chars_on_line > 0 {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    self.output.write_text(b"This value shouldn't exceed 255");
                    self.show_error_context();
                    loop {
                        self.get_next();
                        if self.cur_char == 40 || self.cur_char == 41 {
                            break;
                        }
                    };
                    acc = 0;
                    self.cur_char = 32;
                } else {
                    self.get_next();
                };
            }
            if self.cur_char > 41 || self.cur_char < 40 {
                self.loc -= 1;
            }
        } else if t == 79 {
            while self.cur_char >= 48 && self.cur_char <= 55 {
                acc = acc * 8 + self.cur_char - 48;
                if acc > 255 {
                    if self.chars_on_line > 0 {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    self.output.write_text(b"This value shouldn't exceed '377");
                    self.show_error_context();
                    loop {
                        self.get_next();
                        if self.cur_char == 40 || self.cur_char == 41 {
                            break;
                        }
                    };
                    acc = 0;
                    self.cur_char = 32;
                } else {
                    self.get_next();
                };
            }
            if self.cur_char > 41 || self.cur_char < 40 {
                self.loc -= 1;
            }
        } else if t == 72 {
            while self.cur_char >= 48 && self.cur_char <= 57
                || self.cur_char >= 65 && self.cur_char <= 70
            {
                if self.cur_char >= 65 {
                    self.cur_char -= 7;
                }
                acc = acc * 16 + self.cur_char - 48;
                if acc > 255 {
                    if self.chars_on_line > 0 {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    self.output.write_text(b"This value shouldn't exceed \"FF");
                    self.show_error_context();
                    loop {
                        self.get_next();
                        if self.cur_char == 40 || self.cur_char == 41 {
                            break;
                        }
                    };
                    acc = 0;
                    self.cur_char = 32;
                } else {
                    self.get_next();
                };
            }
            if self.cur_char > 41 || self.cur_char < 40 {
                self.loc -= 1;
            }
        } else if t == 70 {
            if self.cur_char == 66 {
                acc = 2;
            } else if self.cur_char == 76 {
                acc = 4;
            } else if self.cur_char != 77 {
                acc = 18;
            }
            self.get_next();
            if self.cur_char == 73 {
                acc += 1;
            } else if self.cur_char != 82 {
                acc = 18;
            }
            self.get_next();
            if self.cur_char == 67 {
                acc += 6;
            } else if self.cur_char == 69 {
                acc += 12;
            } else if self.cur_char != 82 {
                acc = 18;
            }
            if acc >= 18 {
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.output.write_text(b"Illegal face code, I changed it to MRR");
                self.show_error_context();
                loop {
                    self.get_next();
                    if self.cur_char == 40 || self.cur_char == 41 {
                        break;
                    }
                };
                acc = 0;
            }
        } else {
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.output
                .write_text(
                    b"You need \"C\" or \"D\" or \"O\" or \"H\" or \"F\" here",
                );
            self.show_error_context();
            loop {
                self.get_next();
                if self.cur_char == 40 || self.cur_char == 41 {
                    break;
                }
            };
        };
        self.cur_char = 32;
        ret = acc;
        ret
    }
    /// Scans an octal constant and sets `four_bytes`.
    ///
    /// Since the `get_four_bytes` routine is used very infrequently, no attempt
    /// has been made to make it fast; we only want it to work.
    ///
    /// §59
    pub fn get_four_bytes(&mut self) {
        let mut c: i32 = 0;
        let mut r: i32 = 0;
        let mut q: i32 = 0;
        loop {
            self.get_next();
            if self.cur_char != 32 {
                break;
            }
        };
        r = 0;
        self.set_c0(0);
        self.set_c1(0);
        self.set_c2(0);
        self.set_c3(0);
        if self.cur_char == 72 {
            r = 16;
        } else if self.cur_char == 79 {
            r = 8;
        } else {
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.output
                .write_text(b"An octal (\"O\") or hex (\"H\") value is needed here");
            self.show_error_context();
            loop {
                self.get_next();
                if self.cur_char == 40 || self.cur_char == 41 {
                    break;
                }
            };
        };
        if r > 0 {
            q = 256 / r;
            loop {
                self.get_next();
                if self.cur_char != 32 {
                    break;
                }
            };
            while self.cur_char >= 48 && self.cur_char <= 57
                || self.cur_char >= 65 && self.cur_char <= 70
            {
                if self.cur_char >= 65 {
                    self.cur_char -= 7;
                }
                c = r * self.c0() + self.c1() / q;
                if c > 255 {
                    self.set_c0(0);
                    self.set_c1(0);
                    self.set_c2(0);
                    self.set_c3(0);
                    if r == 8 {
                        if self.chars_on_line > 0 {
                            self.output.write_char(b' ');
                            self.output.write_ln();
                        }
                        self.output
                            .write_text(
                                b"Sorry, the maximum octal value is O 37777777777",
                            );
                        self.show_error_context();
                        loop {
                            self.get_next();
                            if self.cur_char == 40 || self.cur_char == 41 {
                                break;
                            }
                        };
                    } else {
                        if self.chars_on_line > 0 {
                            self.output.write_char(b' ');
                            self.output.write_ln();
                        }
                        self.output
                            .write_text(b"Sorry, the maximum hex value is H FFFFFFFF");
                        self.show_error_context();
                        loop {
                            self.get_next();
                            if self.cur_char == 40 || self.cur_char == 41 {
                                break;
                            }
                        };
                    };
                } else if self.cur_char >= 48 + r {
                    if self.chars_on_line > 0 {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    self.output.write_text(b"Illegal digit");
                    self.show_error_context();
                    loop {
                        self.get_next();
                        if self.cur_char == 40 || self.cur_char == 41 {
                            break;
                        }
                    };
                } else {
                    self.set_c0(c);
                    self.set_c1(r * (self.c1() % q) + self.c2() / q);
                    self.set_c2(r * (self.c2() % q) + self.c3() / q);
                    self.set_c3(r * (self.c3() % q) + self.cur_char - 48);
                    self.get_next();
                };
            }
        }
    }
    /// Scans a real property value.
    ///
    /// When a real value is desired, we might as well treat ‘`D`’ and ‘`R`’
    /// formats as if they were identical.
    ///
    /// §62
    pub fn get_fix(&mut self) -> i32 {
        let mut ret: i32 = 0;
        let mut negative: bool = false;
        let mut acc: i32 = 0;
        let mut int_part: i32 = 0;
        let mut j: i32 = 0;
        loop {
            self.get_next();
            if self.cur_char != 32 {
                break;
            }
        };
        negative = false;
        acc = 0;
        if self.cur_char != 82 && self.cur_char != 68 {
            if self.chars_on_line > 0 {
                self.output.write_char(b' ');
                self.output.write_ln();
            }
            self.output.write_text(b"An \"R\" or \"D\" value is needed here");
            self.show_error_context();
            loop {
                self.get_next();
                if self.cur_char == 40 || self.cur_char == 41 {
                    break;
                }
            };
        } else {
            loop {
                self.get_next();
                if self.cur_char == 45 {
                    self.cur_char = 32;
                    negative = !negative;
                } else if self.cur_char == 43 {
                    self.cur_char = 32;
                }
                if self.cur_char != 32 {
                    break;
                }
            };
            while self.cur_char >= 48 && self.cur_char <= 57 {
                acc = acc * 10 + self.cur_char - 48;
                if acc >= 2048 {
                    if self.chars_on_line > 0 {
                        self.output.write_char(b' ');
                        self.output.write_ln();
                    }
                    self.output.write_text(b"Real constants must be less than 2048");
                    self.show_error_context();
                    loop {
                        self.get_next();
                        if self.cur_char == 40 || self.cur_char == 41 {
                            break;
                        }
                    };
                    acc = 0;
                    self.cur_char = 32;
                } else {
                    self.get_next();
                };
            }
            int_part = acc;
            acc = 0;
            if self.cur_char == 46 {
                j = 0;
                self.get_next();
                while self.cur_char >= 48 && self.cur_char <= 57 {
                    if j < 7 {
                        j += 1;
                        self.fraction_digits[(j - 1) as usize] = 2097152
                            * (self.cur_char - 48);
                    }
                    self.get_next();
                }
                acc = 0;
                while j > 0 {
                    acc = self.fraction_digits[(j - 1) as usize] + acc / 10;
                    j -= 1;
                }
                acc = (acc + 10) / 20;
            }
            if acc >= 1048576 && int_part == 2047 {
                if self.chars_on_line > 0 {
                    self.output.write_char(b' ');
                    self.output.write_ln();
                }
                self.output.write_text(b"Real constants must be less than 2048");
                self.show_error_context();
                loop {
                    self.get_next();
                    if self.cur_char == 40 || self.cur_char == 41 {
                        break;
                    }
                };
            } else {
                acc = int_part * 1048576 + acc;
            };
        };
        if negative {
            ret = -acc;
        } else {
            ret = acc;
        };
        ret
    }
}
