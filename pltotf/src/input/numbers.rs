//! Scanning numeric data.
//!
//! Methods of [`Pltotf`]:
//!
//! - [`get_byte`](crate::Pltotf::get_byte): Scans a one-byte property value.
//! - [`get_four_bytes`](crate::Pltotf::get_four_bytes): Scans an octal constant and sets `four_bytes`.
//! - [`get_fix`](crate::Pltotf::get_fix): Scans a real property value.
//!
//! # Scanning numeric data
//!
//! Part 6 of the book, §50 to §66.
//!
//! ## §50
//!
//! The next thing we need is a trio of subroutines to read the one-byte,
//! four-byte, and real numbers that may appear as property values.
//! These subroutines are careful to stick to numbers between `-2^31`
//! and `2^31-1`, inclusive, so that a computer with two’s complement
//! 32-bit arithmetic will not be interrupted by overflow.
//!
//! ## §52
//!
//! The [`get_next`] routine converts lower case to upper case, but it leaves
//! the character in the buffer, so we can unconvert it.
//!
//! ## §57
//!
//! The routine that scans a four-byte value puts its output into [`cur_bytes`],
//! which is a record containing (yes, you guessed it) four bytes.
//!
//! ## §61
//!
//! The remaining scanning routine is the most interesting. It scans a real
//! constant and returns the nearest `fix_word` approximation to that constant.
//! A `fix_word` is a 32-bit integer that represents a real value that
//! has been multiplied by `2^20`. Since `PLtoTF` restricts the magnitude
//! of reals to 2048, the `fix_word` will have a magnitude less than `2^31`.
//!
//! ## §65
//!
//! To scan the fraction `.d_1d_2…`, we keep track of up to seven
//! of the digits `d_j`. A correct result is obtained if we first compute
//! `f^′=⌊2^21(d_1…d_j)/10^j⌋`, after which
//! `f=⌊(f^′+1)/2⌋`. It is possible to have `f=1.0`.
//!
//! [`cur_bytes`]: field@crate::input::numbers::Numbers::cur_bytes
//! [`get_next`]: crate::Pltotf::get_next

use crate::Pltotf;
use pascal_rt::{Zero, amount, boxed, zero};

/// A scaled real value with 20 bits of fraction.
///
/// §61
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FixWord(pub i32);

amount!(FixWord);

/// §57
#[derive(Clone, Copy)]
pub struct FourBytes {
    pub b0: i32,
    pub b1: i32,
    pub b2: i32,
    pub b3: i32,
}

impl Zero for FourBytes {
    fn zero() -> Self {
        FourBytes {
            b0: 0,
            b1: 0,
            b2: 0,
            b3: 0,
        }
    }
}

/// Scanning numeric data.
pub struct Numbers {
    /// A four-byte accumulator.
    ///
    /// §58
    pub cur_bytes: FourBytes,
    /// `2^21` times `d_j`.
    ///
    /// §65
    pub fraction_digits: Box<[i32]>,
}

impl Default for Numbers {
    fn default() -> Self {
        Numbers {
            cur_bytes: zero(),
            fraction_digits: boxed(7),
        }
    }
}

impl Numbers {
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
}

/// # Scanning numeric data
///
/// See [`input::numbers`](crate::input::numbers).
impl Pltotf {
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
            if self.scanner.cur_char != 32 {
                break;
            }
        };
        t = self.scanner.cur_char;
        acc = 0;
        loop {
            self.get_next();
            if self.scanner.cur_char != 32 {
                break;
            }
        };
        if t == 67 {
            if self.scanner.cur_char >= 33 && self.scanner.cur_char <= 126
                && (self.scanner.cur_char < 40 || self.scanner.cur_char > 41)
            {
                acc = self
                    .input
                    .xord[self.input.buffer[(self.input.loc - 1) as usize] as usize]
                    as i32;
            } else {
                if self.input.chars_on_line > 0 {
                    self.output.output.write_char(b' ');
                    self.output.output.write_ln();
                }
                self.output
                    .output
                    .write_text(b"\"C\" value must be standard ASCII and not a paren");
                self.input.show_error_context(&mut self.output);
                loop {
                    self.get_next();
                    if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                        break;
                    }
                };
            };
        } else if t == 68 {
            while self.scanner.cur_char >= 48 && self.scanner.cur_char <= 57 {
                acc = acc * 10 + self.scanner.cur_char - 48;
                if acc > 255 {
                    if self.input.chars_on_line > 0 {
                        self.output.output.write_char(b' ');
                        self.output.output.write_ln();
                    }
                    self.output.output.write_text(b"This value shouldn't exceed 255");
                    self.input.show_error_context(&mut self.output);
                    loop {
                        self.get_next();
                        if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                            break;
                        }
                    };
                    acc = 0;
                    self.scanner.cur_char = 32;
                } else {
                    self.get_next();
                };
            }
            if self.scanner.cur_char > 41 || self.scanner.cur_char < 40 {
                self.input.loc -= 1;
            }
        } else if t == 79 {
            while self.scanner.cur_char >= 48 && self.scanner.cur_char <= 55 {
                acc = acc * 8 + self.scanner.cur_char - 48;
                if acc > 255 {
                    if self.input.chars_on_line > 0 {
                        self.output.output.write_char(b' ');
                        self.output.output.write_ln();
                    }
                    self.output.output.write_text(b"This value shouldn't exceed '377");
                    self.input.show_error_context(&mut self.output);
                    loop {
                        self.get_next();
                        if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                            break;
                        }
                    };
                    acc = 0;
                    self.scanner.cur_char = 32;
                } else {
                    self.get_next();
                };
            }
            if self.scanner.cur_char > 41 || self.scanner.cur_char < 40 {
                self.input.loc -= 1;
            }
        } else if t == 72 {
            while self.scanner.cur_char >= 48 && self.scanner.cur_char <= 57
                || self.scanner.cur_char >= 65 && self.scanner.cur_char <= 70
            {
                if self.scanner.cur_char >= 65 {
                    self.scanner.cur_char -= 7;
                }
                acc = acc * 16 + self.scanner.cur_char - 48;
                if acc > 255 {
                    if self.input.chars_on_line > 0 {
                        self.output.output.write_char(b' ');
                        self.output.output.write_ln();
                    }
                    self.output.output.write_text(b"This value shouldn't exceed \"FF");
                    self.input.show_error_context(&mut self.output);
                    loop {
                        self.get_next();
                        if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                            break;
                        }
                    };
                    acc = 0;
                    self.scanner.cur_char = 32;
                } else {
                    self.get_next();
                };
            }
            if self.scanner.cur_char > 41 || self.scanner.cur_char < 40 {
                self.input.loc -= 1;
            }
        } else if t == 70 {
            if self.scanner.cur_char == 66 {
                acc = 2;
            } else if self.scanner.cur_char == 76 {
                acc = 4;
            } else if self.scanner.cur_char != 77 {
                acc = 18;
            }
            self.get_next();
            if self.scanner.cur_char == 73 {
                acc += 1;
            } else if self.scanner.cur_char != 82 {
                acc = 18;
            }
            self.get_next();
            if self.scanner.cur_char == 67 {
                acc += 6;
            } else if self.scanner.cur_char == 69 {
                acc += 12;
            } else if self.scanner.cur_char != 82 {
                acc = 18;
            }
            if acc >= 18 {
                if self.input.chars_on_line > 0 {
                    self.output.output.write_char(b' ');
                    self.output.output.write_ln();
                }
                self.output.output.write_text(b"Illegal face code, I changed it to MRR");
                self.input.show_error_context(&mut self.output);
                loop {
                    self.get_next();
                    if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                        break;
                    }
                };
                acc = 0;
            }
        } else {
            if self.input.chars_on_line > 0 {
                self.output.output.write_char(b' ');
                self.output.output.write_ln();
            }
            self.output
                .output
                .write_text(b"You need \"C\" or \"D\" or \"O\" or \"H\" or \"F\" here");
            self.input.show_error_context(&mut self.output);
            loop {
                self.get_next();
                if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                    break;
                }
            };
        };
        self.scanner.cur_char = 32;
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
            if self.scanner.cur_char != 32 {
                break;
            }
        };
        r = 0;
        self.numbers.set_c0(0);
        self.numbers.set_c1(0);
        self.numbers.set_c2(0);
        self.numbers.set_c3(0);
        if self.scanner.cur_char == 72 {
            r = 16;
        } else if self.scanner.cur_char == 79 {
            r = 8;
        } else {
            if self.input.chars_on_line > 0 {
                self.output.output.write_char(b' ');
                self.output.output.write_ln();
            }
            self.output
                .output
                .write_text(b"An octal (\"O\") or hex (\"H\") value is needed here");
            self.input.show_error_context(&mut self.output);
            loop {
                self.get_next();
                if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                    break;
                }
            };
        };
        if r > 0 {
            q = 256 / r;
            loop {
                self.get_next();
                if self.scanner.cur_char != 32 {
                    break;
                }
            };
            while self.scanner.cur_char >= 48 && self.scanner.cur_char <= 57
                || self.scanner.cur_char >= 65 && self.scanner.cur_char <= 70
            {
                if self.scanner.cur_char >= 65 {
                    self.scanner.cur_char -= 7;
                }
                c = r * self.numbers.c0() + self.numbers.c1() / q;
                if c > 255 {
                    self.numbers.set_c0(0);
                    self.numbers.set_c1(0);
                    self.numbers.set_c2(0);
                    self.numbers.set_c3(0);
                    if r == 8 {
                        if self.input.chars_on_line > 0 {
                            self.output.output.write_char(b' ');
                            self.output.output.write_ln();
                        }
                        self.output
                            .output
                            .write_text(
                                b"Sorry, the maximum octal value is O 37777777777",
                            );
                        self.input.show_error_context(&mut self.output);
                        loop {
                            self.get_next();
                            if self.scanner.cur_char == 40 || self.scanner.cur_char == 41
                            {
                                break;
                            }
                        };
                    } else {
                        if self.input.chars_on_line > 0 {
                            self.output.output.write_char(b' ');
                            self.output.output.write_ln();
                        }
                        self.output
                            .output
                            .write_text(b"Sorry, the maximum hex value is H FFFFFFFF");
                        self.input.show_error_context(&mut self.output);
                        loop {
                            self.get_next();
                            if self.scanner.cur_char == 40 || self.scanner.cur_char == 41
                            {
                                break;
                            }
                        };
                    };
                } else if self.scanner.cur_char >= 48 + r {
                    if self.input.chars_on_line > 0 {
                        self.output.output.write_char(b' ');
                        self.output.output.write_ln();
                    }
                    self.output.output.write_text(b"Illegal digit");
                    self.input.show_error_context(&mut self.output);
                    loop {
                        self.get_next();
                        if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                            break;
                        }
                    };
                } else {
                    self.numbers.set_c0(c);
                    self.numbers
                        .set_c1(r * (self.numbers.c1() % q) + self.numbers.c2() / q);
                    self.numbers
                        .set_c2(r * (self.numbers.c2() % q) + self.numbers.c3() / q);
                    self.numbers
                        .set_c3(
                            r * (self.numbers.c3() % q) + self.scanner.cur_char - 48,
                        );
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
    pub fn get_fix(&mut self) -> FixWord {
        let mut ret: FixWord = FixWord(0);
        let mut negative: bool = false;
        let mut acc: i32 = 0;
        let mut int_part: i32 = 0;
        let mut j: i32 = 0;
        loop {
            self.get_next();
            if self.scanner.cur_char != 32 {
                break;
            }
        };
        negative = false;
        acc = 0;
        if self.scanner.cur_char != 82 && self.scanner.cur_char != 68 {
            if self.input.chars_on_line > 0 {
                self.output.output.write_char(b' ');
                self.output.output.write_ln();
            }
            self.output.output.write_text(b"An \"R\" or \"D\" value is needed here");
            self.input.show_error_context(&mut self.output);
            loop {
                self.get_next();
                if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                    break;
                }
            };
        } else {
            loop {
                self.get_next();
                if self.scanner.cur_char == 45 {
                    self.scanner.cur_char = 32;
                    negative = !negative;
                } else if self.scanner.cur_char == 43 {
                    self.scanner.cur_char = 32;
                }
                if self.scanner.cur_char != 32 {
                    break;
                }
            };
            while self.scanner.cur_char >= 48 && self.scanner.cur_char <= 57 {
                acc = acc * 10 + self.scanner.cur_char - 48;
                if acc >= 2048 {
                    if self.input.chars_on_line > 0 {
                        self.output.output.write_char(b' ');
                        self.output.output.write_ln();
                    }
                    self.output
                        .output
                        .write_text(b"Real constants must be less than 2048");
                    self.input.show_error_context(&mut self.output);
                    loop {
                        self.get_next();
                        if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                            break;
                        }
                    };
                    acc = 0;
                    self.scanner.cur_char = 32;
                } else {
                    self.get_next();
                };
            }
            int_part = acc;
            acc = 0;
            if self.scanner.cur_char == 46 {
                j = 0;
                self.get_next();
                while self.scanner.cur_char >= 48 && self.scanner.cur_char <= 57 {
                    if j < 7 {
                        j += 1;
                        self.numbers.fraction_digits[(j - 1) as usize] = 2097152
                            * (self.scanner.cur_char - 48);
                    }
                    self.get_next();
                }
                acc = 0;
                while j > 0 {
                    acc = self.numbers.fraction_digits[(j - 1) as usize] + acc / 10;
                    j -= 1;
                }
                acc = (acc + 10) / 20;
            }
            if acc >= 1048576 && int_part == 2047 {
                if self.input.chars_on_line > 0 {
                    self.output.output.write_char(b' ');
                    self.output.output.write_ln();
                }
                self.output.output.write_text(b"Real constants must be less than 2048");
                self.input.show_error_context(&mut self.output);
                loop {
                    self.get_next();
                    if self.scanner.cur_char == 40 || self.scanner.cur_char == 41 {
                        break;
                    }
                };
            } else {
                acc = int_part * 1048576 + acc;
            };
        };
        if negative {
            ret = FixWord(-acc);
        } else {
            ret = FixWord(acc);
        };
        ret
    }
}
